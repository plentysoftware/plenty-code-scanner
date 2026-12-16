//! Code Scanner's settings (handover §7): every `codes.` key with its starting value, the phone-only (P) keys that
//! never sync or go in a Transfer file, and the protected keys an import can turn off but never on.

use serde_json::{json, Map, Value};

/// Every key and its starting value.
pub fn defaults() -> Vec<(&'static str, Value)> {
    vec![
        ("codes.scan.beep", json!(true)),
        ("codes.scan.buzz", json!(true)),
        ("codes.scan.save", json!(true)),
        ("codes.scan.autocopy", json!(false)),
        ("codes.scan.wait", json!("1")),
        ("codes.start_tab", json!("scan")),
        ("codes.scan.camera", json!("back")),
        ("codes.scan.keep_on", json!(true)),
        ("codes.scan.torch", json!(false)),
        (
            "codes.scan.formats",
            json!(plenty_codes::make::ALL
                .iter()
                .map(|f| f.key())
                .collect::<Vec<_>>()),
        ),
        ("codes.scan.inverted", json!(true)),
        ("codes.scan.try_harder", json!(true)),
        ("codes.scan.dup_warn", json!(true)),
        ("codes.scan.mode", json!("single")),
        ("codes.links.strip_tracking", json!(true)),
        ("codes.links.ask_browser", json!(false)),
        ("codes.lookup.pictures", json!(true)),
        ("codes.restock.show", json!(true)),
        ("codes.todo.list", json!("Shopping")),
        ("codes.ha.mode", json!("ask")),
        ("codes.make.fg", json!("#000000")),
        ("codes.make.bg", json!("#FFFFFF")),
        ("codes.make.dots", json!("square")),
        ("codes.make.corners", json!("square")),
        ("codes.make.ecc", json!("medium")),
        ("codes.make.margin", json!(4)),
        ("codes.save.kind", json!("png")),
        ("codes.save.size", json!(1024)),
        ("codes.save.folder", json!("Pictures/Codes")),
        ("codes.labels.paper", json!("a4")),
        ("codes.labels.preset", json!("21")),
        ("codes.nfc.read_open", json!(true)),
        ("codes.nfc.open_on_tap", json!(false)),
        ("codes.private.on", json!(false)),
        ("codes.online.off", json!(false)),
        ("codes.online.obf", json!(false)),
        ("codes.online.opff", json!(false)),
        ("codes.online.opf", json!(false)),
        ("codes.online.openlibrary", json!(false)),
        ("codes.online.musicbrainz", json!(false)),
        ("codes.online.unshorten", json!(false)),
    ]
}

/// Kept on this phone only: never synced, never in a Transfer file (in this phone's own backups only).
pub const PHONE_ONLY: [&str; 4] = [
    "codes.scan.camera",
    "codes.save.folder",
    "codes.nfc.open_on_tap",
    "codes.scan.mode",
];

/// An import or a synced settings copy can turn these off, never on.
pub const PROTECTED: [&str; 8] = [
    "codes.online.off",
    "codes.online.obf",
    "codes.online.opff",
    "codes.online.opf",
    "codes.online.openlibrary",
    "codes.online.musicbrainz",
    "codes.online.unshorten",
    "codes.private.on",
];

/// A setting's value: the one kept, or the starting value.
pub fn get(kept: &Map<String, Value>, key: &str) -> Value {
    kept.get(key)
        .cloned()
        .or_else(|| {
            defaults()
                .into_iter()
                .find(|(k, _)| *k == key)
                .map(|(_, v)| v)
        })
        .unwrap_or(Value::Null)
}

/// A switch's value.
pub fn on(kept: &Map<String, Value>, key: &str) -> bool {
    get(kept, key).as_bool().unwrap_or(false)
}

/// The settings copy that syncs or goes in a Transfer file (phone-only keys left out).
pub fn shareable(kept: &Map<String, Value>) -> Map<String, Value> {
    kept.iter()
        .filter(|(k, _)| k.starts_with("codes.") && !PHONE_ONLY.contains(&k.as_str()))
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect()
}

/// Takes in settings from an import or another device: unknown and phone-only keys ignored, protected switches only
/// ever turned off, values of the wrong type ignored.
pub fn take_in(kept: &mut Map<String, Value>, incoming: &Map<String, Value>) {
    let defs = defaults();
    for (k, v) in incoming {
        let Some((_, d)) = defs.iter().find(|(dk, _)| *dk == k.as_str()) else {
            continue;
        };
        if PHONE_ONLY.contains(&k.as_str())
            || std::mem::discriminant(d) != std::mem::discriminant(v)
        {
            continue;
        }
        if PROTECTED.contains(&k.as_str()) && v.as_bool() == Some(true) {
            continue;
        }
        kept.insert(k.clone(), v.clone());
    }
}

/// "1 of 6 on" for the Product lookups row.
pub fn lookups_on(kept: &Map<String, Value>) -> String {
    let n = crate::lookups::ALL
        .iter()
        .filter(|s| on(kept, s.key()))
        .count();
    format!("{n} of 6 on")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_lookup_starts_off() {
        let kept = Map::new();
        for s in crate::lookups::ALL {
            assert!(!on(&kept, s.key()));
        }
        assert!(on(&kept, "codes.scan.beep"));
        assert_eq!(lookups_on(&kept), "0 of 6 on");
        assert_eq!(
            get(&kept, "codes.scan.formats").as_array().unwrap().len(),
            15
        );
    }

    #[test]
    fn imports_never_turn_a_lookup_on_and_never_touch_phone_only_keys() {
        let mut kept = Map::new();
        kept.insert("codes.online.off".into(), json!(true));
        let incoming = json!({
            "codes.online.obf": true, "codes.online.off": false, "codes.scan.camera": "front",
            "codes.scan.beep": false, "codes.make.margin": "lots", "other.app": 1
        });
        take_in(&mut kept, incoming.as_object().unwrap());
        assert!(!on(&kept, "codes.online.obf"));
        assert!(!on(&kept, "codes.online.off"));
        assert_eq!(get(&kept, "codes.scan.camera"), "back");
        assert!(!on(&kept, "codes.scan.beep"));
        assert_eq!(get(&kept, "codes.make.margin"), 4);
        kept.insert("codes.save.folder".into(), json!("x"));
        assert!(!shareable(&kept).contains_key("codes.save.folder"));
    }
}
