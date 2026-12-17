//! Wi-Fi passwords through Plenty Connect (Declan, 17 December 2026, "all yes"): sealed with a password the person
//! types once on each phone, as Bookmarks' locked folders. The first phone sets it: a lock (salt, rounds and a check,
//! never the key) goes beside the codes as the person's private `<person>.wifilock` record, and every Wi-Fi code with
//! a password is sent again, sealed. Each other phone types the same password once; its Wi-Fi codes that came sealed
//! open then. Each phone keeps the key under its Keystore. Until the password is set, a Wi-Fi password stays on the
//! phone, as before (`codescanner::wifi`).

use codescanner::wifi::{self, Key, Lock};
use serde_json::{Map, Value};

use crate::keep::Kept;
use crate::phone::Phone;

/// The fewest characters the password takes.
pub const MIN_CHARS: usize = 6;

/// Where Wi-Fi passwords stand on this phone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    /// Not joined to Plenty Connect: they stay on this phone.
    NotJoined,
    /// Joined, no password set yet: they stay on this phone.
    NotSet,
    /// Set on another phone; it hasn't been typed here yet.
    TypeHere,
    /// Sealed with the person's password, and this phone has the key.
    On,
}

/// The lock record's id for a person.
pub fn lock_id(person: &str) -> String {
    format!("{person}.{}", wifi::LOCK_KIND)
}

/// The person's lock, once one of their phones set the password.
pub fn lock_of(k: &Kept) -> Option<Lock> {
    if k.state.person.is_empty() {
        return None;
    }
    k.fields(&lock_id(&k.state.person))
        .and_then(|m| wifi::lock_from_fields(&m))
}

/// Where Wi-Fi passwords stand on this phone.
pub fn status(k: &Kept) -> Status {
    if k.state.person.is_empty() {
        Status::NotJoined
    } else if lock_of(k).is_none() {
        Status::NotSet
    } else if k.state.wifi_key.is_empty() {
        Status::TypeHere
    } else {
        Status::On
    }
}

fn keep_key(k: &mut Kept, phone: &dyn Phone, key: &Key) -> bool {
    let Some(sealed) = phone.seal(key.bytes()) else {
        return false;
    };
    k.state.wifi_key = wifi::to_text(&sealed);
    k.save().is_ok()
}

/// The key this phone keeps, opened from the Keystore, if it still fits the person's lock.
pub fn open_key(k: &Kept, phone: &dyn Phone) -> Option<Key> {
    if k.state.wifi_key.is_empty() {
        return None;
    }
    let lock = lock_of(k)?;
    let key = wifi::from_text(&k.state.wifi_key)
        .and_then(|s| phone.open_sealed(&s))
        .and_then(|b| wifi::key_from(&b))?;
    lock.fits(&key).then_some(key)
}

/// Every Wi-Fi code (id and fields).
fn wifi_codes(k: &Kept) -> Vec<(String, Map<String, Value>)> {
    k.of_kind("code")
        .into_iter()
        .filter(|(_, m)| m.get("content").and_then(Value::as_str) == Some("wifi"))
        .collect()
}

/// Sets the password the first time (joined, at least 6 characters): the lock is kept and synced, the key kept on
/// this phone, and every Wi-Fi code goes again, now with its password sealed. False when it can't be set.
pub fn set_password(k: &mut Kept, phone: &dyn Phone, password: &str, rounds: u32) -> bool {
    if k.state.person.is_empty() || password.chars().count() < MIN_CHARS || lock_of(k).is_some() {
        return false;
    }
    let Ok((lock, key)) = Lock::new(password, rounds) else {
        return false;
    };
    if !keep_key(k, phone, &key) {
        return false;
    }
    let now = phone.now();
    if k.put(&lock_id(&k.state.person), wifi::lock_fields(&lock), now)
        .is_err()
    {
        k.state.wifi_key.clear();
        let _ = k.save();
        return false;
    }
    for (id, m) in wifi_codes(k) {
        let _ = k.put(&id, m, now);
    }
    phone.run_job(crate::phone::jobs::SYNC, true);
    true
}

/// The password typed on another of the person's phones: right, and the key kept here; the Wi-Fi codes that came
/// sealed open now.
pub fn with_password(k: &mut Kept, phone: &dyn Phone, password: &str) -> bool {
    let Some(key) = lock_of(k).and_then(|l| l.key(password).ok()) else {
        return false;
    };
    if !keep_key(k, phone, &key) {
        return false;
    }
    let now = phone.now();
    for (id, m) in wifi_codes(k) {
        if let Some(opened) = wifi::open_kept(&m, &key) {
            let _ = k.put(&id, opened, now);
        }
    }
    phone.run_job(crate::phone::jobs::SYNC, true);
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::phone::fake::Fake;
    use serde_json::json;

    fn code(k: &Kept, id: &str, text: &str) {
        let m = json!({"kind": "code", "content": "wifi", "format": "QR_CODE", "text": text});
        k.put(id, m.as_object().unwrap().clone(), 1).unwrap();
    }

    #[test]
    fn set_once_typed_on_the_next_phone() {
        let dir = tempfile::tempdir().unwrap();
        let p = Fake::new(dir.path());
        let mut k = Kept::open(&dir.path().join("a")).unwrap();
        assert_eq!(status(&k), Status::NotJoined);
        assert!(!set_password(&mut k, &p, "kettle reef night", 10_000));
        k.state.person = "per_aaaaaaaa".into();
        assert_eq!(status(&k), Status::NotSet);
        code(&k, "c1", "WIFI:T:WPA;S:Home;P:hunter22;;");
        assert!(!set_password(&mut k, &p, "short", 10_000));
        assert!(set_password(&mut k, &p, "kettle reef night", 10_000));
        assert_eq!(status(&k), Status::On);
        let key = open_key(&k, &p).unwrap();
        // it goes sealed: the server never sees the password
        let out = crate::sync::outgoing(&k.fields("c1").map(Value::Object).unwrap(), Some(&key));
        assert!(!out.to_string().contains("hunter22"));
        assert!(out.get("sealed").is_some());
        // a second phone: the lock came, the code came sealed
        let mut k2 = Kept::open(&dir.path().join("b")).unwrap();
        k2.state.person = "per_aaaaaaaa".into();
        k2.put(
            &lock_id("per_aaaaaaaa"),
            k.fields(&lock_id("per_aaaaaaaa")).unwrap(),
            2,
        )
        .unwrap();
        let came = crate::sync::incoming(&out, None, None);
        k2.put("c1", came.as_object().unwrap().clone(), 2).unwrap();
        assert_eq!(status(&k2), Status::TypeHere);
        assert!(!k2.fields("c1").unwrap()["text"]
            .as_str()
            .unwrap()
            .contains("hunter22"));
        assert!(!with_password(&mut k2, &p, "wrong password"));
        assert!(with_password(&mut k2, &p, "kettle reef night"));
        assert_eq!(status(&k2), Status::On);
        assert_eq!(
            k2.fields("c1").unwrap()["text"],
            "WIFI:T:WPA;S:Home;P:hunter22;;"
        );
        assert!(open_key(&k2, &p).is_some());
    }
}
