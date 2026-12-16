//! History (handover §5.6 and §8 "Duplicates"): the same format and text count as the same code (`times` goes up,
//! `lastSeen` changes, it moves to the top); Keep scanning's wait between the same code; day groups; the chips,
//! filter, sort and search.

use std::collections::HashMap;

use crate::model::Code;

/// What scanning a code does to History.
#[derive(Debug, Clone, PartialEq)]
pub enum Saved {
    /// A new record.
    New(Code),
    /// Scanned before: the record with this id, updated ("Scanned 3 times").
    Again(String, Code),
}

/// A code just read.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Scan {
    /// The format.
    pub format: String,
    /// The text.
    pub text: String,
    /// Where it came from (`camera`, `picture`…).
    pub source: String,
}

/// Records a scan against History (`records`: id and code).
pub fn record(records: &[(String, Code)], scan: &Scan, now: i64) -> Saved {
    if let Some((id, old)) = records
        .iter()
        .find(|(_, c)| c.format == scan.format && c.text == scan.text && c.origin == "scanned")
    {
        let mut c = old.clone();
        c.times = c.times.saturating_add(1).max(2);
        c.last_seen = now;
        return Saved::Again(id.clone(), c);
    }
    let (content, title) = crate::kinds::describe(&scan.format, &scan.text);
    Saved::New(Code {
        origin: "scanned".into(),
        source: scan.source.clone(),
        format: scan.format.clone(),
        text: scan.text.clone(),
        content: content.into(),
        title,
        first_seen: now,
        last_seen: now,
        times: 1,
        ..Code::default()
    })
}

/// Whether this code was scanned before (for "Warn when scanned before").
pub fn seen_before(records: &[(String, Code)], format: &str, text: &str) -> bool {
    records
        .iter()
        .any(|(_, c)| c.format == format && c.text == text)
}

/// Keep scanning: the same code isn't added twice within the wait.
#[derive(Debug, Clone, Default)]
pub struct Wait {
    last: HashMap<(String, String), i64>,
}

impl Wait {
    /// The wait in ms for the setting's value (`0.5`, `1`, `2`, `3` seconds).
    pub fn ms(setting: &str) -> i64 {
        match setting {
            "0.5" => 500,
            "2" => 2000,
            "3" => 3000,
            _ => 1000,
        }
    }

    /// True when the code should be added now (not the same code within `wait_ms`).
    pub fn fresh(&mut self, format: &str, text: &str, now: i64, wait_ms: i64) -> bool {
        let key = (format.to_string(), text.to_string());
        let ok = self.last.get(&key).is_none_or(|t| now - t >= wait_ms);
        self.last.insert(key, now);
        ok
    }
}

/// The chips under the search bar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Chip {
    /// All.
    #[default]
    All,
    /// Scanned.
    Scanned,
    /// Made.
    Made,
    /// Favourites.
    Favourites,
}

/// The sort.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Sort {
    /// Newest first.
    #[default]
    Newest,
    /// Oldest first.
    Oldest,
    /// By name.
    Name,
    /// Most scanned first.
    MostScanned,
}

/// What History shows.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Filter {
    /// The chip.
    pub chip: Chip,
    /// Search words.
    pub search: String,
    /// Only this kind of content.
    pub content: Option<String>,
    /// Only this format.
    pub format: Option<String>,
    /// Only this folder.
    pub folder: Option<String>,
    /// Only with a note.
    pub has_note: bool,
    /// Showing the private folder (opened with App lock); otherwise private codes never show.
    pub private_open: bool,
}

impl Filter {
    /// Whether a code shows.
    pub fn shows(&self, c: &Code) -> bool {
        if c.private != self.private_open {
            return false;
        }
        let chip = match self.chip {
            Chip::All => true,
            Chip::Scanned => c.origin != "made",
            Chip::Made => c.origin == "made",
            Chip::Favourites => c.favourite,
        };
        let words = self.search.trim().to_lowercase();
        let found = words.is_empty()
            || words.split_whitespace().all(|w| {
                c.title.to_lowercase().contains(w)
                    || c.text.to_lowercase().contains(w)
                    || c.note.to_lowercase().contains(w)
                    || c.tags.iter().any(|t| t.to_lowercase().contains(w))
            });
        chip && found
            && self.content.as_ref().is_none_or(|k| &c.content == k)
            && self.format.as_ref().is_none_or(|f| &c.format == f)
            && self.folder.as_ref().is_none_or(|f| &c.folder == f)
            && (!self.has_note || !c.note.trim().is_empty())
    }
}

/// The codes History shows, sorted.
pub fn view<'a>(records: &'a [(String, Code)], f: &Filter, sort: Sort) -> Vec<&'a (String, Code)> {
    let mut out: Vec<&(String, Code)> = records.iter().filter(|(_, c)| f.shows(c)).collect();
    match sort {
        Sort::Newest => out.sort_by_key(|x| std::cmp::Reverse(x.1.last_seen)),
        Sort::Oldest => out.sort_by_key(|x| x.1.last_seen),
        Sort::Name => out.sort_by_key(|x| x.1.title.to_lowercase()),
        Sort::MostScanned => out.sort_by(|a, b| {
            b.1.times
                .cmp(&a.1.times)
                .then(b.1.last_seen.cmp(&a.1.last_seen))
        }),
    }
    out
}

/// Codes in each folder (for the folder chips: "Pantry · 14"), private ones left out unless the folder is private.
pub fn folder_counts(records: &[(String, Code)]) -> HashMap<String, usize> {
    let mut m = HashMap::new();
    for (_, c) in records {
        if !c.folder.is_empty() {
            *m.entry(c.folder.clone()).or_insert(0) += 1;
        }
    }
    m
}

