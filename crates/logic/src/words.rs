//! Codes' words (`words/en.json`, plain Australian English). `%1$s`, `%2$s`… are filled in order.

use std::collections::HashMap;
use std::sync::OnceLock;

fn table() -> &'static HashMap<String, String> {
    static T: OnceLock<HashMap<String, String>> = OnceLock::new();
    T.get_or_init(|| {
        serde_json::from_str::<serde_json::Value>(include_str!("../words/en.json"))
            .ok()
            .and_then(|v| v.get("words").and_then(|w| w.as_object()).cloned())
            .map(|o| {
                o.into_iter()
                    .filter_map(|(k, v)| v.as_str().map(|s| (k, s.to_string())))
                    .collect()
            })
            .unwrap_or_default()
    })
}

/// Whether there's a word for `key`.
pub fn has(key: &str) -> bool {
    table().contains_key(key)
}

/// A word by its key. A missing key gives the key itself (a mistake a test catches, never a crash).
pub fn w(key: &str) -> String {
    table().get(key).cloned().unwrap_or_else(|| key.to_string())
}

/// Every key.
pub fn keys() -> Vec<String> {
    table().keys().cloned().collect()
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_words_load() {
        assert!(super::has("app_name"));
        assert_eq!(super::w("app_home_name"), "Codes");
        assert!(super::keys().len() > 100);
    }
}
