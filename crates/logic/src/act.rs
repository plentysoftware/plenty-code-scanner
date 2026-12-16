//! The changes people make (design handover §5, §8): a scan kept in History (the same code again goes to the top
//! with its count), a made code, favourites, folders, notes, "Keep on this phone only", the bin with Undo, count
//! lists and My card. Each change is kept at once and Plenty Connect hears of it a few seconds later.

use codescanner::history::{self, Saved, Scan};
use codescanner::model::{self, Code, Count, Folder, MyCard, SearchSite, Style};
use serde_json::{Map, Value};

use crate::keep::Kept;
use crate::phone::{jobs, Phone};
use crate::COLLECTION;

/// A new id: the server's device prefix once joined, then a count and some randomness.
pub fn next_id(k: &mut Kept, phone: &dyn Phone, prefix: &str) -> String {
    k.state.n += 1;
    let _ = k.save();
    format!("{prefix}{:x}{:04x}", k.state.n, phone.seed() & 0xFFFF)
}

fn changed(phone: &dyn Phone) {
    phone.run_job(jobs::SYNC, true);
    phone.widgets_changed();
}

/// What a scan did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Kept1 {
    /// A new code in History, with its id.
    New(String),
    /// Seen before: it went to the top (its id, the times now).
    Again(String, u32),
    /// Not kept (Save to History is off): shown only.
    NotKept,
}

/// A code was scanned: kept in History (unless Save to History is off), or the same one moved to the top.
pub fn scanned(k: &mut Kept, phone: &dyn Phone, prefix: &str, scan: &Scan) -> Kept1 {
    if !k.on("codes.scan.save") {
        return Kept1::NotKept;
    }
    let now = phone.now();
    match history::record(&k.codes(), scan, now) {
        Saved::Again(id, c) => {
            let times = c.times;
            let _ = k.put(&id, model::fields("code", &c), now);
            changed(phone);
            Kept1::Again(id, times)
        }
        Saved::New(c) => {
            let id = next_id(k, phone, prefix);
            if k.put(&id, model::fields("code", &c), now).is_err() {
                return Kept1::NotKept;
            }
            changed(phone);
            Kept1::New(id)
        }
    }
}

/// A code shown but not kept, as History would keep it.
pub fn unkept(scan: &Scan, now: i64) -> Code {
    match history::record(&[], scan, now) {
        Saved::New(c) | Saved::Again(_, c) => c,
    }
}

/// Keeps a made code (or saves changes to one, with `id`): its id.
#[allow(clippy::too_many_arguments)]
pub fn save_made(
    k: &mut Kept,
    phone: &dyn Phone,
    prefix: &str,
    id: Option<&str>,
    format: &str,
    text: &str,
    title: &str,
    design: Option<Value>,
) -> Option<String> {
    let now = phone.now();
    let (content, auto_title) = codescanner::kinds::describe(format, text);
    let mut c = id.and_then(|i| k.code(i)).unwrap_or(Code {
        origin: "made".into(),
        source: "made".into(),
        first_seen: now,
        times: 1,
        ..Code::default()
    });
    c.format = format.into();
    c.text = text.into();
    c.content = content.into();
    c.title = if title.trim().is_empty() {
        auto_title
    } else {
        title.trim().to_string()
    };
    c.last_seen = now;
    if design.is_some() {
        c.design = design;
    }
    let id = match id {
        Some(i) => i.to_string(),
        None => next_id(k, phone, prefix),
    };
    k.put(&id, model::fields("code", &c), now).ok()?;
    changed(phone);
    Some(id)
}

/// Changes a code's fields (`favourite`, `title`, `note`, `folder`, `private`, `tags`…) and keeps it.
pub fn change_code(k: &mut Kept, phone: &dyn Phone, id: &str, f: impl FnOnce(&mut Code)) -> bool {
    let Some(mut c) = k.code(id) else {
        return false;
    };
    f(&mut c);
    let ok = k.put(id, model::fields("code", &c), phone.now()).is_ok();
    changed(phone);
    ok
}

