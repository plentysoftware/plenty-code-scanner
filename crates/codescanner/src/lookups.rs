//! Product lookups (handover §7.10 and §8 "Lookups"): six services, every one **off until the person switches it
//! on**, each sending only the number, with the family's User-Agent. MusicBrainz at most once a second. Answers are
//! kept on this phone for 30 days (never synced). The app fetches through Plenty Core's network piece; what's here
//! says what to ask and reads the answers.

use serde_json::Value;

/// How long a saved answer is used before asking again: 30 days.
pub const KEEP_MS: i64 = 30 * 24 * 60 * 60 * 1000;
/// MusicBrainz: at least this long between requests.
pub const MUSICBRAINZ_GAP_MS: i64 = 1000;

/// A lookup service.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Service {
    /// Open Food Facts (food).
    Food,
    /// Open Beauty Facts (make-up and skin care).
    Beauty,
    /// Open Pet Food Facts.
    PetFood,
    /// Open Products Facts (everything else).
    Products,
    /// Open Library (books).
    Library,
    /// MusicBrainz (CDs and records).
    MusicBrainz,
}

/// All six, in Settings' order.
pub const ALL: [Service; 6] = [
    Service::Food,
    Service::Beauty,
    Service::PetFood,
    Service::Products,
    Service::Library,
    Service::MusicBrainz,
];

impl Service {
    /// Its switch (`codes.online.off` …), off to start with and protected.
    pub fn key(self) -> &'static str {
        match self {
            Service::Food => "codes.online.off",
            Service::Beauty => "codes.online.obf",
            Service::PetFood => "codes.online.opff",
            Service::Products => "codes.online.opf",
            Service::Library => "codes.online.openlibrary",
            Service::MusicBrainz => "codes.online.musicbrainz",
        }
    }

    /// Its name.
    pub fn name(self) -> &'static str {
        match self {
            Service::Food => "Open Food Facts",
            Service::Beauty => "Open Beauty Facts",
            Service::PetFood => "Open Pet Food Facts",
            Service::Products => "Open Products Facts",
            Service::Library => "Open Library",
            Service::MusicBrainz => "MusicBrainz",
        }
    }

    /// What it's for (the row's second line starts with this).
    pub fn what(self) -> &'static str {
        match self {
            Service::Food => "Food",
            Service::Beauty => "Make-up and skin care",
            Service::PetFood => "Pet food",
            Service::Products => "Everything else",
            Service::Library => "Books",
            Service::MusicBrainz => "CDs and records",
        }
    }

    fn host(self) -> &'static str {
        match self {
            Service::Food => "world.openfoodfacts.org",
            Service::Beauty => "world.openbeautyfacts.org",
            Service::PetFood => "world.openpetfoodfacts.org",
            Service::Products => "world.openproductsfacts.org",
            Service::Library => "openlibrary.org",
            Service::MusicBrainz => "musicbrainz.org",
        }
    }

    /// Whether it fits a code (`content` `product` or `book`; the number already checked).
    pub fn fits(self, content: &str) -> bool {
        match self {
            Service::Library => content == "book",
            Service::MusicBrainz
            | Service::Food
            | Service::Beauty
            | Service::PetFood
            | Service::Products => content == "product",
        }
    }

    /// The address to ask (only the number goes).
    pub fn address(self, number: &str) -> Option<String> {
        if number.is_empty() || !number.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        Some(match self {
            Service::Library => format!(
                "https://{}/api/books?bibkeys=ISBN:{number}&format=json&jscmd=data",
                self.host()
            ),
            Service::MusicBrainz => format!(
                "https://{}/ws/2/release/?query=barcode:{number}&fmt=json&limit=1",
                self.host()
            ),
            _ => format!(
                "https://{}/api/v2/product/{number}.json?fields=product_name,brands,quantity,image_front_url,nutriscore_grade,nova_group,nutriments,ingredients_text,allergens_tags",
                self.host()
            ),
        })
    }

    /// Where to fix or add it ("Fix it on Open Food Facts").
    pub fn page(self, number: &str) -> String {
        match self {
            Service::Library => format!("https://openlibrary.org/isbn/{number}"),
            Service::MusicBrainz => {
                format!("https://musicbrainz.org/search?query={number}&type=release")
            }
            _ => format!("https://{}/product/{number}", self.host()),
        }
    }
}

/// The family User-Agent for lookups.
pub fn user_agent(version: &str) -> String {
    format!("PlentyCodeScanner/{version} (https://plentysoftware.org; support@plentysoftware.org)")
}

