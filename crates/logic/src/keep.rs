//! What Codes keeps on the phone: its records in Plenty Core's store (one collection, `codes`, a `kind` in each),
//! the settings file (`codes-settings.json`, the `codes.` keys), the app's own state (`codes-app.json`) and the
//! product lookups' 30-day cache (`codes-lookups.json`, phone only). Every read is fresh from the store, so a sync or
//! another thread's change is always seen.

use std::path::{Path, PathBuf};

use codescanner::model::{self, Code, Count, Folder, MyCard, SearchSite, Style};
use plenty_store::Store;
use serde_json::{json, Map, Value};

use crate::COLLECTION;

/// The app's own state, beside the store.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct State {
    /// First open is done.
    pub welcomed: bool,
    /// This phone's own id while it isn't joined.
    pub me: String,
    /// A count for new ids.
    pub n: u64,
    /// The person's shared Plenty Core settings (look, accessibility, region, App lock), as Plenty Core keeps them.
    pub shared: Map<String, Value>,
    /// The backup folder the person picked (Android's address for it), or "".
    pub backup_tree: String,
    /// The person Plenty Connect knows on this phone, once joined ("" before).
    pub person: String,
    /// The count list being scanned into ("" for none).
    pub count: String,
    /// The code on the Favourite code widget ("" for none).
    pub widget_code: String,
    /// The Wi-Fi passwords' key, sealed under the Keystore (hex), once the password has been typed here ("" before).
    pub wifi_key: String,
}

impl State {
    fn read(v: &Value) -> State {
        let s = |k: &str| v.get(k).and_then(Value::as_str).unwrap_or("").to_string();
        State {
            welcomed: v.get("welcomed").and_then(Value::as_bool).unwrap_or(false),
            me: s("me"),
            n: v.get("n").and_then(Value::as_u64).unwrap_or(0),
            shared: v
                .get("shared")
                .and_then(Value::as_object)
                .cloned()
                .unwrap_or_default(),
            backup_tree: s("backupTree"),
            person: s("person"),
            count: s("count"),
            widget_code: s("widgetCode"),
            wifi_key: s("wifiKey"),
        }
    }

    fn to_value(&self) -> Value {
        json!({
            "welcomed": self.welcomed,
            "me": self.me,
            "n": self.n,
            "shared": self.shared,
            "backupTree": self.backup_tree,
            "person": self.person,
            "count": self.count,
            "widgetCode": self.widget_code,
            "wifiKey": self.wifi_key,
        })
    }
}

/// Plenty Connect's own small file (`codes-sync.json`): when the last sync worked, the last problem in plain words,
/// and how often to sync. Only the sync job and the Plenty Connect page write it.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SyncInfo {
    /// When the last sync worked (ms since 1970), 0 for never.
    pub last: i64,
    /// What went wrong the last time, or "".
    pub problem: String,
    /// Minutes between syncs (0: the usual 15).
    pub minutes: i64,
}

impl SyncInfo {
    /// Reads the file in `dir` (nothing yet: all empty).
    pub fn read(dir: &Path) -> SyncInfo {
        let v: Value = std::fs::read_to_string(dir.join("codes-sync.json"))
            .ok()
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or(Value::Null);
        SyncInfo {
            last: v.get("last").and_then(Value::as_i64).unwrap_or(0),
            problem: v
                .get("problem")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string(),
            minutes: v.get("minutes").and_then(Value::as_i64).unwrap_or(0),
        }
    }

    /// Changes the file in `dir`: reads it fresh, lets `f` change it, writes it.
    pub fn change(dir: &Path, f: impl FnOnce(&mut SyncInfo)) {
        let mut i = SyncInfo::read(dir);
        f(&mut i);
        let v = json!({"last": i.last, "problem": i.problem, "minutes": i.minutes});
        let _ = std::fs::write(dir.join("codes-sync.json"), v.to_string());
    }
}

/// Everything kept, open.
pub struct Kept {
    /// The store.
    pub store: Store,
    /// Codes' settings (`codes.` keys; missing ones have their starting value).
    pub settings: Map<String, Value>,
    /// The app's own state.
    pub state: State,
    dir: PathBuf,
}

/// Why something couldn't be kept.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem(pub String);

