//! Your data and Backups (design handover §7.7): Codes' backup (Plenty Core's Export everything zip: every record and
//! the settings), bringing one back (adding only what isn't there), Export as JSON, History as CSV, count lists as
//! CSV, and bringing in a CSV (one column of codes). Daily backups go to the app's own `backups` folder, the newest 7
//! kept. Wi-Fi passwords are in this phone's own backups and exports (they're the person's own files).

use std::io::Cursor;

use codescanner::history::Scan;
use plenty_backup::everything::{self, Entry as ZipEntry, Info, Part};
use plenty_store::binfile;
use serde_json::{json, Map, Value};

use crate::keep::Kept;
use crate::phone::{tz, Phone};
use crate::{w, COLLECTION};

/// A day in ms.
pub const DAY: i64 = 24 * 60 * 60 * 1000;

fn stamp(phone: &dyn Phone, fmt: &str) -> String {
    jiff::Timestamp::from_millisecond(phone.now())
        .map(|t| t.to_zoned(tz(phone)).strftime(fmt).to_string())
        .unwrap_or_default()
}

/// The backup file's name for now ("plenty-codescanner-2026-12-17-0302.zip").
pub fn backup_name(phone: &dyn Phone) -> String {
    format!("plenty-codescanner-{}.zip", stamp(phone, "%Y-%m-%d-%H%M"))
}

/// Codes' backup: every record (with its id and share), the recycle bin (Plenty Core's `bin.json`, each with its
/// deletion day) and the settings.
pub fn backup(k: &Kept, phone: &dyn Phone) -> Result<Vec<u8>, String> {
    let now = phone.now();
    let records: Vec<Value> = k
        .store
        .list(COLLECTION)
        .unwrap_or_default()
        .into_iter()
        .map(|s| json!({"id": s.id, "share": s.share, "deleted": s.deleted, "deletedAt": s.deleted_at, "data": s.data}))
        .collect();
    let data = serde_json::to_vec(&json!({"collection": COLLECTION, "records": records}))
        .map_err(|e| e.to_string())?;
    let settings = Value::Object(k.settings.clone()).to_string().into_bytes();
    let parts = vec![
        Part::new("data:codes", &["data"], move || {
            Ok(ZipEntry::bytes("data/codes.json", data))
        }),
        Part::new("settings", &["settings"], move || {
            Ok(ZipEntry::bytes("settings.json", settings))
        }),
        everything::bin_part(|| {
            binfile::write(&k.store, &[COLLECTION], now).map_err(|e| e.to_string())
        }),
    ];
    let info = Info {
        app: crate::APP_ID.into(),
        app_name: w("app_name"),
        version: Some(crate::VERSION.into()),
        made: phone.now(),
    };
    let mut out = Cursor::new(Vec::new());
    everything::write(&mut out, parts, &info).map_err(|e| e.to_string())?;
    Ok(out.into_inner())
}

/// Brings a backup back: records that aren't here are added, and the bin's go back into the bin with their own
/// deletion day (Plenty Core's `bin.json`; a backup made before it kept them in `data/codes.json` marked as deleted,
/// and those still come back to the bin). Gives how many were added.
pub fn restore(k: &mut Kept, phone: &dyn Phone, zip: &[u8]) -> Result<usize, String> {
    let mut data = Vec::new();
    let Some(opened) = everything::open(Cursor::new(zip), &mut data).map_err(|e| e.to_string())?
    else {
        return Err(w("cs_not_a_backup"));
    };
    let v: Value = serde_json::from_slice(&data).map_err(|_| w("cs_not_a_backup"))?;
    let mut added = 0;
    for r in v
        .get("records")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
    {
        let (Some(id), Some(d)) = (r.get("id").and_then(Value::as_str), r.get("data")) else {
            continue;
        };
        let kind = d.get("kind").and_then(Value::as_str).unwrap_or("");
        if id.is_empty()
            || id.len() > 128
            || !codescanner::model::KINDS.contains(&kind)
            || k.store.get(COLLECTION, id).ok().flatten().is_some()
        {
            continue;
        }
        // a backup made before bin.json: the bin's keep the day they were deleted, so their 30 days run on (older
        // backups: from now)
        let binned = r.get("deleted").and_then(Value::as_bool) == Some(true);
        let deleted_at = r
            .get("deletedAt")
            .and_then(Value::as_i64)
            .unwrap_or_else(|| phone.now());
        if binned && phone.now() - deleted_at >= 30 * 86_400_000 {
            continue;
        }
        if k.store.put(COLLECTION, id, d.clone(), phone.now()).is_ok() {
            added += 1;
            if binned {
                let _ = k.store.delete(COLLECTION, id, deleted_at);
            }
        }
    }
    if let Some(bin) = opened.bin() {
        added += binfile::restore(&k.store, bin, &[COLLECTION], phone.now()).unwrap_or(0);
    }
    Ok(added)
}

