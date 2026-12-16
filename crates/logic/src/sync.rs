//! Plenty Connect (design handover §9): one round of push and pull for the `codes` collection through Plenty Core's
//! engine, a sync a few seconds after each change and when the app comes to the front.
//!
//! Wi-Fi passwords (answer C2, 16 December 2026: "sealed like the others"): Music's sign-ins and News' feed logins
//! travel only between the person's own paired phones, end to end ([`crate::devices`]), never readable by the
//! server. Plenty Core has no key shared by one person's devices for the Plenty Connect route yet, so here a Wi-Fi
//! code goes without its password (`codescanner::wifi::for_sync` with no key) and a phone keeps its own password
//! when its code comes back (`wifi::received`). Paired phones get the whole code. Codes kept "on this phone only"
//! never go (the store's own rule).

use std::io::Read;

use codescanner::wifi;
use plenty_model::record::{Change, Record as SyncRecord};
use plenty_model::source::{FileHash, Pending, SourceError, SyncSource};
use plenty_store::Store;
use plenty_sync::{Client, Engine};
use serde_json::Value;

use crate::keep::Kept;
use crate::phone::Phone;
use crate::COLLECTION;

/// The store, always syncing Codes' collection, with the Wi-Fi password rule.
pub struct Source<'a>(pub &'a Store);

fn is_code(v: &Value) -> bool {
    v.get("kind").and_then(Value::as_str) == Some("code")
}

/// The copy of a record that goes to the server: a Wi-Fi password taken out (no key yet: see the module's words).
pub fn outgoing(data: &Value) -> Value {
    match data.as_object() {
        Some(m) if is_code(data) => Value::Object(wifi::for_sync(m, None, &[0; 12])),
        _ => data.clone(),
    }
}

/// A record from the server, ready to keep: this phone's own Wi-Fi password kept when the network's the same.
pub fn incoming(data: &Value, local: Option<&Value>) -> Value {
    match data.as_object() {
        Some(m) if is_code(data) => {
            Value::Object(wifi::received(m, local.and_then(Value::as_object), None))
        }
        _ => data.clone(),
    }
}

impl SyncSource for Source<'_> {
    fn collections(&self) -> Vec<String> {
        vec![COLLECTION.to_string()]
    }
    fn pending(&self, collection: &str) -> Result<Vec<Pending>, SourceError> {
        let mut out = self.0.pending(collection)?;
        for p in &mut out {
            if let Some(d) = p.change.data.as_ref() {
                p.change.data = Some(outgoing(d));
            }
        }
        Ok(out)
    }
    fn sent(&self, collection: &str, id: &str, rev: i64, mark: u64) -> Result<(), SourceError> {
        self.0.sent(collection, id, rev, mark)
    }
    fn apply(&self, record: &SyncRecord) -> Result<(), SourceError> {
        if !is_code(&record.data) {
            return self.0.apply(record);
        }
        let local = self
            .0
            .get(&record.c, &record.id)
            .ok()
            .flatten()
            .map(|s| s.data);
        let mut r = record.clone();
        r.data = incoming(&record.data, local.as_ref());
        self.0.apply(&r)
    }
    fn open_file(&self, hash: &FileHash) -> Result<Box<dyn Read + Send>, SourceError> {
        self.0.open_file(hash)
    }
    fn save_file(&self, hash: &FileHash, data: &mut dyn Read) -> Result<(), SourceError> {
        self.0.save_file(hash, data)
    }
    fn stays_here(&self, change: &Change) -> bool {
        self.0.stays_here(change)
    }
}

/// One round with the server: what was sent and fetched, or the problem in plain words.
pub fn round(client: &Client, k: &mut Kept, phone: &dyn Phone) -> Result<(usize, usize), String> {
    let _ = client.hello();
    let dir = k.dir().to_path_buf();
    let report = match Engine::new(client, &Source(&k.store)).sync() {
        Ok(r) => r,
        Err(e) => {
            crate::keep::SyncInfo::change(&dir, |i| i.problem = e.message.clone());
            return Err(e.message);
        }
    };
    let now = phone.now();
    crate::keep::SyncInfo::change(&dir, |i| {
        i.last = now;
        i.problem.clear();
    });
    phone.widgets_changed();
    phone.log(&format!(
        "sync: sent {} got {}",
        report.sent, report.received
    ));
    Ok((report.sent, report.received))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_wifi_password_never_goes_to_the_server_and_stays_here() {
        let here = json!({"kind": "code", "content": "wifi", "format": "QR_CODE", "text": "WIFI:T:WPA;S:Home;P:hunter22;;"});
        let out = outgoing(&here);
        assert!(!out.to_string().contains("hunter22"));
        assert_eq!(incoming(&out, Some(&here))["text"], here["text"]);
        let folder = json!({"kind": "folder", "name": "Pantry"});
        assert_eq!(outgoing(&folder), folder);
    }
}
