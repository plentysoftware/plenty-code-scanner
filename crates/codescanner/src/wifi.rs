//! Wi-Fi passwords (answer C2, 16 December 2026): **sealed when syncing through Plenty Connect**, so the server keeps
//! a Wi-Fi code's network name but never its password; **included when sharing** to someone, after a short note.
//!
//! The synced copy's `text` has the `P:` field taken out; the whole text goes in `sealed`, AES-256-GCM under the
//! person's own key, which only their phones hold. The key comes from a password the person types once on each phone
//! (Declan, 17 December 2026, "all yes": as Bookmarks' locked folders), kept beside the codes as a [`Lock`] (salt,
//! rounds and a check, never the key). Until it's set, the password simply stays on this phone (and a second phone
//! shows the network without it).

use plenty_codes::content::{self, Content};
use plenty_crypto::encoding::{b64u, unb64u};
/// The person's key for Wi-Fi passwords.
pub use plenty_crypto::keys::Key;
use plenty_crypto::keys::{gcm_open, gcm_seal, random_bytes};
use plenty_crypto::locked::password_key;
use serde_json::{json, Map, Value};

/// Rounds a new lock takes (PBKDF2-HMAC-SHA256, as Plenty Core's locked containers).
pub const ROUNDS: u32 = 600_000;
const MIN_ROUNDS: u32 = 10_000;
const MAX_ROUNDS: u32 = 5_000_000;
const PREFIX: &str = "pcl1:";
const CHECK: &[u8] = b"plenty-container-check-v1";
/// The lock record's kind.
pub const LOCK_KIND: &str = "wifilock";

/// What's kept beside the codes (the person's `<person>.wifilock` record, private, synced): enough to check a
/// password and make the key again, never the key. The same format as Plenty Core's `container::Lock` (Core
/// 0.29.0), so Codes can take that when it moves to a newer Core, with nothing to change in what's kept.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lock {
    /// The salt, base64url.
    pub salt: String,
    /// The rounds.
    pub rounds: u32,
    /// A known text sealed with the key.
    pub check: String,
}

impl Lock {
    /// A new lock for a password: the lock to keep, and the key.
    pub fn new(password: &str, rounds: u32) -> Option<(Lock, Key)> {
        if password.is_empty() {
            return None;
        }
        let rounds = rounds.clamp(MIN_ROUNDS, MAX_ROUNDS);
        let salt = random_bytes(16);
        let key = password_key(password, &salt, rounds);
        let iv = random_bytes(12);
        let sealed = gcm_seal(&key, &iv, CHECK, b"check").ok()?;
        let check = format!("{PREFIX}{}", b64u(&[iv, sealed].concat()));
        Some((
            Lock {
                salt: b64u(&salt),
                rounds,
                check,
            },
            key,
        ))
    }

    /// The key, if the password is the right one.
    pub fn key(&self, password: &str) -> Option<Key> {
        if !(MIN_ROUNDS..=MAX_ROUNDS).contains(&self.rounds) {
            return None;
        }
        let salt = unb64u(&self.salt).ok()?;
        let key = password_key(password, &salt, self.rounds);
        self.fits(&key).then_some(key)
    }

    /// Whether a key is this lock's (one kept under the Keystore, after the password changed on another phone).
    pub fn fits(&self, key: &Key) -> bool {
        let Some(bytes) = self.check.strip_prefix(PREFIX).and_then(|b| unb64u(b).ok()) else {
            return false;
        };
        if bytes.len() < 12 + 16 {
            return false;
        }
        let (iv, rest) = bytes.split_at(12);
        gcm_open(key, iv, rest, b"check").is_ok_and(|c| c == CHECK)
    }

    /// As a record's fields.
    pub fn to_fields(&self) -> Map<String, Value> {
        let mut m = Map::new();
        m.insert("kind".into(), Value::String(LOCK_KIND.into()));
        m.insert("salt".into(), Value::String(self.salt.clone()));
        m.insert("rounds".into(), json!(self.rounds));
        m.insert("check".into(), Value::String(self.check.clone()));
        m
    }

    /// From a record's fields.
    pub fn from_fields(m: &Map<String, Value>) -> Option<Lock> {
        Some(Lock {
            salt: m.get("salt")?.as_str()?.to_string(),
            rounds: u32::try_from(m.get("rounds")?.as_u64()?).ok()?,
            check: m.get("check")?.as_str()?.to_string(),
        })
    }
}

