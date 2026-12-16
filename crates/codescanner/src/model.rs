//! The records (handover §9): collection `codes`, a `kind` in each. Every record keeps fields it doesn't understand;
//! in a change, `null` clears a field and a missing field is left alone.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// The record kinds.
pub const KINDS: [&str; 6] = ["code", "folder", "style", "count", "mycard", "searchsite"];

/// A scanned or made code.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default, rename_all = "camelCase")]
pub struct Code {
    /// `scanned` or `made`.
    pub origin: String,
    /// `camera`, `picture`, `clipboard`, `pdf`, `share`, `nfc`, `typed`, `batch`.
    pub source: String,
    /// ZXing's format name (`QR_CODE`, `EAN_13`).
    pub format: String,
    /// The text.
    pub text: String,
    /// Base64, only for binary content.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub bytes: String,
    /// `link`, `wifi`, `contact`, `event`, `email`, `sms`, `phone`, `place`, `text`, `product`, `book`, `music`,
    /// `gs1`, `ha-tag`.
    pub content: String,
    /// The title shown.
    pub title: String,
    /// A note.
    pub note: String,
    /// Tags.
    pub tags: Vec<String>,
    /// The folder's id ("" for none).
    pub folder: String,
    /// A favourite.
    pub favourite: bool,
    /// In the private folder.
    pub private: bool,
    /// Keep on this phone only (never synced).
    pub phone_only: bool,
    /// First seen, ms.
    pub first_seen: i64,
    /// Last seen, ms.
    pub last_seen: i64,
    /// Times scanned.
    pub times: u32,
    /// Made codes: the design.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub design: Option<Value>,
    /// Tags read by NFC: `{"type", "size", "used", "writable"}`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nfc: Option<Value>,
    /// Fields from newer versions, kept.
    #[serde(flatten)]
    pub other: Map<String, Value>,
}

/// A folder.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Folder {
    /// Its name.
    pub name: String,
    /// Its colour (`#RRGGBB`, from the family's chart palette).
    pub colour: String,
    /// Private (behind App lock).
    pub private: bool,
    /// Its place in the list.
    pub order: i64,
    /// Fields from newer versions, kept.
    #[serde(flatten)]
    pub other: Map<String, Value>,
}

/// A saved style.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Style {
    /// Its name.
    pub name: String,
    /// The design.
    pub design: Value,
    /// Fields from newer versions, kept.
    #[serde(flatten)]
    pub other: Map<String, Value>,
}

/// One line of a count list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Line {
    /// The format.
    pub format: String,
    /// The code's text.
    pub text: String,
    /// Its title.
    pub title: String,
    /// How many.
    pub qty: u32,
}

/// A count list.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Count {
    /// Its name ("Pantry stocktake").
    pub name: String,
    /// Started, ms.
    pub started: i64,
    /// Finished, ms (0 while it's going).
    pub finished: i64,
    /// The lines.
    pub lines: Vec<Line>,
    /// Fields from newer versions, kept.
    #[serde(flatten)]
    pub other: Map<String, Value>,
}

/// My card.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct MyCard {
    /// Name.
    pub name: String,
    /// Mobile.
    pub mobile: String,
    /// Email.
    pub email: String,
    /// Work.
    pub work: String,
    /// Address.
    pub address: String,
    /// Which fields go in the code (`{"mobile": true, …}`; missing means in).
    pub include: Map<String, Value>,
    /// The design.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub design: Option<Value>,
    /// Fields from newer versions, kept.
    #[serde(flatten)]
    pub other: Map<String, Value>,
}

/// A search site.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct SearchSite {
    /// Its name.
    pub name: String,
    /// The address with `{code}` where the code goes.
    pub template: String,
    /// Its place in the list.
    pub order: i64,
    /// Fields from newer versions, kept.
    #[serde(flatten)]
    pub other: Map<String, Value>,
}

/// Applies a change to a record: `null` clears a field, a missing field is left alone, objects replace whole.
pub fn merge(base: &mut Map<String, Value>, change: &Map<String, Value>) {
    for (k, v) in change {
        if v.is_null() {
            base.remove(k);
        } else {
            base.insert(k.clone(), v.clone());
        }
    }
}

/// Reads a record's fields as one kind (missing fields take their defaults; junk gives None).
pub fn read<T: serde::de::DeserializeOwned>(fields: &Map<String, Value>) -> Option<T> {
    serde_json::from_value(Value::Object(fields.clone())).ok()
}

/// A record kind's fields, ready to store (with its `kind`).
pub fn fields<T: Serialize>(kind: &str, rec: &T) -> Map<String, Value> {
    let mut m = match serde_json::to_value(rec) {
        Ok(Value::Object(m)) => m,
        _ => Map::new(),
    };
    m.insert("kind".into(), Value::String(kind.into()));
    m
}

/// My card's id for a person.
pub fn mycard_id(person: &str) -> String {
    format!("{person}.mycard")
}

impl MyCard {
    /// Whether a field (`mobile`, `email`, `work`, `address`) goes in the code.
    pub fn includes(&self, field: &str) -> bool {
        self.include
            .get(field)
            .and_then(Value::as_bool)
            .unwrap_or(true)
    }

    /// The contact the code holds (switched-off fields left out).
    pub fn contact(&self) -> plenty_codes::content::Contact {
        let pick = |f: &str, v: &str| {
            (self.includes(f) && !v.trim().is_empty()).then(|| v.trim().to_string())
        };
        plenty_codes::content::Contact {
            name: self.name.trim().to_string(),
            phones: pick("mobile", &self.mobile).into_iter().collect(),
            emails: pick("email", &self.email).into_iter().collect(),
            work: pick("work", &self.work).unwrap_or_default(),
            address: pick("address", &self.address).unwrap_or_default(),
            ..Default::default()
        }
    }

    /// The vCard 3.0 the code holds.
    pub fn vcard(&self) -> String {
        plenty_codes::content::make_vcard(&self.contact())
    }

    /// Nothing filled in yet ("Make my card").
    pub fn is_empty(&self) -> bool {
        [
            &self.name,
            &self.mobile,
            &self.email,
            &self.work,
            &self.address,
        ]
        .iter()
        .all(|s| s.trim().is_empty())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn unknown_fields_survive_and_null_clears() {
        let raw = json!({"kind": "code", "format": "QR_CODE", "text": "x", "phoneOnly": true, "future": {"a": 1}});
        let c: Code = read(raw.as_object().unwrap()).unwrap();
        assert!(c.phone_only);
        let back = fields("code", &c);
        assert_eq!(back["future"], json!({"a": 1}));
        assert_eq!(back["phoneOnly"], true);
        let mut base = back.clone();
        merge(
            &mut base,
            json!({"note": "hi", "future": null}).as_object().unwrap(),
        );
        assert_eq!(base["note"], "hi");
        assert!(!base.contains_key("future"));
        assert_eq!(base["text"], "x");
        assert!(read::<Code>(json!({"times": "lots"}).as_object().unwrap()).is_none());
    }

    #[test]
    fn my_card_leaves_out_switched_off_fields() {
        let mut card = MyCard {
            name: "Declan Example".into(),
            mobile: "0400 000 000".into(),
            email: "d@example.com".into(),
            ..MyCard::default()
        };
        card.include.insert("email".into(), json!(false));
        let v = card.vcard();
        assert!(v.contains("TEL;TYPE=CELL:0400 000 000"));
        assert!(!v.contains("EMAIL"));
        assert!(!card.is_empty());
        assert!(MyCard::default().is_empty());
        assert_eq!(mycard_id("p1"), "p1.mycard");
    }
}