/// Whether a daily backup is due (the last over 24 hours ago).
pub fn backup_due(last: i64, now: i64) -> bool {
    now - last >= DAY
}

/// Writes a daily backup into `dir`, keeping the newest 7.
pub fn daily_backup(k: &Kept, phone: &dyn Phone, dir: &std::path::Path) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let bytes = backup(k, phone)?;
    std::fs::write(dir.join(backup_name(phone)), bytes).map_err(|e| e.to_string())?;
    let mut names: Vec<String> = std::fs::read_dir(dir)
        .map_err(|e| e.to_string())?
        .filter_map(|e| e.ok()?.file_name().into_string().ok())
        .filter(|n| n.starts_with("plenty-codescanner-") && n.ends_with(".zip"))
        .collect();
    names.sort();
    while names.len() > 7 {
        let old = names.remove(0);
        let _ = std::fs::remove_file(dir.join(old));
    }
    Ok(())
}

fn all_records(k: &Kept) -> Vec<(String, Map<String, Value>)> {
    k.store
        .list(COLLECTION)
        .unwrap_or_default()
        .into_iter()
        .filter(|s| !s.deleted)
        .filter_map(|s| Some((s.id, s.data.as_object()?.clone())))
        .collect()
}

/// Export as JSON (`{"app":"codescanner","format":1,…}`).
pub fn json_export(k: &Kept) -> String {
    codescanner::export::to_json(&all_records(k))
}

/// Brings in a JSON export: only what isn't here. The words to say.
pub fn json_import(k: &mut Kept, phone: &dyn Phone, text: &str) -> String {
    match codescanner::export::from_json(text, &all_records(k)) {
        Ok(b) => {
            crate::act::take_in(k, phone, b.records);
            b.words
        }
        Err(p) => p.words().to_string(),
    }
}

/// History as CSV (the formula guard on every cell).
pub fn history_csv(k: &Kept, phone: &dyn Phone) -> String {
    let folders = k.folders();
    let codes: Vec<codescanner::model::Code> = k
        .codes()
        .into_iter()
        .filter(|(_, c)| !c.private)
        .map(|(_, c)| c)
        .collect();
    let zone = tz(phone);
    codescanner::export::history_csv(
        &codes,
        |ms| {
            jiff::Timestamp::from_millisecond(ms)
                .map(|t| {
                    let z = t.to_zoned(zone.clone());
                    (
                        z.strftime("%Y-%m-%d").to_string(),
                        z.strftime("%H:%M").to_string(),
                    )
                })
                .unwrap_or_default()
        },
        |id| {
            folders
                .iter()
                .find(|(f, _)| f == id)
                .map(|(_, f)| f.name.clone())
                .unwrap_or_default()
        },
    )
}

/// Every count list as CSV: (file name, CSV).
pub fn counts_csv(k: &Kept) -> Vec<(String, String)> {
    k.counts()
        .into_iter()
        .map(|(_, c)| {
            let name: String = c
                .name
                .chars()
                .map(|ch| if ch.is_alphanumeric() { ch } else { '-' })
                .collect();
            (format!("count-{name}.csv"), c.csv())
        })
        .collect()
}

/// The columns of a CSV file (its first row), to pick the one with the codes.
pub fn csv_columns(text: &str) -> Vec<String> {
    codescanner::batch::csv_columns(text, true)
}