/// The services switched on that fit a code, in order (`on` reads a switch).
pub fn to_ask(content: &str, on: impl Fn(&str) -> bool) -> Vec<Service> {
    ALL.iter()
        .copied()
        .filter(|s| s.fits(content) && on(s.key()))
        .collect()
}

/// What a lookup found, for the card.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Info {
    /// "From Open Food Facts".
    pub source: String,
    /// The name (product, book or album).
    pub name: String,
    /// Brand and size, author, or artist.
    pub by: String,
    /// The picture's address ("" for none; fetched only when Show product pictures is on).
    pub image: String,
    /// Labelled tags ("Nutri-Score B", "NOVA 3").
    pub tags: Vec<String>,
    /// Rows: "Per 100 g" for food; publisher, year and pages for books; year, tracks and label for music.
    pub rows: Vec<(String, String)>,
    /// Ingredients.
    pub ingredients: String,
    /// Allergens.
    pub allergens: String,
}

/// An answer read: found, or not there yet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Answer {
    /// Found.
    Found(Info),
    /// "Not on Open Food Facts yet".
    NotFound,
}

fn s(v: &Value, k: &str) -> String {
    match v.get(k) {
        Some(Value::String(x)) => x.trim().to_string(),
        Some(Value::Number(n)) => n.to_string(),
        _ => String::new(),
    }
}

fn num(v: &Value, k: &str) -> Option<f64> {
    match v.get(k)? {
        Value::Number(n) => n.as_f64(),
        Value::String(x) => x.parse().ok(),
        _ => None,
    }
}

fn round1(x: f64) -> String {
    let r = (x * 10.0).round() / 10.0;
    if r.fract() == 0.0 {
        format!("{r:.0}")
    } else {
        format!("{r:.1}")
    }
}

/// Reads a service's answer (the body's JSON). Junk reads as not found.
pub fn read(service: Service, number: &str, body: &str) -> Answer {
    let Ok(v) = serde_json::from_str::<Value>(body) else {
        return Answer::NotFound;
    };
    let source = format!("From {}", service.name());
    match service {
        Service::Library => {
            let Some(b) = v.get(format!("ISBN:{number}")) else {
                return Answer::NotFound;
            };
            let names = |k: &str| {
                b.get(k)
                    .and_then(Value::as_array)
                    .map(|a| {
                        a.iter()
                            .map(|x| s(x, "name"))
                            .filter(|n| !n.is_empty())
                            .collect::<Vec<_>>()
                            .join(", ")
                    })
                    .unwrap_or_default()
            };
            let mut rows = Vec::new();
            for (label, value) in [
                ("Publisher", names("publishers")),
                ("Published", s(b, "publish_date")),
                ("Pages", s(b, "number_of_pages")),
            ] {
                if !value.is_empty() {
                    rows.push((label.to_string(), value));
                }
            }
            Answer::Found(Info {
                source,
                name: s(b, "title"),
                by: names("authors"),
                image: b.get("cover").map(|c| s(c, "medium")).unwrap_or_default(),
                rows,
                ..Info::default()
            })
        }
        Service::MusicBrainz => {
            let Some(r) = v
                .get("releases")
                .and_then(Value::as_array)
                .and_then(|a| a.first())
            else {
                return Answer::NotFound;
            };
            let artist = r
                .get("artist-credit")
                .and_then(Value::as_array)
                .map(|a| {
                    a.iter()
                        .map(|x| s(x, "name"))
                        .collect::<Vec<_>>()
                        .join(", ")
                })
                .unwrap_or_default();
            let label = r
                .get("label-info")
                .and_then(Value::as_array)
                .and_then(|a| a.first())
                .and_then(|l| l.get("label"))
                .map(|l| s(l, "name"))
                .unwrap_or_default();
            let mut rows = Vec::new();
            for (k, val) in [
                ("Year", s(r, "date").chars().take(4).collect::<String>()),
                ("Tracks", s(r, "track-count")),
                ("Label", label),
            ] {
                if !val.is_empty() {
                    rows.push((k.to_string(), val));
                }
            }
            Answer::Found(Info {
                source,
                name: s(r, "title"),
                by: artist,
                rows,
                ..Info::default()
            })
        }
        _ => {
            if v.get("status").and_then(Value::as_i64) != Some(1) {
                return Answer::NotFound;
            }
            let Some(p) = v.get("product") else {
                return Answer::NotFound;
            };
            let by = [s(p, "brands"), s(p, "quantity")]
                .into_iter()
                .filter(|x| !x.is_empty())
                .collect::<Vec<_>>()
                .join(" · ");
            let mut tags = Vec::new();
            let grade = s(p, "nutriscore_grade");
            if grade.len() == 1 {
                tags.push(format!("Nutri-Score {}", grade.to_uppercase()));
            }
            let nova = s(p, "nova_group");
            if !nova.is_empty() {
                tags.push(format!("NOVA {nova}"));
            }
            let mut rows = Vec::new();
            if let Some(n) = p.get("nutriments") {
                for (label, key, unit) in [
                    ("Energy", "energy-kj_100g", "kJ"),
                    ("Protein", "proteins_100g", "g"),
                    ("Fat", "fat_100g", "g"),
                    ("Saturated fat", "saturated-fat_100g", "g"),
                    ("Carbohydrate", "carbohydrates_100g", "g"),
                    ("Sugars", "sugars_100g", "g"),
                    ("Fibre", "fiber_100g", "g"),
                    ("Salt", "salt_100g", "g"),
                ] {
                    if let Some(x) = num(n, key) {
                        rows.push((label.to_string(), format!("{} {unit}", round1(x))));
                    }
                }
            }
            let allergens = p
                .get("allergens_tags")
                .and_then(Value::as_array)
                .map(|a| {
                    a.iter()
                        .filter_map(Value::as_str)
                        .map(|t| t.split(':').next_back().unwrap_or(t).replace('-', " "))
                        .collect::<Vec<_>>()
                        .join(", ")
                })
                .unwrap_or_default();
            let name = s(p, "product_name");
            if name.is_empty() && by.is_empty() {
                return Answer::NotFound;
            }
            Answer::Found(Info {
                source,
                name,
                by,
                image: s(p, "image_front_url"),
                tags,
                rows,
                ingredients: s(p, "ingredients_text"),
                allergens,
            })
        }
    }
}