impl Kept {
    /// The folder everything is kept in.
    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// Opens (or makes) what's kept in `dir`.
    pub fn open(dir: &Path) -> Result<Kept, Problem> {
        std::fs::create_dir_all(dir).map_err(|e| Problem(e.to_string()))?;
        let store = Store::open(&dir.join("store")).map_err(|e| Problem(e.to_string()))?;
        let settings = std::fs::read_to_string(dir.join("codes-settings.json"))
            .ok()
            .and_then(|t| serde_json::from_str::<Value>(&t).ok())
            .and_then(|v| v.as_object().cloned())
            .unwrap_or_default();
        let state = std::fs::read_to_string(dir.join("codes-app.json"))
            .ok()
            .and_then(|t| serde_json::from_str::<Value>(&t).ok())
            .map(|v| State::read(&v))
            .unwrap_or_default();
        Ok(Kept {
            store,
            settings,
            state,
            dir: dir.to_path_buf(),
        })
    }

    /// Writes the settings file and the state (each written whole, through a temporary file).
    pub fn save(&self) -> Result<(), Problem> {
        write_whole(
            &self.dir.join("codes-settings.json"),
            &Value::Object(self.settings.clone()).to_string(),
        )?;
        write_whole(
            &self.dir.join("codes-app.json"),
            &self.state.to_value().to_string(),
        )
    }

    /// A setting (its starting value when not set).
    pub fn setting(&self, key: &str) -> Value {
        codescanner::settings::get(&self.settings, key)
    }

    /// A switch.
    pub fn on(&self, key: &str) -> bool {
        codescanner::settings::on(&self.settings, key)
    }

    /// A setting as words.
    pub fn text(&self, key: &str) -> String {
        match self.setting(key) {
            Value::String(s) => s,
            Value::Number(n) => n.to_string(),
            Value::Bool(b) => b.to_string(),
            _ => String::new(),
        }
    }

    /// Every record of a kind, with its id (records that can't be read are left alone, never a crash).
    pub fn of_kind(&self, kind: &str) -> Vec<(String, Map<String, Value>)> {
        self.store
            .list(COLLECTION)
            .unwrap_or_default()
            .into_iter()
            .filter(|s| !s.deleted)
            .filter_map(|s| {
                let m = s.data.as_object()?.clone();
                (m.get("kind").and_then(Value::as_str) == Some(kind)).then_some((s.id, m))
            })
            .collect()
    }

    fn typed<T: serde::de::DeserializeOwned>(&self, kind: &str) -> Vec<(String, T)> {
        self.of_kind(kind)
            .into_iter()
            .filter_map(|(id, m)| Some((id, model::read::<T>(&m)?)))
            .collect()
    }

    /// Every code (scanned and made), with its id.
    pub fn codes(&self) -> Vec<(String, Code)> {
        self.typed("code")
    }

    /// One code.
    pub fn code(&self, id: &str) -> Option<Code> {
        let m = self.fields(id)?;
        (m.get("kind").and_then(Value::as_str) == Some("code"))
            .then(|| model::read::<Code>(&m))
            .flatten()
    }

    /// The folders, in their order.
    pub fn folders(&self) -> Vec<(String, Folder)> {
        let mut v: Vec<(String, Folder)> = self.typed("folder");
        v.sort_by(|a, b| a.1.order.cmp(&b.1.order).then(a.1.name.cmp(&b.1.name)));
        v
    }

    /// The saved styles.
    pub fn styles(&self) -> Vec<(String, Style)> {
        let mut v: Vec<(String, Style)> = self.typed("style");
        v.sort_by(|a, b| a.1.name.cmp(&b.1.name));
        v
    }

    /// The count lists, newest first.
    pub fn counts(&self) -> Vec<(String, Count)> {
        let mut v: Vec<(String, Count)> = self.typed("count");
        v.sort_by_key(|c| std::cmp::Reverse(c.1.started));
        v
    }

    /// The search sites, in their order (the six starting ones until any are kept).
    pub fn sites(&self) -> Vec<(String, SearchSite)> {
        let mut v: Vec<(String, SearchSite)> = self.typed("searchsite");
        if v.is_empty() {
            return codescanner::sites::STARTING
                .iter()
                .enumerate()
                .map(|(i, (name, t))| {
                    (
                        format!("site{i}"),
                        SearchSite {
                            name: (*name).into(),
                            template: (*t).into(),
                            order: i as i64,
                            ..SearchSite::default()
                        },
                    )
                })
                .collect();
        }
        v.sort_by_key(|s| s.1.order);
        v
    }

    /// This person's card, if made.
    pub fn my_card(&self) -> Option<MyCard> {
        let id = model::mycard_id(&self.me());
        let m = self.fields(&id)?;
        model::read::<MyCard>(&m)
    }

