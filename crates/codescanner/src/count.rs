//! Count lists (handover §5.3 and §8 "Count"): each scan adds one; + and − never go below 0; rows at 0 stay until
//! Finish, which drops them; "23 items · 5 kinds"; the CSV `title, format, text, qty`.

use crate::model::{Count, Line};

impl Count {
    /// A scan: one more of that code (a new row at the top when it's new).
    pub fn scanned(&mut self, format: &str, text: &str, title: &str) {
        if let Some(l) = self
            .lines
            .iter_mut()
            .find(|l| l.format == format && l.text == text)
        {
            l.qty = l.qty.saturating_add(1);
        } else {
            self.lines.insert(
                0,
                Line {
                    format: format.into(),
                    text: text.into(),
                    title: title.into(),
                    qty: 1,
                },
            );
        }
    }

    /// + (true) or − (false) on a row; never below 0.
    pub fn step(&mut self, row: usize, more: bool) {
        if let Some(l) = self.lines.get_mut(row) {
            l.qty = if more {
                l.qty.saturating_add(1)
            } else {
                l.qty.saturating_sub(1)
            };
        }
    }

    /// Finish and save: rows at 0 dropped, the time kept.
    pub fn finish(&mut self, now: i64) {
        self.lines.retain(|l| l.qty > 0);
        self.finished = now;
    }

    /// Items and kinds ("23 items · 5 kinds").
    pub fn totals(&self) -> String {
        let items: u64 = self.lines.iter().map(|l| u64::from(l.qty)).sum();
        let kinds = self.lines.iter().filter(|l| l.qty > 0).count();
        format!(
            "{} {} · {} {}",
            crate::words::thousands(items),
            if items == 1 { "item" } else { "items" },
            kinds,
            if kinds == 1 { "kind" } else { "kinds" }
        )
    }

    /// The count list as CSV (`title, format, text, qty`), with the formula guard.
    pub fn csv(&self) -> String {
        let mut w = csv::Writer::from_writer(Vec::new());
        let _ = w.write_record(["title", "format", "text", "qty"]);
        for l in &self.lines {
            let qty = l.qty.to_string();
            let _ = w.write_record([
                crate::export::guard(&l.title).as_str(),
                l.format.as_str(),
                crate::export::guard(&l.text).as_str(),
                qty.as_str(),
            ]);
        }
        String::from_utf8(w.into_inner().unwrap_or_default()).unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counting() {
        let mut c = Count {
            name: "Pantry stocktake".into(),
            ..Count::default()
        };
        c.scanned("EAN_13", "1", "Oats");
        c.scanned("EAN_13", "1", "Oats");
        c.scanned("EAN_13", "2", "=Tea");
        assert_eq!(c.lines[0].title, "=Tea");
        assert_eq!(c.totals(), "3 items · 2 kinds");
        c.step(0, false);
        c.step(0, false);
        assert_eq!(c.lines[0].qty, 0);
        assert_eq!(c.lines.len(), 2);
        assert_eq!(c.totals(), "2 items · 1 kind");
        c.finish(9);
        assert_eq!((c.lines.len(), c.finished), (1, 9));
        c.scanned("EAN_13", "2", "=Tea");
        assert!(c
            .csv()
            .starts_with("title,format,text,qty\n'=Tea,EAN_13,2,1\nOats"));
    }
}
