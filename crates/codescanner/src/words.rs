//! Words: dates ("14 December 2026", "Monday 14 December" for History's groups), how long ago, "Scanned 3 times",
//! use-by lines, what a prefix is for, and each link warning in plain Australian English (handover §5.4).

use jiff::{civil::Date, tz::TimeZone, Timestamp};
use plenty_codes::gs1::Use;
use plenty_codes::link::Warning;

const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];
const DAYS: [&str; 7] = [
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
    "Sunday",
];

/// 6200 as "6,200".
pub fn thousands(n: u64) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

fn date_of(ms: i64, tz: &TimeZone) -> Option<Date> {
    Some(
        Timestamp::from_millisecond(ms)
            .ok()?
            .to_zoned(tz.clone())
            .date(),
    )
}

fn month(d: Date) -> &'static str {
    MONTHS
        .get((d.month() as usize).saturating_sub(1))
        .copied()
        .unwrap_or("")
}

/// "14 December 2026".
pub fn date(d: Date) -> String {
    format!("{} {} {}", d.day(), month(d), d.year())
}

/// History's day group: "Today", "Yesterday", "Monday 14 December" (with the year when it isn't this year).
pub fn day_group(ms: i64, now_ms: i64, tz: &TimeZone) -> String {
    let (Some(d), Some(today)) = (date_of(ms, tz), date_of(now_ms, tz)) else {
        return String::new();
    };
    if d == today {
        return "Today".into();
    }
    if today.yesterday().ok() == Some(d) {
        return "Yesterday".into();
    }
    let wd = DAYS
        .get(d.weekday().to_monday_zero_offset() as usize)
        .copied()
        .unwrap_or("");
    if d.year() == today.year() {
        format!("{wd} {} {}", d.day(), month(d))
    } else {
        format!("{wd} {} {} {}", d.day(), month(d), d.year())
    }
}

/// "just now", "8 s ago", "3 min ago" (Keep scanning's last three).
pub fn ago(ms: i64, now_ms: i64) -> String {
    let s = (now_ms - ms).max(0) / 1000;
    match s {
        0..=2 => "just now".into(),
        3..=59 => format!("{s} s ago"),
        60..=3599 => format!("{} min ago", s / 60),
        _ => format!("{} h ago", s / 3600),
    }
}

/// "Scanned 3 times" ("" for once).
pub fn times(n: u32) -> String {
    if n > 1 {
        format!("Scanned {n} times")
    } else {
        String::new()
    }
}

/// A use-by line and whether it's passed: "In 3 years", "In 5 days", "Today", "Passed 4 days ago".
pub fn use_by(d: Date, today: Date) -> (String, bool) {
    let days = i64::from(today.until(d).map(|s| s.get_days()).unwrap_or(0));
    let plural = |n: i64, w: &str| format!("{n} {w}{}", if n == 1 { "" } else { "s" });
    let span = |n: i64| {
        if n >= 730 {
            plural(n / 365, "year")
        } else if n >= 60 {
            plural(n / 30, "month")
        } else {
            plural(n, "day")
        }
    };
    match days {
        0 => ("Today".into(), false),
        n if n > 0 => (format!("In {}", span(n)), false),
        n => (format!("Passed {} ago", span(-n)), true),
    }
}

/// What a prefix is used for.
pub fn prefix_use(u: Use) -> &'static str {
    match u {
        Use::Product => "A product sold in shops",
        Use::Book => "A book (ISBN)",
        Use::Serial => "A magazine or newspaper (ISSN)",
        Use::Coupon => "A coupon",
        Use::InShop => "For use inside a shop only",
        Use::Restricted => "For use inside a company only",
        Use::Refund => "A refund receipt",
    }
}

