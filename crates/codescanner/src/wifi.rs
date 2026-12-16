//! Wi-Fi passwords (answer C2, 16 December 2026): **sealed when syncing through Plenty Connect**, so the server keeps
//! a Wi-Fi code's network name but never its password; **included when sharing** to someone, after a short note.
//!
//! The synced copy's `text` has the `P:` field taken out; the whole text goes in `sealed`, AES-256-GCM under the
//! person's own key, which only their devices hold. Until Plenty Core gives every app that key, Codes is given none,
//! and the password simply stays on this phone (stricter than sealing; nothing is lost on this phone, and a second
//! phone shows the network without the password).

use plenty_codes::content::{self, Content};
use plenty_crypto::keys::{gcm_open, gcm_seal, Key};
use serde_json::{json, Map, Value};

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
/// sealed in `sealed` (`iv` 12 random bytes). Other records go as they are.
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
/// when it won't open), this phone's own password is kept if it has the same network.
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
    let local_text = local.and_then(|l| l.get("text")).and_then(Value::as_str);
    let incoming_text = incoming.get("text").and_then(Value::as_str);
    if let (Some(lt), Some(it)) = (local_text, incoming_text) {
        if without_password(lt).as_deref() == Some(it) {
            out.insert("text".into(), Value::String(lt.to_string()));
        }
    }
    out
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