    /// One record's fields.
    pub fn fields(&self, id: &str) -> Option<Map<String, Value>> {
        self.store
            .get(COLLECTION, id)
            .ok()
            .flatten()
            .filter(|s| !s.deleted)
            .and_then(|s| s.data.as_object().cloned())
    }

    /// Keeps a record under `id` (it's marked to be sent, unless it stays on this phone).
    pub fn put(&self, id: &str, fields: Map<String, Value>, now: i64) -> Result<(), Problem> {
        let here = fields
            .get("phoneOnly")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        self.store
            .put(COLLECTION, id, Value::Object(fields), now)
            .map_err(|e| Problem(e.to_string()))?;
        if here {
            let _ = self.store.set_here_only(COLLECTION, id, true);
        }
        Ok(())
    }

    /// The person on this phone: Plenty Connect's id once joined, else this phone's own.
    pub fn me(&self) -> String {
        if self.state.person.is_empty() {
            self.state.me.clone()
        } else {
            self.state.person.clone()
        }
    }

    /// What's in the bin from Codes: (id, title, when it went).
    pub fn bin(&self) -> Vec<(String, String, i64)> {
        self.store
            .bin(COLLECTION)
            .unwrap_or_default()
            .into_iter()
            .map(|s| {
                let title = s
                    .data
                    .get("title")
                    .or_else(|| s.data.get("name"))
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string();
                (s.id, title, s.deleted_at.unwrap_or(0))
            })
            .collect()
    }

    /// A product lookup kept on this phone (`service:number`), if under 30 days old: the answer's body.
    pub fn cached(&self, key: &str, now: i64) -> Option<String> {
        let v = self.lookups();
        let e = v.get(key)?;
        let at = e.get("at").and_then(Value::as_i64)?;
        codescanner::lookups::fresh(at, now)
            .then(|| e.get("body").and_then(Value::as_str).map(str::to_string))
            .flatten()
    }

    /// Keeps a lookup's answer (phone only), dropping those over 30 days old.
    pub fn cache(&self, key: &str, body: &str, now: i64) {
        let mut v = self.lookups();
        v.retain(|_, e| {
            e.get("at")
                .and_then(Value::as_i64)
                .is_some_and(|at| codescanner::lookups::fresh(at, now))
        });
        v.insert(key.into(), json!({"at": now, "body": body}));
        let _ = write_whole(
            &self.dir.join("codes-lookups.json"),
            &Value::Object(v).to_string(),
        );
    }

    /// Forgets every kept lookup.
    pub fn clear_cache(&self) {
        let _ = std::fs::remove_file(self.dir.join("codes-lookups.json"));
    }

    fn lookups(&self) -> Map<String, Value> {
        std::fs::read_to_string(self.dir.join("codes-lookups.json"))
            .ok()
            .and_then(|t| serde_json::from_str::<Value>(&t).ok())
            .and_then(|v| v.as_object().cloned())
            .unwrap_or_default()
    }
}

fn write_whole(path: &Path, text: &str) -> Result<(), Problem> {
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, text).map_err(|e| Problem(e.to_string()))?;
    std::fs::rename(&tmp, path).map_err(|e| Problem(e.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn records_and_settings_keep() {
        let dir = tempfile::tempdir().unwrap();
        let mut k = Kept::open(dir.path()).unwrap();
        let c = Code {
            origin: "scanned".into(),
            format: "QR_CODE".into(),
            text: "hello".into(),
            content: "text".into(),
            title: "hello".into(),
            ..Code::default()
        };
        k.put("c1", model::fields("code", &c), 1).unwrap();
        assert_eq!(k.codes().len(), 1);
        assert_eq!(k.code("c1").unwrap().text, "hello");
        assert_eq!(k.sites().len(), 6, "the starting sites");
        assert!(k.on("codes.scan.beep"));
        k.settings.insert("codes.scan.beep".into(), json!(false));
        k.state.welcomed = true;
        k.save().unwrap();
        drop(k);
        let back = Kept::open(dir.path()).unwrap();
        assert!(back.state.welcomed);
        assert!(!back.on("codes.scan.beep"));
        back.cache("off:123", "{}", 5);
        assert_eq!(back.cached("off:123", 6).as_deref(), Some("{}"));
        assert_eq!(back.cached("off:123", 5 + 31 * 86_400_000), None);
    }
}