/// Whether a saved answer is still used (30 days).
pub fn fresh(fetched: i64, now: i64) -> bool {
    now - fetched < KEEP_MS
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_is_asked_until_switched_on() {
        assert!(to_ask("product", |_| false).is_empty());
        assert_eq!(
            to_ask("product", |k| k == "codes.online.off"),
            vec![Service::Food]
        );
        assert_eq!(to_ask("book", |_| true), vec![Service::Library]);
        assert!(to_ask("link", |_| true).is_empty());
        assert_eq!(Service::Food.address("x1"), None);
        assert!(Service::Food
            .address("9300633000004")
            .unwrap()
            .starts_with("https://world.openfoodfacts.org/api/v2/product/9300633000004.json"));
        assert_eq!(
            user_agent("0.1.0"),
            "PlentyCodeScanner/0.1.0 (https://plentysoftware.org; support@plentysoftware.org)"
        );
    }

    #[test]
    fn answers_read() {
        let off = r#"{"status":1,"product":{"product_name":"Rolled oats","brands":"Uncle Tobys","quantity":"750 g","nutriscore_grade":"a","nova_group":1,"nutriments":{"energy-kj_100g":1570,"proteins_100g":"12.24"},"allergens_tags":["en:gluten"]}}"#;
        let Answer::Found(i) = read(Service::Food, "1", off) else {
            panic!()
        };
        assert_eq!(
            (i.name.as_str(), i.by.as_str()),
            ("Rolled oats", "Uncle Tobys · 750 g")
        );
        assert_eq!(i.tags, vec!["Nutri-Score A", "NOVA 1"]);
        assert_eq!(i.rows[1], ("Protein".to_string(), "12.2 g".to_string()));
        assert_eq!(i.allergens, "gluten");
        assert_eq!(
            read(Service::Food, "1", r#"{"status":0}"#),
            Answer::NotFound
        );
        assert_eq!(read(Service::Food, "1", "junk"), Answer::NotFound);
        let ol = r#"{"ISBN:9780306406157":{"title":"Book","authors":[{"name":"A"}],"publishers":[{"name":"P"}],"publish_date":"1980","number_of_pages":200}}"#;
        let Answer::Found(b) = read(Service::Library, "9780306406157", ol) else {
            panic!()
        };
        assert_eq!((b.by.as_str(), b.rows.len()), ("A", 3));
        let mb = r#"{"releases":[{"title":"Album","artist-credit":[{"name":"Band"}],"date":"1999-05-01","track-count":12,"label-info":[{"label":{"name":"L"}}]}]}"#;
        let Answer::Found(m) = read(Service::MusicBrainz, "1", mb) else {
            panic!()
        };
        assert_eq!(m.rows[0], ("Year".to_string(), "1999".to_string()));
        assert!(fresh(0, KEEP_MS - 1) && !fresh(0, KEEP_MS));
    }
}