/// Brings in a CSV's column of codes into History (each format guessed). Gives how many were added.
pub fn csv_import(
    k: &mut Kept,
    phone: &dyn Phone,
    prefix: &str,
    text: &str,
    column: usize,
    heading: bool,
) -> usize {
    let rows = codescanner::export::from_csv(text, heading, column, None);
    let mut n = 0;
    for (format, code, _title) in rows {
        let scan = Scan {
            format,
            text: code,
            source: "import".into(),
        };
        if matches!(
            crate::act::scanned(k, phone, prefix, &scan),
            crate::act::Kept1::New(_)
        ) {
            n += 1;
        }
    }
    n
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::phone::fake::Fake;

    #[test]
    fn a_backup_comes_back_and_json_round_trips() {
        let dir = tempfile::tempdir().unwrap();
        let phone = Fake::new(dir.path());
        let mut k = Kept::open(dir.path()).unwrap();
        crate::act::save_made(&mut k, &phone, "", None, "QR_CODE", "hello", "Hi", None).unwrap();
        let zip = backup(&k, &phone).unwrap();
        let json = json_export(&k);
        let other = tempfile::tempdir().unwrap();
        let mut k2 = Kept::open(other.path()).unwrap();
        assert_eq!(restore(&mut k2, &phone, &zip).unwrap(), 1);
        assert_eq!(
            restore(&mut k2, &phone, &zip).unwrap(),
            0,
            "only what isn't here"
        );
        let third = tempfile::tempdir().unwrap();
        let mut k3 = Kept::open(third.path()).unwrap();
        json_import(&mut k3, &phone, &json);
        assert_eq!(k3.codes().len(), 1);
        assert!(history_csv(&k, &phone).contains("hello"));
        assert!(restore(&mut k3, &phone, b"not a zip").is_err());
    }

    #[test]
    fn the_bin_goes_in_the_backup_and_comes_back_to_the_bin() {
        let dir = tempfile::tempdir().unwrap();
        let phone = Fake::new(dir.path());
        let mut k = Kept::open(dir.path()).unwrap();
        crate::act::save_made(&mut k, &phone, "", None, "QR_CODE", "kept", "Kept", None).unwrap();
        let gone = crate::act::save_made(&mut k, &phone, "", None, "QR_CODE", "gone", "Gone", None)
            .unwrap();
        assert_eq!(
            crate::act::to_bin(&mut k, &phone, std::slice::from_ref(&gone)),
            1
        );
        assert_eq!(k.bin().len(), 1);
        let zip = backup(&k, &phone).unwrap();
        let other = tempfile::tempdir().unwrap();
        let mut k2 = Kept::open(other.path()).unwrap();
        assert_eq!(
            restore(&mut k2, &phone, &zip).unwrap(),
            2,
            "the bin's code too"
        );
        let bin = k2.bin();
        assert_eq!(bin.len(), 1, "the binned code is back in the bin");
        assert_eq!(bin[0].0, gone);
        assert_eq!(k2.codes().len(), 1, "and not in History");
        // in Plenty Core's bin.json, not in the data file
        let mut data = Vec::new();
        let opened = everything::open(Cursor::new(&zip), &mut data)
            .unwrap()
            .unwrap();
        assert!(opened.bin().is_some());
        assert!(!String::from_utf8(data).unwrap().contains(&gone));
    }

    #[test]
    fn a_backup_from_before_bin_json_still_brings_its_bin_back() {
        let dir = tempfile::tempdir().unwrap();
        let phone = Fake::new(dir.path());
        let mut k = Kept::open(dir.path()).unwrap();
        crate::act::save_made(&mut k, &phone, "", None, "QR_CODE", "kept", "Kept", None).unwrap();
        let gone = crate::act::save_made(&mut k, &phone, "", None, "QR_CODE", "gone", "Gone", None)
            .unwrap();
        crate::act::to_bin(&mut k, &phone, std::slice::from_ref(&gone));
        // the backup as Codes wrote it before bin.json: the bin's records in data/codes.json, marked as deleted
        let records: Vec<Value> = k
            .store
            .list(COLLECTION)
            .unwrap()
            .into_iter()
            .chain(k.store.bin(COLLECTION).unwrap())
            .map(|s| json!({"id": s.id, "share": s.share, "deleted": s.deleted, "deletedAt": s.deleted_at, "data": s.data}))
            .collect();
        let data =
            serde_json::to_vec(&json!({"collection": COLLECTION, "records": records})).unwrap();
        let parts = vec![Part::new("data:codes", &["data"], move || {
            Ok(ZipEntry::bytes("data/codes.json", data))
        })];
        let info = Info {
            app: crate::APP_ID.into(),
            app_name: "Plenty Code Scanner".into(),
            version: Some("0.1.0".into()),
            made: phone.now(),
        };
        let mut zip = Cursor::new(Vec::new());
        everything::write(&mut zip, parts, &info).unwrap();
        let other = tempfile::tempdir().unwrap();
        let mut k2 = Kept::open(other.path()).unwrap();
        assert_eq!(restore(&mut k2, &phone, &zip.into_inner()).unwrap(), 2);
        assert_eq!(
            k2.bin().len(),
            1,
            "the old file's binned code is in the bin"
        );
        assert_eq!(k2.codes().len(), 1);
    }
}
