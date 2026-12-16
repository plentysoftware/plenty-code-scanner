//! Your data (handover §7.7 and §9 "Import and export"): the JSON export (`{"app": "codescanner", "format": 1,
//! "records": [...]}`), imports that check every record, add only what isn't there and keep unknown fields; History
//! as CSV with the formula guard; bringing in any CSV by picking the column with the codes.

use serde_json::{json, Map, Value};

use crate::model::{self, Code, KINDS};

/// The JSON export's format number.
pub const FORMAT: i64 = 1;

/// A cell that starts like a spreadsheet formula gets a `'` in front (Plenty Core's formula guard).
pub fn guard(cell: &str) -> String {
    if cell.starts_with(['=', '+', '-', '@', '\t', '\r']) {
        format!("'{cell}")
    } else {
        cell.to_string()
    }
}

/// The JSON export of records (id and fields), phone-only codes included (it's the person's own file).
pub fn to_json(records: &[(String, Map<String, Value>)]) -> String {
    let list: Vec<Value> = records
        .iter()
        .map(|(id, f)| {
            let mut m = f.clone();
            m.insert("id".into(), Value::String(id.clone()));
            Value::Object(m)
        })
        .collect();
    serde_json::to_string_pretty(&json!({"app": crate::APP, "format": FORMAT, "records": list}))
        .unwrap_or_default()
}

/// Why a file can't come in, in plain words.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Problem {
    /// "This isn't a Code Scanner export".
    NotOurs,
    /// "This export is from a newer Code Scanner. Update Code Scanner, then try again".
    Newer,
}

impl Problem {
    /// The words.
    pub fn words(self) -> &'static str {
        match self {
            Problem::NotOurs => "This isn't a Code Scanner export",
            Problem::Newer => {
                "This export is from a newer Code Scanner. Update Code Scanner, then try again"
            }
        }
    }
}

/// What an import brings in: the new records (id and fields) and the words to say.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Brought {
    /// The records to add.
    pub records: Vec<(String, Map<String, Value>)>,
    /// "Added 42 codes, 3 folders and 1 style" (or "Nothing new to add").
    pub words: String,
}

/// Reads a JSON export against what's here (`have`: ids, and every code's format and text).
pub fn from_json(text: &str, have: &[(String, Map<String, Value>)]) -> Result<Brought, Problem> {
    let v: Value = serde_json::from_str(text).map_err(|_| Problem::NotOurs)?;
    if v.get("app").and_then(Value::as_str) != Some(crate::APP) {
        return Err(Problem::NotOurs);
    }
    if v.get("format").and_then(Value::as_i64).unwrap_or(0) > FORMAT {
        return Err(Problem::Newer);
    }
    let list = v
        .get("records")
        .and_then(Value::as_array)
        .ok_or(Problem::NotOurs)?;
    let same_code = |f: &Map<String, Value>| {
        let key = (f.get("format"), f.get("text"));
        have.iter().any(|(_, h)| {
            h.get("kind") == Some(&json!("code")) && (h.get("format"), h.get("text")) == key
        })
    };
    let mut out = Brought::default();
    let mut counts = [0usize; 6];
    for r in list {
        let Some(m) = r.as_object() else { continue };
        let Some(id) = m
            .get("id")
            .and_then(Value::as_str)
            .filter(|i| !i.is_empty() && i.len() <= 200)
        else {
            continue;
        };
        let Some(kind) = m.get("kind").and_then(Value::as_str) else {
            continue;
        };
        let Some(ki) = KINDS.iter().position(|k| *k == kind) else {
            continue;
        };
        let mut f = m.clone();
        f.remove("id");
        let fits = match kind {
            "code" => {
                model::read::<Code>(&f).is_some_and(|c| !c.text.is_empty() && !c.format.is_empty())
            }
            "folder" => model::read::<model::Folder>(&f).is_some(),
            "style" => model::read::<model::Style>(&f).is_some(),
            "count" => model::read::<model::Count>(&f).is_some(),
            "mycard" => model::read::<model::MyCard>(&f).is_some(),
            _ => model::read::<model::SearchSite>(&f)
                .is_some_and(|s| crate::sites::check(&s.template).is_ok()),
        };
        let here = have.iter().any(|(h, _)| h == id) || out.records.iter().any(|(h, _)| h == id);
        if !fits || here || (kind == "code" && same_code(&f)) {
            continue;
        }
        if let Some(c) = counts.get_mut(ki) {
            *c += 1;
        }
        out.records.push((id.to_string(), f));
    }
    let names = [
        ("code", "codes"),
        ("folder", "folders"),
        ("style", "styles"),
        ("count list", "count lists"),
        ("card", "cards"),
        ("search site", "search sites"),
    ];
    let parts: Vec<String> = counts
        .iter()
        .zip(names)
        .filter(|(n, _)| **n > 0)
        .map(|(n, (one, many))| {
            format!(
                "{} {}",
                crate::words::thousands(*n as u64),
                if *n == 1 { one } else { many }
            )
        })
        .collect();
    out.words = match parts.as_slice() {
        [] => "Nothing new to add".into(),
        [a] => format!("Added {a}"),
        [rest @ .., last] => format!("Added {} and {last}", rest.join(", ")),
    };
    Ok(out)
}

