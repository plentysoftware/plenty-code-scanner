//! Batch make (handover §5.13 and §8 "Batch"): codes from a list, numbers or a CSV column; at most 5,000 a run;
//! numbers padded to the digits chosen; every code checked, and any that fail listed with the rule they broke.

use plenty_codes::make::{prepare, Format};

/// The most codes one run makes.
pub const LIMIT: usize = 5000;

/// Where the codes' text comes from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Source {
    /// One per line.
    List(String),
    /// Numbers: start, finish, text before and after each, and the digits to pad to.
    Numbers {
        /// The first number.
        start: u64,
        /// The last number.
        finish: u64,
        /// Before each ("TUB-").
        before: String,
        /// After each.
        after: String,
        /// Pad to this many digits (0 for none).
        digits: usize,
    },
    /// A CSV file's column (0 = the first); `heading`: the first row is a heading.
    Csv {
        /// The file's text.
        text: String,
        /// The column.
        column: usize,
        /// The first row's a heading.
        heading: bool,
    },
}

/// Why a batch can't start, in plain words.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Problem {
    /// "Nothing to make yet".
    Empty,
    /// "That's 6,200 codes: Codes makes up to 5,000 at a time".
    TooMany(usize),
    /// "Finish at comes before Start at".
    Backwards,
    /// "This file isn't a CSV file Codes can read".
    BadCsv,
}

impl Problem {
    /// The words.
    pub fn words(&self) -> String {
        match self {
            Problem::Empty => "Nothing to make yet".into(),
            Problem::TooMany(n) => format!(
                "That's {} codes: Codes makes up to {} at a time",
                crate::words::thousands(*n as u64),
                crate::words::thousands(LIMIT as u64)
            ),
            Problem::Backwards => "Finish at comes before Start at".into(),
            Problem::BadCsv => "This file isn't a CSV file Codes can read".into(),
        }
    }
}

/// The columns in a CSV file (the heading row's names, or "Column 1", "Column 2"…).
pub fn csv_columns(text: &str, heading: bool) -> Vec<String> {
    let mut r = csv::ReaderBuilder::new()
        .has_headers(false)
        .flexible(true)
        .from_reader(text.as_bytes());
    match r.records().next() {
        Some(Ok(first)) if heading => first.iter().map(|s| s.trim().to_string()).collect(),
        Some(Ok(first)) => (1..=first.len()).map(|i| format!("Column {i}")).collect(),
        _ => Vec::new(),
    }
}

/// The texts the codes will hold.
pub fn texts(src: &Source) -> Result<Vec<String>, Problem> {
    let out: Vec<String> = match src {
        Source::List(t) => t
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .map(String::from)
            .collect(),
        Source::Numbers {
            start,
            finish,
            before,
            after,
            digits,
        } => {
            if finish < start {
                return Err(Problem::Backwards);
            }
            let n = (finish - start).saturating_add(1);
            if n > LIMIT as u64 {
                return Err(Problem::TooMany(usize::try_from(n).unwrap_or(usize::MAX)));
            }
            (*start..=*finish)
                .map(|i| format!("{before}{i:0digits$}{after}", digits = (*digits).min(18)))
                .collect()
        }
        Source::Csv {
            text,
            column,
            heading,
        } => {
            let mut r = csv::ReaderBuilder::new()
                .has_headers(*heading)
                .flexible(true)
                .from_reader(text.as_bytes());
            let mut v = Vec::new();
            for rec in r.records() {
                let rec = rec.map_err(|_| Problem::BadCsv)?;
                if let Some(cell) = rec.get(*column).map(str::trim).filter(|c| !c.is_empty()) {
                    v.push(cell.to_string());
                }
            }
            v
        }
    };
    if out.is_empty() {
        return Err(Problem::Empty);
    }
    if out.len() > LIMIT {
        return Err(Problem::TooMany(out.len()));
    }
    Ok(out)
}

/// The card above Make: "Makes 500 codes" and "TUB-0001, TUB-0002 … TUB-0500".
pub fn preview(texts: &[String]) -> (String, String) {
    let n = texts.len();
    let count = format!(
        "Makes {} {}",
        crate::words::thousands(n as u64),
        if n == 1 { "code" } else { "codes" }
    );
    let sample = match texts {
        [] => String::new(),
        [a] => a.clone(),
        [a, b] => format!("{a}, {b}"),
        [a, b, .., z] => format!("{a}, {b} … {z}"),
    };
    (count, sample)
}

/// What a run made: the ready texts (check digits added), and the ones that failed with why.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Made {
    /// Each code's ready text, in order.
    pub ready: Vec<String>,
    /// Each failure: the text and the rule it broke.
    pub failed: Vec<(String, String)>,
}

impl Made {
    /// "3 couldn't be made: EAN-13 takes digits only" (the first rule; "" when all were made).
    pub fn summary(&self) -> String {
        match self.failed.first() {
            None => String::new(),
            Some((_, why)) => format!(
                "{} couldn't be made: {why}",
                crate::words::thousands(self.failed.len() as u64)
            ),
        }
    }
}

/// Checks every text for the format.
pub fn make(format: Format, texts: &[String]) -> Made {
    let mut m = Made::default();
    for t in texts.iter().take(LIMIT) {
        match prepare(format, t) {
            Ok(r) => m.ready.push(r),
            Err(e) => m.failed.push((t.clone(), e.words())),
        }
    }
    m
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_padded() {
        let t = texts(&Source::Numbers {
            start: 1,
            finish: 500,
            before: "TUB-".into(),
            after: String::new(),
            digits: 4,
        })
        .unwrap();
        assert_eq!(t.len(), 500);
        assert_eq!(
            preview(&t),
            (
                "Makes 500 codes".into(),
                "TUB-0001, TUB-0002 … TUB-0500".into()
            )
        );
        assert_eq!(
            texts(&Source::Numbers {
                start: 1,
                finish: 6000,
                before: String::new(),
                after: String::new(),
                digits: 0
            }),
            Err(Problem::TooMany(6000))
        );
        assert_eq!(
            Problem::TooMany(6200).words(),
            "That's 6,200 codes: Codes makes up to 5,000 at a time"
        );
        assert_eq!(
            texts(&Source::Numbers {
                start: 5,
                finish: 1,
                before: String::new(),
                after: String::new(),
                digits: 0
            }),
            Err(Problem::Backwards)
        );
    }

    #[test]
    fn lists_and_csv_columns() {
        assert_eq!(
            texts(&Source::List("a\n\n b \n".into())).unwrap(),
            vec!["a", "b"]
        );
        assert_eq!(texts(&Source::List("  ".into())), Err(Problem::Empty));
        let csv = "name,code\nOats,9300633000004\nTea,\nRice,1234\n";
        assert_eq!(csv_columns(csv, true), vec!["name", "code"]);
        assert_eq!(csv_columns(csv, false), vec!["Column 1", "Column 2"]);
        let t = texts(&Source::Csv {
            text: csv.into(),
            column: 1,
            heading: true,
        })
        .unwrap();
        assert_eq!(t, vec!["9300633000004", "1234"]);
        let m = make(Format::Ean13, &t);
        assert_eq!(m.ready, vec!["9300633000004"]);
        assert_eq!(
            m.summary(),
            "1 couldn't be made: EAN-13 takes 12 or 13 digits"
        );
    }
}