/// "Keep on this phone only": the code never leaves this phone (or may again).
pub fn phone_only(k: &mut Kept, phone: &dyn Phone, id: &str, on: bool) -> bool {
    let ok = change_code(k, phone, id, |c| c.phone_only = on);
    let _ = k.store.set_here_only(COLLECTION, id, on);
    ok
}

/// Moves records to the bin (answer 36: straight there, with Undo). Gives how many went.
pub fn to_bin(k: &mut Kept, phone: &dyn Phone, ids: &[String]) -> usize {
    let now = phone.now();
    let n = ids
        .iter()
        .filter(|id| k.store.delete(COLLECTION, id, now).is_ok())
        .count();
    if ids.contains(&k.state.widget_code) {
        k.state.widget_code.clear();
        let _ = k.save();
    }
    changed(phone);
    n
}

/// Puts records back from the bin (Undo, or the bin's Put back).
pub fn put_back(k: &mut Kept, phone: &dyn Phone, ids: &[String]) {
    for id in ids {
        let _ = k.store.put_back(COLLECTION, id);
    }
    changed(phone);
}

/// A new folder: its id.
pub fn new_folder(k: &mut Kept, phone: &dyn Phone, prefix: &str, name: &str) -> Option<String> {
    let name = name.trim();
    if name.is_empty() {
        return None;
    }
    let order = k.folders().len() as i64;
    let f = Folder {
        name: name.into(),
        order,
        ..Folder::default()
    };
    let id = next_id(k, phone, prefix);
    k.put(&id, model::fields("folder", &f), phone.now()).ok()?;
    changed(phone);
    Some(id)
}

/// Renames a folder.
pub fn rename_folder(k: &mut Kept, phone: &dyn Phone, id: &str, name: &str) -> bool {
    let Some(mut f) = k.fields(id).and_then(|m| model::read::<Folder>(&m)) else {
        return false;
    };
    if name.trim().is_empty() {
        return false;
    }
    f.name = name.trim().into();
    let ok = k.put(id, model::fields("folder", &f), phone.now()).is_ok();
    changed(phone);
    ok
}

/// Keeps a style under a name: its id.
pub fn save_style(
    k: &mut Kept,
    phone: &dyn Phone,
    prefix: &str,
    name: &str,
    design: Value,
) -> Option<String> {
    let s = Style {
        name: name.trim().into(),
        design,
        ..Style::default()
    };
    let id = next_id(k, phone, prefix);
    k.put(&id, model::fields("style", &s), phone.now()).ok()?;
    changed(phone);
    Some(id)
}

/// Starts a count list (scans in Count mode go into it): its id.
pub fn start_count(k: &mut Kept, phone: &dyn Phone, prefix: &str, name: &str) -> Option<String> {
    let c = Count {
        name: name.into(),
        started: phone.now(),
        ..Count::default()
    };
    let id = next_id(k, phone, prefix);
    k.put(&id, model::fields("count", &c), phone.now()).ok()?;
    k.state.count = id.clone();
    let _ = k.save();
    Some(id)
}

/// The count list being scanned into.
pub fn current_count(k: &Kept) -> Option<(String, Count)> {
    let id = k.state.count.clone();
    let m = k.fields(&id)?;
    Some((id, model::read::<Count>(&m)?))
}

/// Changes the count list being scanned into.
pub fn change_count(k: &mut Kept, phone: &dyn Phone, f: impl FnOnce(&mut Count)) -> bool {
    let Some((id, mut c)) = current_count(k) else {
        return false;
    };
    f(&mut c);
    k.put(&id, model::fields("count", &c), phone.now()).is_ok()
}

/// Finish and save: rows at 0 dropped, the list kept, Count mode leaves it.
pub fn finish_count(k: &mut Kept, phone: &dyn Phone) -> bool {
    let now = phone.now();
    let ok = change_count(k, phone, |c| c.finish(now));
    k.state.count.clear();
    let _ = k.save();
    changed(phone);
    ok
}