/// 12 random bytes, for sealing one Wi-Fi code.
pub fn new_iv() -> Vec<u8> {
    random_bytes(12)
}

/// A key as bytes (to seal under the Keystore) and back.
pub fn key_from(bytes: &[u8]) -> Option<Key> {
    Key::from_slice(bytes).ok()
}

/// Bytes as text to keep in a file (hex), and back.
pub fn to_text(bytes: &[u8]) -> String {
    hex(bytes)
}

/// Text kept by [`to_text`], as bytes again.
pub fn from_text(text: &str) -> Option<Vec<u8>> {
    unhex(text)
}

/// The note before sharing a Wi-Fi code with its password.
pub const SHARE_NOTE: &str = "This includes the Wi-Fi password";

/// The note to show before sharing this code, if any.
pub fn share_note(format: &str, text: &str) -> Option<&'static str> {
    match content::read(format, text) {
        Content::Wifi(w) if !w.password.is_empty() => Some(SHARE_NOTE),
        _ => None,
    }
}

fn without_password(text: &str) -> Option<String> {
    match content::read("QR_CODE", text) {
        Content::Wifi(mut w) if !w.password.is_empty() => {
            w.password.clear();
            w.security = if w.security.is_empty() {
                "WPA".into()
            } else {
                w.security
            };
            let mut s = content::make_wifi(&w);
            // keep the kind of security, so the other phone knows a password is needed
            if !s.contains("T:WPA") && !s.contains("T:WEP") {
                s = s.replacen("T:nopass", &format!("T:{}", w.security), 1);
            }
            Some(s)
        }
        _ => None,
    }
}

/// The copy of a code record that goes to Plenty Connect: a Wi-Fi password taken out of `text` and, with a key,
/// sealed in `sealed` (`iv` 12 random bytes). Other records go as they are (a code this phone can't open yet keeps
/// the `sealed` it came with).
pub fn for_sync(fields: &Map<String, Value>, key: Option<&Key>, iv: &[u8]) -> Map<String, Value> {
    let mut out = fields.clone();
    let text = fields.get("text").and_then(Value::as_str).unwrap_or("");
    let Some(public) = without_password(text) else {
        return out;
    };
    out.insert("text".into(), Value::String(public));
    out.remove("sealed");
    if let Some(k) = key {
        if let Ok(b) = gcm_seal(k, iv, text.as_bytes(), b"codes.wifi") {
            out.insert(
                "sealed".into(),
                json!({"v": 1, "iv": hex(iv), "box": hex(&b)}),
            );
        }
    }
    out
}

/// A record received from Plenty Connect, ready to keep: the sealed text opened with the key; without it (or
/// when it won't open), this phone's own password is kept if it has the same network, and the sealed copy is kept
/// too, to open once the password is typed here ([`open_kept`]).
pub fn received(
    incoming: &Map<String, Value>,
    local: Option<&Map<String, Value>>,
    key: Option<&Key>,
) -> Map<String, Value> {
    let mut out = incoming.clone();
    let sealed = out.remove("sealed");
    let opened = sealed.as_ref().and_then(|s| {
        let iv = unhex(s.get("iv")?.as_str()?)?;
        let b = unhex(s.get("box")?.as_str()?)?;
        String::from_utf8(gcm_open(key?, &iv, &b, b"codes.wifi").ok()?).ok()
    });
    if let Some(t) = opened {
        out.insert("text".into(), Value::String(t));
        return out;
    }
    if let Some(s) = sealed {
        out.insert("sealed".into(), s);
    }
    let local_text = local.and_then(|l| l.get("text")).and_then(Value::as_str);
    let incoming_text = incoming.get("text").and_then(Value::as_str);
    if let (Some(lt), Some(it)) = (local_text, incoming_text) {
        if without_password(lt).as_deref() == Some(it) {
            out.insert("text".into(), Value::String(lt.to_string()));
        }
    }
    out
}