/// The most codes one shared text is read as.
pub const SHARED_MOST: usize = 50;

/// Text shared in from another app (Share), as the codes it holds. A text that is one code (a link, a contact or a
/// Wi-Fi code over several lines, or words) is one code, its lines kept as they are. A text with two or more lines
/// that are codes on their own (links, phone numbers, Home Assistant tags...) is those codes, as several codes in one
/// picture are, its other lines left out. Empty text is nothing.
pub fn shared_codes(text: &str) -> Vec<String> {
    let whole = text.trim();
    if whole.is_empty() {
        return Vec::new();
    }
    if crate::kinds::describe("QR_CODE", whole).0 == "text" {
        let codes: Vec<String> = whole
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty() && crate::kinds::describe("QR_CODE", l).0 != "text")
            .take(SHARED_MOST)
            .map(String::from)
            .collect();
        if codes.len() >= 2 {
            return codes;
        }
    }
    vec![whole.to_string()]
}

/// Codes in the private folder (the "Private" chip shows only when there's one).
pub fn private_count(records: &[(String, Code)]) -> usize {
    records.iter().filter(|(_, c)| c.private).count()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scan(t: &str) -> Scan {
        Scan {
            format: "QR_CODE".into(),
            text: t.into(),
            source: "camera".into(),
        }
    }

    #[test]
    fn shared_text_is_one_code_or_the_codes_on_its_lines() {
        assert!(shared_codes("  \n ").is_empty());
        assert_eq!(shared_codes(" hello "), vec!["hello"]);
        // words over several lines stay one text, lines and all
        assert_eq!(shared_codes("Milk\nBread\nEggs"), vec!["Milk\nBread\nEggs"]);
        // one code over several lines is one code
        let card = "BEGIN:VCARD\nVERSION:3.0\nFN:Sam Example\nTEL:0400000000\nEND:VCARD";
        assert_eq!(shared_codes(card), vec![card]);
        // one link among words stays the whole text
        let one = "Have a look\nhttps://example.com/a";
        assert_eq!(shared_codes(one), vec![one]);
        // two or more codes, one a line, are those codes
        assert_eq!(
            shared_codes("Links:\n https://example.com/a \n\nhttps://example.org/b\nthanks"),
            vec!["https://example.com/a", "https://example.org/b"]
        );
        let many = (0..80)
            .map(|i| format!("https://example.com/{i}"))
            .collect::<Vec<_>>()
            .join("\n");
        assert_eq!(shared_codes(&many).len(), SHARED_MOST);
    }

    #[test]
    fn the_same_code_twice_goes_up_and_to_the_top() {
        let Saved::New(c) = record(&[], &scan("hello"), 10) else {
            panic!()
        };
        assert_eq!(
            (c.times, c.content.as_str(), c.title.as_str()),
            (1, "text", "hello")
        );
        let list = vec![("a".to_string(), c)];
        let Saved::Again(id, c2) = record(&list, &scan("hello"), 20) else {
            panic!()
        };
        assert_eq!(
            (id.as_str(), c2.times, c2.last_seen, c2.first_seen),
            ("a", 2, 20, 10)
        );
        assert!(matches!(record(&list, &scan("other"), 30), Saved::New(_)));
        assert!(seen_before(&list, "QR_CODE", "hello"));
    }

    #[test]
    fn keep_scannings_wait() {
        let mut w = Wait::default();
        assert!(w.fresh("QR_CODE", "a", 0, 1000));
        assert!(!w.fresh("QR_CODE", "a", 500, 1000));
        assert!(w.fresh("QR_CODE", "b", 600, 1000));
        assert!(w.fresh("QR_CODE", "a", 1600, 1000));
        assert_eq!(Wait::ms("0.5"), 500);
    }

    #[test]
    fn chips_filters_sorts_and_search() {
        let mk = |t: &str, origin: &str, fav: bool, seen: i64, times: u32| {
            let mut c = match record(&[], &scan(t), seen) {
                Saved::New(c) => c,
                Saved::Again(_, c) => c,
            };
            c.origin = origin.into();
            c.favourite = fav;
            c.times = times;
            c
        };
        let mut secret = mk("secret", "scanned", false, 5, 1);
        secret.private = true;
        let list = vec![
            ("1".into(), mk("Rolled oats", "scanned", true, 1, 5)),
            ("2".into(), mk("Apples", "made", false, 3, 1)),
            ("3".into(), secret),
        ];
        let all = view(&list, &Filter::default(), Sort::Newest);
        assert_eq!(
            all.iter().map(|x| x.0.as_str()).collect::<Vec<_>>(),
            ["2", "1"]
        );
        let made = Filter {
            chip: Chip::Made,
            ..Filter::default()
        };
        assert_eq!(view(&list, &made, Sort::Newest).len(), 1);
        let fav = Filter {
            chip: Chip::Favourites,
            ..Filter::default()
        };
        assert_eq!(view(&list, &fav, Sort::Newest)[0].0, "1");
        let s = Filter {
            search: "OATS".into(),
            ..Filter::default()
        };
        assert_eq!(view(&list, &s, Sort::Newest).len(), 1);
        assert_eq!(view(&list, &Filter::default(), Sort::Name)[0].0, "2");
        assert_eq!(view(&list, &Filter::default(), Sort::MostScanned)[0].0, "1");
        let private = Filter {
            private_open: true,
            ..Filter::default()
        };
        assert_eq!(view(&list, &private, Sort::Newest)[0].0, "3");
        assert_eq!(private_count(&list), 1);
    }
}