/// Keeps My card.
pub fn save_card(k: &mut Kept, phone: &dyn Phone, card: &MyCard) -> bool {
    let id = model::mycard_id(&k.me());
    let ok = k
        .put(&id, model::fields("mycard", card), phone.now())
        .is_ok();
    changed(phone);
    ok
}

/// Keeps the search sites (the whole list, in its order), replacing the starting ones.
pub fn save_sites(k: &mut Kept, phone: &dyn Phone, prefix: &str, sites: &[(String, String)]) {
    let old: Vec<String> = k
        .of_kind("searchsite")
        .into_iter()
        .map(|(id, _)| id)
        .collect();
    let now = phone.now();
    for id in &old {
        let _ = k.store.delete(COLLECTION, id, now);
    }
    for (i, (name, template)) in sites.iter().enumerate() {
        let s = SearchSite {
            name: name.clone(),
            template: template.clone(),
            order: i as i64,
            ..SearchSite::default()
        };
        let id = next_id(k, phone, prefix);
        let _ = k.put(&id, model::fields("searchsite", &s), now);
    }
    changed(phone);
}

/// Brings in records from an import (ids already checked as new).
pub fn take_in(
    k: &mut Kept,
    phone: &dyn Phone,
    records: Vec<(String, Map<String, Value>)>,
) -> usize {
    let now = phone.now();
    let n = records
        .into_iter()
        .filter(|(id, m)| k.put(id, m.clone(), now).is_ok())
        .count();
    changed(phone);
    n
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::phone::fake::Fake;

    fn scan(t: &str) -> Scan {
        Scan {
            format: "QR_CODE".into(),
            text: t.into(),
            source: "camera".into(),
        }
    }

    #[test]
    fn scans_keep_and_the_same_code_goes_to_the_top() {
        let dir = tempfile::tempdir().unwrap();
        let phone = Fake::new(dir.path());
        let mut k = Kept::open(dir.path()).unwrap();
        let Kept1::New(id) = scanned(&mut k, &phone, "p.", &scan("https://example.org")) else {
            panic!()
        };
        assert!(id.starts_with("p."));
        assert_eq!(
            scanned(&mut k, &phone, "p.", &scan("https://example.org")),
            Kept1::Again(id.clone(), 2)
        );
        assert_eq!(k.code(&id).unwrap().content, "link");
        k.settings
            .insert("codes.scan.save".into(), Value::Bool(false));
        assert_eq!(
            scanned(&mut k, &phone, "p.", &scan("other")),
            Kept1::NotKept
        );
    }

    #[test]
    fn the_bin_and_undo() {
        let dir = tempfile::tempdir().unwrap();
        let phone = Fake::new(dir.path());
        let mut k = Kept::open(dir.path()).unwrap();
        let id = save_made(
            &mut k,
            &phone,
            "",
            None,
            "EAN_13",
            "9300633603205",
            "",
            None,
        )
        .unwrap();
        assert!(change_code(&mut k, &phone, &id, |c| c.favourite = true));
        assert_eq!(to_bin(&mut k, &phone, std::slice::from_ref(&id)), 1);
        assert!(k.codes().is_empty());
        assert_eq!(k.bin().len(), 1);
        put_back(&mut k, &phone, std::slice::from_ref(&id));
        assert!(k.code(&id).unwrap().favourite);
    }

    #[test]
    fn count_lists_finish_without_zero_rows() {
        let dir = tempfile::tempdir().unwrap();
        let phone = Fake::new(dir.path());
        let mut k = Kept::open(dir.path()).unwrap();
        let id = start_count(&mut k, &phone, "", "Pantry").unwrap();
        change_count(&mut k, &phone, |c| {
            c.scanned("EAN_13", "1", "Oats");
            c.scanned("EAN_13", "2", "Rice");
            c.step(0, false);
        });
        assert!(finish_count(&mut k, &phone));
        let c = k.counts();
        assert_eq!(c[0].0, id);
        assert_eq!(c[0].1.lines.len(), 1);
        assert!(current_count(&k).is_none());
    }
}