/// A link warning's title and words.
pub fn warning(w: &Warning, site: &str) -> (String, String) {
    match w {
        Warning::LookAlike { real } => (
            "Look-alike name".into(),
            format!("This name looks like another website's. It could be pretending to be {real}."),
        ),
        Warning::MixedAlphabets => (
            "Letters from more than one alphabet".into(),
            "Some letters in this name come from another alphabet, so it can look like a name you know.".into(),
        ),
        Warning::Punycode => (
            "Unusual letters".into(),
            format!("This name is written with letters from another alphabet: {site}."),
        ),
        Warning::NameInFront { shown } => (
            "Another website's name in front".into(),
            format!("This link shows {shown} at the start, but it really goes to {site}."),
        ),
        Warning::SignIn => (
            "A sign-in before the name".into(),
            format!("Part of this link is made to look like a website, but it goes to {site}."),
        ),
        Warning::NumberAddress => (
            "A number, not a name".into(),
            "This link goes to an address with no website name.".into(),
        ),
        Warning::OpensApp => (
            "Opens an app".into(),
            "This link opens another app on your phone, not a website.".into(),
        ),
        Warning::ShortLink => (
            "Short link".into(),
            "Codes can't see where it goes until it opens.".into(),
        ),
        Warning::NotSecure => (
            "Not a secure link".into(),
            "Anyone on the same network could see or change this page.".into(),
        ),
        Warning::LongChain => (
            "A long chain of names".into(),
            format!("This link has many names in front of {site}, which can hide where it really goes."),
        ),
    }
}

/// The look-alike card's words with the letters named: "The “rn” in this name looks like “m”."
pub fn look_alike_letters(site: &str, start: usize, len: usize) -> Option<String> {
    let part: String = site.chars().skip(start).take(len).collect();
    let real = match part.as_str() {
        "rn" => "m",
        "vv" => "w",
        "cl" => "d",
        "0" => "o",
        "1" => "l",
        "3" => "e",
        "5" => "s",
        _ => {
            return Some(format!(
                "The “{part}” in this name is from another alphabet."
            ))
        }
    };
    Some(format!("The “{part}” in this name looks like “{real}”."))
}

#[cfg(test)]
mod tests {
    use super::*;
    use jiff::civil::date;

    #[test]
    fn dates_and_groups() {
        let tz = TimeZone::get("Australia/Hobart").unwrap();
        let now = date(2026, 12, 16)
            .at(12, 0, 0, 0)
            .to_zoned(tz.clone())
            .unwrap()
            .timestamp()
            .as_millisecond();
        let day = 86_400_000;
        assert_eq!(day_group(now, now, &tz), "Today");
        assert_eq!(day_group(now - day, now, &tz), "Yesterday");
        assert_eq!(day_group(now - 2 * day, now, &tz), "Monday 14 December");
        assert_eq!(
            day_group(now - 400 * day, now, &tz),
            "Tuesday 11 November 2025"
        );
        assert_eq!(super::date(date(2026, 12, 14)), "14 December 2026");
        assert_eq!(thousands(6200), "6,200");
        assert_eq!(thousands(999), "999");
        assert_eq!(ago(0, 8000), "8 s ago");
        assert_eq!(ago(0, 1000), "just now");
        assert_eq!(times(3), "Scanned 3 times");
    }

    #[test]
    fn use_by_lines() {
        let today = date(2026, 12, 16);
        assert_eq!(
            use_by(date(2029, 12, 31), today),
            ("In 3 years".into(), false)
        );
        assert_eq!(
            use_by(date(2026, 12, 12), today),
            ("Passed 4 days ago".into(), true)
        );
        assert_eq!(use_by(today, today).0, "Today");
    }

    #[test]
    fn link_words() {
        let (t, w) = warning(
            &Warning::LookAlike {
                real: "commbank.com.au".into(),
            },
            "cornmbank.com.au",
        );
        assert_eq!(t, "Look-alike name");
        assert!(w.ends_with("commbank.com.au."));
        assert_eq!(
            look_alike_letters("cornmbank.com.au", 2, 2).unwrap(),
            "The “rn” in this name looks like “m”."
        );
    }
}
