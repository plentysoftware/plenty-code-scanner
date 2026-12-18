//! Plenty Connect (design handover §9): one round of push and pull for the `codes` collection through Plenty Core's
//! engine, a sync a few seconds after each change and when the app comes to the front.
//!
//! Wi-Fi passwords (answer C2, 16 December 2026: "sealed like the others"): Music's sign-ins and News' feed logins
//! travel only between the person's own paired phones, end to end ([`crate::devices`]), never readable by the
//! server. For the Plenty Connect route the person sets a password once on each phone (Declan, 17 December 2026,
//! [`crate::wifikey`]): with it, a Wi-Fi code goes with its password sealed (`codescanner::wifi::for_sync` with the
//! key); until then it goes without its password and a phone keeps its own when its code comes back
//! (`wifi::received`). Paired phones get the whole code. Codes kept "on this phone only" never go (the store's own
//! rule).

use std::io::Read;

use codescanner::wifi::{self, Key};
use plenty_model::record::{Change, Record as SyncRecord};
use plenty_model::source::{FileHash, Pending, SourceError, SyncSource};
use plenty_store::Store;
use plenty_sync::{Client, Engine};
use serde_json::Value;

use crate::keep::Kept;
use crate::phone::Phone;
use crate::COLLECTION;

/// The store, always syncing Codes' collection, with the Wi-Fi password rule (and the person's key, when this phone
/// has it).
pub struct Source<'a>(pub &'a Store, pub Option<&'a Key>);

fn is_code(v: &Value) -> bool {
    v.get("kind").and_then(Value::as_str) == Some("code")
}

/// The copy of a record that goes to the server: a Wi-Fi password taken out, and sealed with the key when there is
/// one.
pub fn outgoing(data: &Value, key: Option<&Key>) -> Value {
    match data.as_object() {
        Some(m) if is_code(data) => Value::Object(wifi::for_sync(m, key, &wifi::new_iv())),
        _ => data.clone(),
    }
}