/// History as CSV: `date, time, format, content, title, text, folder, tags, note, times` (`when` turns a time into
/// its date and time; `folder` a folder id into its name).
pub fn history_csv(
    codes: &[Code],
    when: impl Fn(i64) -> (String, String),
    folder: impl Fn(&str) -> String,
) -> String {
    let mut w = csv::Writer::from_writer(Vec::new());
    let _ = w.write_record([
        "date", "time", "format", "content", "title", "text", "folder", "tags", "note", "times",
    ]);
    for c in codes {
        let (d, t) = when(c.last_seen);
        let _ = w.write_record([
            d,
            t,
            c.format.clone(),
            c.content.clone(),
            guard(&c.title),
            guard(&c.text),
            guard(&folder(&c.folder)),
            guard(&c.tags.join("; ")),
            guard(&c.note),
            c.times.to_string(),
        ]);
    }
    String::from_utf8(w.into_inner().unwrap_or_default()).unwrap_or_default()
}

/// Bringing in a CSV: the codes in `column` (and titles from `title_column`), each one's format guessed.
pub fn from_csv(
    text: &str,
    heading: bool,
    column: usize,
    title_column: Option<usize>,
) -> Vec<(String, String, String)> {
    let mut r = csv::ReaderBuilder::new()
        .has_headers(heading)
        .flexible(true)
        .from_reader(text.as_bytes());
    let mut out = Vec::new();
    for rec in r.records().flatten() {
        let Some(code) = rec
            .get(column)
            .map(|c| c.trim().trim_start_matches('\''))
            .filter(|c| !c.is_empty())
        else {
            continue;
        };
        let title = title_column
            .and_then(|i| rec.get(i))
            .map(str::trim)
            .unwrap_or("")
            .to_string();
        out.push((guess_format(code).to_string(), code.to_string(), title));
    }
    out
}

/// The format a code most likely came from.
pub fn guess_format(code: &str) -> &'static str {
    let digits = code.bytes().all(|b| b.is_ascii_digit());
    match (digits, code.len()) {
        (true, 13) if plenty_codes::gs1::check_ok(code) => "EAN_13",
        (true, 8) if plenty_codes::gs1::check_ok(code) => "EAN_8",
        (true, 12) if plenty_codes::gs1::check_ok(code) => "UPC_A",
        (true, 14) if plenty_codes::gs1::check_ok(code) => "ITF",
        _ if code.is_ascii() && code.len() <= 30 && !code.contains("://") => "CODE_128",
        _ => "QR_CODE",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rec(kind: &str, extra: Value) -> Map<String, Value> {
        let mut m = extra.as_object().unwrap().clone();
        m.insert("kind".into(), json!(kind));
        m
    }

    #[test]
    fn json_both_ways_adding_only_whats_new() {
        let have = vec![(
            "p1.a".to_string(),
            rec(
                "code",
                json!({"format": "QR_CODE", "text": "x", "future": 1}),
            ),
        )];
        let file = to_json(&[
            have[0].clone(),
            (
                "p2.b".into(),
                rec("code", json!({"format": "QR_CODE", "text": "x"})),
            ),
            (
                "p2.c".into(),
                rec(
                    "code",
                    json!({"format": "EAN_13", "text": "9300633000004", "newField": true}),
                ),
            ),
            ("p2.d".into(), rec("folder", json!({"name": "Pantry"}))),
            (
                "p2.e".into(),
                rec("style", json!({"name": "Mine", "design": {}})),
            ),
            (
                "p2.f".into(),
                rec("searchsite", json!({"name": "Bad", "template": "http://x"})),
            ),
            ("p2.g".into(), rec("alien", json!({}))),
        ]);
        let b = from_json(&file, &have).unwrap();
        assert_eq!(b.records.len(), 3);
        assert_eq!(b.records[0].1["newField"], true);
        assert_eq!(b.words, "Added 1 code, 1 folder and 1 style");
        assert_eq!(
            from_json(
                &file,
                &[
                    have[0].clone(),
                    b.records[0].clone(),
                    b.records[1].clone(),
                    b.records[2].clone()
                ]
            )
            .unwrap()
            .words,
            "Nothing new to add"
        );
        assert_eq!(from_json("{}", &[]), Err(Problem::NotOurs));
        assert_eq!(
            from_json(r#"{"app":"codescanner","format":2,"records":[]}"#, &[]),
            Err(Problem::Newer)
        );
        assert_eq!(from_json("junk", &[]), Err(Problem::NotOurs));
    }

    #[test]
    fn csv_with_the_guard_and_csv_in() {
        let c = Code {
            format: "QR_CODE".into(),
            content: "text".into(),
            title: "=SUM(A1)".into(),
            text: "-x".into(),
            times: 2,
            ..Code::default()
        };
        let out = history_csv(
            &[c],
            |_| ("16 December 2026".into(), "9:00 am".into()),
            |_| String::new(),
        );
        assert!(out.lines().nth(1).unwrap().contains("'=SUM(A1),'-x"));
        let rows = from_csv(
            "name,code\nOats,9300633000004\nSign,https://x.au\n,\n",
            true,
            1,
            Some(0),
        );
        assert_eq!(
            rows[0],
            ("EAN_13".into(), "9300633000004".into(), "Oats".into())
        );
        assert_eq!(rows[1].0, "QR_CODE");
        assert_eq!(rows.len(), 2);
        assert_eq!(guess_format("TUB-0001"), "CODE_128");
    }
}
