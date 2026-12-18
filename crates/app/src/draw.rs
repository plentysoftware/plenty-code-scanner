//! A code's picture: made again from its text (never a photo), in its design or the starting look from Settings ›
//! Making codes, drawn as Plenty Core's SVG (`plenty_codes::draw`); and the files Save and Share make.

use codescanner_logic::keep::Kept;
use plenty_codes::draw::{self, Design};
use plenty_codes::make::{self, Ecc, Format};
use serde_json::Value;

/// The starting design for new codes (Settings › Making codes).
pub fn starting(k: &Kept) -> Design {
    Design {
        fg: k.text("codes.make.fg"),
        bg: k.text("codes.make.bg"),
        dots: k.text("codes.make.dots"),
        corners: k.text("codes.make.corners"),
        ecc: k.text("codes.make.ecc"),
        margin: k.setting("codes.make.margin").as_u64().unwrap_or(4).min(10) as u8,
        ..Design::default()
    }
}

/// A record's design, else the starting one.
pub fn design_of(k: &Kept, v: Option<&Value>) -> Design {
    v.and_then(|d| serde_json::from_value::<Design>(d.clone()).ok())
        .unwrap_or_else(|| starting(k))
}

/// The code as SVG at `px`, and whether it reads back on this phone; None when it can't be made (a format Codes only
/// reads, or text the format can't hold).
pub fn svg(format: &str, text: &str, d: &Design, px: u32) -> Option<(String, bool)> {
    let f = Format::from_key(format).filter(|f| f.makeable())?;
    let ready = make::prepare(f, text).ok()?;
    let mut ecc = Ecc::from_key(&d.ecc);
    if d.centre.kind != "none" && !d.centre.kind.is_empty() {
        ecc = Ecc::from_key("high");
    }
    let sq = make::squares(f, &ready, ecc).ok()?;
    // an icon in the middle (Design's In the middle): Plenty Core's icon drawn there
    let icon = if d.centre.kind == "icon" {
        plenty_ui::icons::svg(&d.centre.icon)
    } else {
        None
    };
    let art = icon.map(|b| draw::Art::Icon(String::from_utf8_lossy(b).into_owned()));
    let s = draw::svg(&sq, f.two_d(), d, art.as_ref(), px);
    let ok = draw::scans_back(&sq, f.two_d(), d, art.as_ref(), &ready);
    Some((s, ok))
}

/// The code's picture for a screen.
pub fn image(format: &str, text: &str, d: &Design, px: u32) -> Option<(slint::Image, bool)> {
    let (s, ok) = svg(format, text, d, px)?;
    let img = slint::Image::load_from_svg_data(s.as_bytes()).ok()?;
    Some((img, ok))
}

/// A file of the code: (name ending, type, bytes) for `kind` png, jpeg, svg or pdf.
pub fn file(
    format: &str,
    text: &str,
    d: &Design,
    kind: &str,
    px: u32,
    name: &str,
) -> Option<(String, String, Vec<u8>)> {
    let (s, _) = svg(format, text, d, px)?;
    let safe: String = name
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { '-' })
        .take(40)
        .collect();
    let safe = if safe.is_empty() {
        "code".to_string()
    } else {
        safe
    };
    match kind {
        "svg" => Some((
            format!("{safe}.svg"),
            "image/svg+xml".into(),
            s.into_bytes(),
        )),
        "pdf" => {
            let f = Format::from_key(format)?;
            let paper = plenty_codes::labels::Paper::A4;
            let pdf = codescanner_logic::sheet::page(paper, f, text, name).ok()?;
            Some((format!("{safe}.pdf"), "application/pdf".into(), pdf))
        }
        _ => {
            let (rgba, w, h) = draw::pixels(&s)?;
            let (px, _) = rgba.as_chunks::<4>();
            let argb: Vec<u32> = px
                .iter()
                .map(|[r, g, b, a]| {
                    (u32::from(*a) << 24)
                        | (u32::from(*r) << 16)
                        | (u32::from(*g) << 8)
                        | u32::from(*b)
                })
                .collect();
            let pic = plenty_ui::picture::Picture::from_argb(w, h, argb)?;
            if kind == "jpeg" {
                Some((
                    format!("{safe}.jpg"),
                    "image/jpeg".into(),
                    pic.to_jpeg(90).ok()?,
                ))
            } else {
                Some((
                    format!("{safe}.png"),
                    "image/png".into(),
                    pic.to_png().ok()?,
                ))
            }
        }
    }
}
