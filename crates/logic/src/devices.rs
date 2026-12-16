//! Sync with another device (Settings › Other ways to sync): Codes' records go between the person's own paired
//! phones on the same Wi-Fi through Plenty Core's runner (`plenty_sync::phone::runner`), each under the same id on
//! every phone. A pairing is locked end to end, so a Wi-Fi code goes whole, password included, as Music's sign-ins do
//! (answer C2). Codes kept "on this phone only" never go. A phone joined to Plenty Connect leaves this to Plenty
//! Connect, so nothing goes twice.

use std::io::Read;

use plenty_store::Store;
use plenty_sync::phone::core::{FileRef, Records, Store as SyncStore};
use serde_json::{Map, Value};

/// The app's key for pairing.
pub const APP: &str = crate::APP;
/// The background job.
pub const JOB: &str = "other_sync";

/// Codes' records as the runner sees them.
pub struct Phones<'a> {
    /// The store.
    pub store: &'a Store,
    /// This phone is joined to Plenty Connect (which keeps the records in step instead).
    pub joined: bool,
}

impl SyncStore for Phones<'_> {
    fn records(&self, collection: &str) -> Result<Records, String> {
        Ok(self
            .store
            .list(collection)
            .map_err(|e| e.to_string())?
            .into_iter()
            .filter(|s| !s.deleted && !s.here_only)
            .filter_map(|s| s.data.as_object().cloned().map(|m| (s.id, m)))
            .collect())
    }
    fn include(&self, _collection: &str, _local: &str, data: &Map<String, Value>) -> bool {
        !self.joined
            && !data
                .get("phoneOnly")
                .and_then(Value::as_bool)
                .unwrap_or(false)
    }
    fn changed_of(&self, _collection: &str, data: &Map<String, Value>) -> Option<i64> {
        data.get("lastSeen")
            .and_then(Value::as_i64)
            .filter(|t| *t > 0)
            .or_else(|| plenty_sync::phone::core::changed_field(data))
    }
    fn shared_id_of(
        &self,
        _collection: &str,
        local: &str,
        _data: &Map<String, Value>,
    ) -> Option<String> {
        Some(local.to_string())
    }
    fn write(
        &self,
        collection: &str,
        local: Option<&str>,
        data: &Map<String, Value>,
    ) -> Result<Option<String>, String> {
        let Some(id) = local
            .map(str::to_string)
            .or_else(|| data.get("id").and_then(Value::as_str).map(str::to_string))
        else {
            return Ok(None);
        };
        let kind = data.get("kind").and_then(Value::as_str).unwrap_or("");
        if !codescanner::model::KINDS.contains(&kind) || id.is_empty() || id.len() > 128 {
            return Ok(None);
        }
        self.store
            .put(collection, &id, Value::Object(data.clone()), 0)
            .map_err(|e| e.to_string())?;
        Ok(Some(id))
    }
    fn delete(&self, collection: &str, local: &str) -> Result<(), String> {
        self.store
            .delete(collection, local, 0)
            .map_err(|e| e.to_string())
    }
    fn files(&self, _collection: &str, _data: &Map<String, Value>) -> Vec<FileRef> {
        Vec::new()
    }
    fn open_file(&self, _collection: &str, _file: &FileRef) -> Option<Box<dyn Read>> {
        None
    }
    fn save_file(&self, _collection: &str, _file: &FileRef, _path: &std::path::Path) -> bool {
        false
    }
}

/// When the next background sync with the other device runs (in seconds), from how often it's set to run.
pub fn next_in(now: i64, minutes: i64) -> i64 {
    plenty_sync::phone::runner::delay_to_slot(now, minutes.max(15)) / 1000
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn records_come_in_under_the_same_id_and_phone_only_stays() {
        let d = tempfile::tempdir().unwrap();
        let store = Store::open(d.path()).unwrap();
        let p = Phones {
            store: &store,
            joined: false,
        };
        let mut code = Map::new();
        code.insert("kind".into(), Value::String("code".into()));
        code.insert("text".into(), Value::String("WIFI:S:Home;P:x;;".into()));
        assert_eq!(
            p.write(crate::COLLECTION, Some("dev.c1"), &code)
                .unwrap()
                .as_deref(),
            Some("dev.c1")
        );
        let mut odd = Map::new();
        odd.insert("kind".into(), Value::String("rocket".into()));
        assert_eq!(p.write(crate::COLLECTION, Some("x"), &odd).unwrap(), None);
        assert!(p.include(crate::COLLECTION, "dev.c1", &code));
        code.insert("phoneOnly".into(), Value::Bool(true));
        assert!(!p.include(crate::COLLECTION, "dev.c1", &code));
    }
}