/// A record from the server, ready to keep: a sealed Wi-Fi password opened with the key; without it, this phone's
/// own password kept when the network's the same.
pub fn incoming(data: &Value, local: Option<&Value>, key: Option<&Key>) -> Value {
    match data.as_object() {
        Some(m) if is_code(data) => {
            Value::Object(wifi::received(m, local.and_then(Value::as_object), key))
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
                p.change.data = Some(outgoing(d, self.1));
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
        r.data = incoming(&record.data, local.as_ref(), self.1);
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

/// Plenty Core's restore for the store, with a Wi-Fi password opened with the key on its way in, as a sync does.
struct Restore<'a>(plenty_store::StoreRestore<'a>, Option<&'a Key>);

impl plenty_model::source::RestoreApp for Restore<'_> {
    fn restore_collections(&self) -> Vec<String> {
        self.0.restore_collections()
    }
    fn is_here(&self, record: &SyncRecord, local_id: &str) -> bool {
        self.0.is_here(record, local_id)
    }
    fn restore(&self, record: &SyncRecord) -> Option<String> {
        let mut r = record.clone();
        r.data = incoming(&record.data, None, self.1);
        self.0.restore(&r)
    }
    fn moved(&self, collection: &str, id: &str, rev: i64) {
        self.0.moved(collection, id, rev);
    }
    fn discard(&self, record: &SyncRecord, local_id: &str) {
        self.0.discard(record, local_id);
    }
}

/// A record's id once the phone has joined, for one made before (`plenty_store::rekey`): a code, folder, style or count list
/// (hex, `crate::act::next_id` with no prefix) takes the phone's prefix; the person's card (`<own id>.mycard`, `before`:
/// this phone's own id then) becomes the person's.
pub fn joined_id(id: &str, before: &str, person: &str, prefix: &str) -> Option<String> {
    if id.len() >= 5
        && id
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    {
        return Some(format!("{prefix}{id}"));
    }
    (!person.is_empty() && before != person && id == codescanner::model::mycard_id(before))
        .then(|| codescanner::model::mycard_id(person))
}

/// Records made before joining take this phone's ids (`plenty_store::rekey`); the count list being scanned into and the
/// widget's code follow theirs.
pub fn own_ids(
    k: &mut Kept,
    prefix: &str,
    person: &str,
) -> Result<plenty_store::rekey::Moves, String> {
    let before = k.state.me.clone();
    let moves = plenty_store::rekey::on_join(&k.store, crate::COLLECTION, prefix, |id, _| {
        joined_id(id, &before, person, prefix)
    })?;
    follow(k, &moves);
    Ok(moves)
}

/// The count list being scanned into and the widget's code follow their records' new ids.
fn follow(k: &mut Kept, moves: &plenty_store::rekey::Moves) {
    let mut changed = false;
    for kept in [&mut k.state.count, &mut k.state.widget_code] {
        if let Some(to) = moves.get(kept.as_str()) {
            *kept = to.clone();
            changed = true;
        }
    }
    if changed {
        let _ = k.save();
    }
}

/// One round with the server: before the first push what's there comes down first and the records made before
/// joining take this phone's ids (Plenty Core's `Engine::ready_to_push`); then your own things come back after a
/// reinstall or on a new phone (`Engine::sync_restoring`), and what's waiting is sent and what's new fetched. What was
/// sent and fetched, or the problem in plain words.
pub fn round(client: &Client, k: &mut Kept, phone: &dyn Phone) -> Result<(usize, usize), String> {
    let _ = client.hello();
    let dir = k.dir().to_path_buf();
    let key = crate::wifikey::open_key(k, phone);
    let prefix = client.prefix().unwrap_or_default();
    let person = client.person_id().unwrap_or_default();
    let before = k.state.me.clone();
    let due = plenty_store::rekey::due(&k.store, crate::COLLECTION, &prefix);
    let mut moved = None;
    let ready = {
        let source = Source(&k.store, key.as_ref());
        Engine::new(client, &source).ready_to_push(due, || {
            moved = Some(plenty_store::rekey::on_join(
                &k.store,
                crate::COLLECTION,
                &prefix,
                |id, _| joined_id(id, &before, &person, &prefix),
            )?);
            Ok(())
        })
    };
    if let Some(m) = moved {
        follow(k, &m);
    }
    let result = ready.and_then(|()| {
        let source = Source(&k.store, key.as_ref());
        let restore = Restore(
            plenty_store::StoreRestore::new(&k.store, &prefix, &[crate::COLLECTION]),
            key.as_ref(),
        );
        Engine::new(client, &source)
            .sync_restoring(&restore)
            .map(|(r, _)| r)
    });
    let report = match result {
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

    fn fields(v: Value) -> serde_json::Map<String, Value> {
        v.as_object().cloned().unwrap()
    }

    #[test]
    fn records_made_before_joining_sync_under_the_phones_prefix() {
        let dir = tempfile::tempdir().unwrap();
        let mut k = Kept::open(dir.path()).unwrap();
        k.put(
            "1abcd",
            fields(json!({"kind": "folder", "name": "Tickets"})),
            1,
        )
        .unwrap();
        k.put(
            "2abcd",
            fields(json!({"kind": "code", "content": "text", "format": "QR_CODE", "text": "hi", "folder": "1abcd"})),
            1,
        )
        .unwrap();
        k.put(
            ".mycard",
            fields(json!({"kind": "mycard", "name": "Sam"})),
            1,
        )
        .unwrap();
        k.state.widget_code = "2abcd".into();
        let p = "dev_abcdefgh.";
        own_ids(&mut k, p, "per_aaaaaaaa").unwrap();
        let mut sent: Vec<String> = k
            .store
            .pending(crate::COLLECTION)
            .unwrap()
            .into_iter()
            .map(|x| x.change.id)
            .collect();
        sent.sort();
        assert_eq!(
            sent,
            vec![
                format!("{p}1abcd"),
                format!("{p}2abcd"),
                "per_aaaaaaaa.mycard".to_string()
            ]
        );
        // the code is still in its folder, still on the widget
        assert_eq!(
            k.fields(&format!("{p}2abcd")).unwrap()["folder"],
            json!(format!("{p}1abcd"))
        );
        assert_eq!(k.state.widget_code, format!("{p}2abcd"));
    }

    #[test]
    fn a_wifi_password_never_goes_to_the_server_and_stays_here() {
        let here = json!({"kind": "code", "content": "wifi", "format": "QR_CODE", "text": "WIFI:T:WPA;S:Home;P:hunter22;;"});
        let out = outgoing(&here, None);
        assert!(!out.to_string().contains("hunter22"));
        assert_eq!(incoming(&out, Some(&here), None)["text"], here["text"]);
        let folder = json!({"kind": "folder", "name": "Pantry"});
        assert_eq!(outgoing(&folder, None), folder);
    }
}
