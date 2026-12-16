//! The short names for each kind of content ("Product", "Link", "Wi-Fi"…), their icons, the title a code gets in
//! History, and the Make tab's tiles (handover §5.4, §5.7).

use plenty_codes::content::{self, Content};
use plenty_codes::make::Format;

/// The short name a result's top bar shows for a record's `content`.
pub fn short_name(content: &str) -> &'static str {
    match content {
        "product" => "Product",
        "book" => "Book",
        "music" => "Music",
        "link" => "Link",
        "wifi" => "Wi-Fi",
        "gs1" => "Medicine",
        "ha-tag" => "NFC tag",
        "contact" => "Contact",
        "event" => "Event",
        "email" => "Email",
        "sms" => "Text message",
        "phone" => "Phone",
        "place" => "Place",
        _ => "Text",
    }
}

/// The icon (Plenty Core's set) for a record's `content`.
pub fn icon(content: &str) -> &'static str {
    match content {
        "product" | "book" | "music" => "barcode",
        "link" => "link",
        "wifi" => "wifi",
        "gs1" => "medicine",
        "ha-tag" => "nfc",
        "contact" => "person",
        "event" => "calendar",
        "email" => "email",
        "sms" => "message",
        "phone" => "phone",
        "place" => "place",
        _ => "text",
    }
}

fn first_line(t: &str, max: usize) -> String {
    let line = t
        .lines()
        .find(|l| !l.trim().is_empty())
        .unwrap_or("")
        .trim();
    if line.chars().count() > max {
        format!("{}…", line.chars().take(max - 1).collect::<String>())
    } else {
        line.to_string()
    }
}

/// The title a new code gets in History (people can rename it).
pub fn title(c: &Content, text: &str) -> String {
    let t = match c {
        Content::HaTag(id) => format!("Home Assistant tag {}", first_line(id, 12)),
        Content::Wifi(w) => w.ssid.clone(),
        Content::Contact(p) => p.name.clone(),
        Content::Event(e) => e.title.clone(),
        Content::Email(e) => e.to.clone(),
        Content::Sms(s) => s.number.clone(),
        Content::Phone(n) => n.clone(),
        Content::Place(p) if !p.query.is_empty() => p.query.clone(),
        Content::Place(p) => format!("{:.4}, {:.4}", p.lat, p.lon),
        Content::DigitalLink(_, e) | Content::Gs1(e) => e
            .iter()
            .find(|x| x.ai == "01" || x.ai == "02")
            .map(|x| plenty_codes::gs1::short_gtin(&x.value))
            .unwrap_or_else(|| first_line(text, 40)),
        Content::Link(l) => {
            let c = plenty_codes::link::check(l);
            if c.site.is_empty() {
                first_line(l, 40)
            } else {
                c.site
            }
        }
        Content::Isbn(n) | Content::Product(n) => n.clone(),
        Content::Text(t) => first_line(t, 40),
    };
    if t.trim().is_empty() {
        first_line(text, 40)
    } else {
        t
    }
}

/// What a scanned code is: its `content` word and title.
pub fn describe(format: &str, text: &str) -> (&'static str, String) {
    let c = content::read(format, text);
    (c.key(), title(&c, text))
}

/// A tile on the Make tab.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tile {
    /// A QR code holding this content (`link`, `text`, `wifi`, `contact`, `event`, `email`, `sms`, `phone`, `place`).
    Qr(&'static str),
    /// A barcode or other 2D code of this format.
    Format(Format),
    /// A tool (`my-card`, `batch-make`, `label-sheet`, `check-barcode`, `write-nfc`, `scan-picture`).
    Tool(&'static str),
}

/// The Make tab, group by group: (heading, tiles).
pub fn make_tab() -> Vec<(&'static str, Vec<(Tile, &'static str)>)> {
    use Format::*;
    vec![
        (
            "QR codes",
            vec![
                (Tile::Qr("link"), "Link"),
                (Tile::Qr("text"), "Text"),
                (Tile::Qr("wifi"), "Wi-Fi"),
                (Tile::Qr("contact"), "Contact"),
                (Tile::Qr("event"), "Event"),
                (Tile::Qr("email"), "Email"),
                (Tile::Qr("sms"), "Text message"),
                (Tile::Qr("phone"), "Phone"),
                (Tile::Qr("place"), "Place"),
            ],
        ),
        (
            "Barcodes",
            [
                Ean13, Ean8, UpcA, UpcE, Code128, Code39, Code93, Codabar, Itf,
            ]
            .into_iter()
            .map(|f| (Tile::Format(f), f.name()))
            .collect(),
        ),
        (
            "Other 2D codes",
            [DataMatrix, Pdf417, Aztec]
                .into_iter()
                .map(|f| (Tile::Format(f), f.name()))
                .collect(),
        ),
        (
            "Tools",
            vec![
                (Tile::Tool("my-card"), "My card"),
                (Tile::Tool("batch-make"), "Batch make"),
                (Tile::Tool("label-sheet"), "Label sheet"),
                (Tile::Tool("check-barcode"), "Check a barcode"),
                (Tile::Tool("write-nfc"), "Write an NFC tag"),
                (Tile::Tool("scan-picture"), "Scan a picture"),
            ],
        ),
    ]
}

/// "QR code · Link" under a result's title.
pub fn format_and_kind(format: &str, content: &str) -> String {
    let f = Format::from_key(format).map(Format::name).unwrap_or("Code");
    format!("{f} · {}", short_name(content))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn titles_and_names() {
        assert_eq!(
            describe("QR_CODE", "WIFI:S:Home;T:WPA;P:x;;"),
            ("wifi", "Home".into())
        );
        assert_eq!(
            describe("QR_CODE", "https://shop.bunnings.com.au/x").1,
            "bunnings.com.au"
        );
        assert_eq!(
            describe("EAN_13", "9300633000004"),
            ("product", "9300633000004".into())
        );
        assert_eq!(describe("QR_CODE", "  \nhello\nthere").1, "hello");
        assert_eq!(format_and_kind("EAN_13", "product"), "EAN-13 · Product");
        assert_eq!(short_name("gs1"), "Medicine");
    }

    #[test]
    fn the_make_tab_has_every_tile() {
        let t = make_tab();
        let made: usize = t.iter().take(3).map(|(_, v)| v.len()).sum();
        assert_eq!(made, 21);
        assert_eq!(t[3].1.len(), 6);
    }
}