/// A kept code with a sealed copy this phone couldn't open before, opened now that it has the key: its full text
/// back, the sealed copy gone. `None` when there's nothing to open (or it won't open).
pub fn open_kept(fields: &Map<String, Value>, key: &Key) -> Option<Map<String, Value>> {
    fields.get("sealed")?;
    let out = received(fields, None, Some(key));
    (!out.contains_key("sealed")).then_some(out)
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn unhex(s: &str) -> Option<Vec<u8>> {
    if !s.len().is_multiple_of(2) {
        return None;
    }
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(s.get(i..i + 2)?, 16).ok())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rec(text: &str) -> Map<String, Value> {
        json!({"kind": "code", "content": "wifi", "text": text})
            .as_object()
            .unwrap()
            .clone()
    }

    #[test]
    fn passwords_never_reach_the_server() {
        let r = rec("WIFI:T:WPA;S:Home;P:hunter22;;");
        let sent = for_sync(&r, None, &[0; 12]);
        let t = sent["text"].as_str().unwrap();
        assert!(!t.contains("hunter22"), "{t}");
        assert!(t.contains("S:Home") && t.contains("T:WPA"));
        assert!(!sent.contains_key("sealed"));
        // this phone keeps its password when its own copy comes back
        let back = received(&sent, Some(&r), None);
        assert_eq!(back["text"], "WIFI:T:WPA;S:Home;P:hunter22;;");
        // a phone that never had it shows the network without the password
        assert_eq!(received(&sent, None, None)["text"], sent["text"]);
    }

    #[test]
    fn sealed_with_the_persons_key() {
        let k = Key::from_slice(&[7; 32]).unwrap();
        let r = rec("WIFI:T:WPA;S:Home;P:hunter22;;");
        let sent = for_sync(&r, Some(&k), &[1; 12]);
        assert!(!sent.to_string_lossy().contains("hunter22"));
        assert_eq!(
            received(&sent, None, Some(&k))["text"],
            "WIFI:T:WPA;S:Home;P:hunter22;;"
        );
        let wrong = Key::from_slice(&[8; 32]).unwrap();
        assert!(!received(&sent, None, Some(&wrong))["text"]
            .as_str()
            .unwrap()
            .contains("hunter22"));
    }

    #[test]
    fn a_lock_made_from_a_password() {
        let (lock, key) = Lock::new("kettle reef night", 10_000).unwrap();
        let back = Lock::from_fields(&lock.to_fields()).unwrap();
        assert_eq!(back, lock);
        assert_eq!(lock.to_fields()["kind"], LOCK_KIND);
        let again = back.key("kettle reef night").unwrap();
        assert_eq!(again.bytes(), key.bytes());
        assert!(back.key("wrong").is_none());
        assert!(back.fits(&key));
        assert!(!back.fits(&Key::from_slice(&[9; 32]).unwrap()));
        assert!(Lock::new("", 10_000).is_none());
        assert_eq!(key_from(key.bytes()).unwrap().bytes(), key.bytes());
    }

    #[test]
    fn a_phone_without_the_key_keeps_the_sealed_copy_and_opens_it_later() {
        let k = Key::from_slice(&[7; 32]).unwrap();
        let r = rec("WIFI:T:WPA;S:Home;P:hunter22;;");
        let sent = for_sync(&r, Some(&k), &new_iv());
        // no key here yet: the network without its password, and the sealed copy kept
        let kept = received(&sent, None, None);
        assert!(!kept["text"].as_str().unwrap().contains("hunter22"));
        assert!(kept.contains_key("sealed"));
        // it goes on with its sealed copy if this phone sends it again
        assert_eq!(for_sync(&kept, None, &[0; 12])["sealed"], sent["sealed"]);
        // the password typed here: opened
        let opened = open_kept(&kept, &k).unwrap();
        assert_eq!(opened["text"], "WIFI:T:WPA;S:Home;P:hunter22;;");
        assert!(!opened.contains_key("sealed"));
        assert!(open_kept(&r, &k).is_none());
    }

    #[test]
    fn other_codes_go_as_they_are_and_sharing_says_so() {
        let r = rec("https://example.com");
        assert_eq!(for_sync(&r, None, &[0; 12]), r);
        assert_eq!(
            share_note("QR_CODE", "WIFI:S:Home;T:WPA;P:x;;"),
            Some(SHARE_NOTE)
        );
        assert_eq!(share_note("QR_CODE", "WIFI:S:Cafe;T:nopass;;"), None);
    }

    trait Lossy {
        fn to_string_lossy(&self) -> String;
    }
    impl Lossy for Map<String, Value> {
        fn to_string_lossy(&self) -> String {
            Value::Object(self.clone()).to_string()
        }
    }
}
