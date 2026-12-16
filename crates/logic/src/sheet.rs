//! Label sheets and a code's PDF page (handover §5.11, §5.14): each code's squares or bars drawn as vector boxes
//! (`plenty_pdf::sheet`), placed in mm by `plenty_codes::labels`, with the text under each when asked, and cutting
//! lines when asked.

use plenty_codes::labels::{to_points, Layout, Paper};
use plenty_codes::make::{self, Ecc, Format, Squares};
use plenty_pdf::sheet::{write, Mark, Sheet};

/// The marks for one code fitted in a box (points), the text under it when `caption` isn't empty.
pub fn code_marks(
    sq: &Squares,
    two_d: bool,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    caption: &str,
) -> Vec<Mark> {
    let mut out = Vec::new();
    let text_h = if caption.is_empty() {
        0.0
    } else {
        (h * 0.14).clamp(6.0, 14.0)
    };
    let room_h = (h - text_h * 1.4).max(1.0);
    if sq.width == 0 || sq.height == 0 {
        return out;
    }
    if two_d {
        let cell = (w / sq.width as f32).min(room_h / sq.height as f32);
        let ox = x + (w - cell * sq.width as f32) / 2.0;
        let oy = y + (room_h - cell * sq.height as f32) / 2.0;
        for r in 0..sq.height {
            let mut c = 0;
            while c < sq.width {
                if sq.get(c, r) {
                    let start = c;
                    while c < sq.width && sq.get(c, r) {
                        c += 1;
                    }
                    out.push(Mark::Fill {
                        x: ox + start as f32 * cell,
                        y: oy + r as f32 * cell,
                        w: (c - start) as f32 * cell,
                        h: cell,
                        grey: 0.0,
                    });
                } else {
                    c += 1;
                }
            }
        }
    } else {
        let bar = w / sq.width as f32;
        let mut c = 0;
        while c < sq.width {
            if sq.get(c, 0) {
                let start = c;
                while c < sq.width && sq.get(c, 0) {
                    c += 1;
                }
                out.push(Mark::Fill {
                    x: x + start as f32 * bar,
                    y,
                    w: (c - start) as f32 * bar,
                    h: room_h,
                    grey: 0.0,
                });
            } else {
                c += 1;
            }
        }
    }
    if !caption.is_empty() {
        let size = text_h;
        let guess = caption.chars().count() as f32 * size * 0.5;
        out.push(Mark::Text {
            x: x + ((w - guess) / 2.0).max(0.0),
            y: y + h - size * 0.3,
            size,
            bold: false,
            grey: 0.0,
            text: caption.to_string(),
        });
    }
    out
}

/// The squares or bars for a code's text, checked as made.
pub fn squares(format: Format, text: &str) -> Result<Squares, String> {
    let ready = make::prepare(format, text).map_err(|e| e.words())?;
    make::squares(format, &ready, Ecc::Medium).map_err(|e| e.words())
}

/// A label sheet: every code on its label from `start` (1 = the first label), with its text under it when
/// `captions`, and cutting lines when `lines`.
pub fn labels(
    layout: &Layout,
    format: Format,
    texts: &[String],
    start: usize,
    captions: bool,
    lines: bool,
) -> Result<Vec<u8>, String> {
    layout.check().map_err(|p| p.words().to_string())?;
    let size = layout.paper.size();
    let page_size = (to_points(size.0), to_points(size.1));
    let places = layout.places();
    let mut pages: Vec<Sheet> = Vec::new();
    for ((page, slot), text) in layout.assign(texts.len(), start).into_iter().zip(texts) {
        while pages.len() <= page {
            let mut marks = Vec::new();
            if lines {
                for (a, b) in layout.cutting_lines() {
                    marks.push(Mark::Line {
                        points: vec![
                            (to_points(a.0), to_points(a.1)),
                            (to_points(b.0), to_points(b.1)),
                        ],
                        width: 0.3,
                        grey: 0.7,
                    });
                }
            }
            pages.push(Sheet {
                size: page_size,
                marks,
            });
        }
        let (Some(p), Some(sheet)) = (places.get(slot), pages.get_mut(page)) else {
            continue;
        };
        let sq = squares(format, text)?;
        let pad = to_points(2.0);
        sheet.marks.extend(code_marks(
            &sq,
            format.two_d(),
            to_points(p.x) + pad,
            to_points(p.y) + pad,
            (to_points(p.w) - 2.0 * pad).max(1.0),
            (to_points(p.h) - 2.0 * pad).max(1.0),
            if captions { text } else { "" },
        ));
    }
    write(&pages).map_err(|e| format!("{e:?}"))
}

/// One code on a page, ready to print (A4 or Letter), its name above it.
pub fn page(paper: Paper, format: Format, text: &str, name: &str) -> Result<Vec<u8>, String> {
    let size = paper.size();
    let (pw, ph) = (to_points(size.0), to_points(size.1));
    let sq = squares(format, text)?;
    let side = pw * 0.6;
    let h = if format.two_d() { side } else { side * 0.45 };
    let mut marks = vec![Mark::Text {
        x: pw * 0.2,
        y: ph * 0.18,
        size: 18.0,
        bold: true,
        grey: 0.0,
        text: name.to_string(),
    }];
    marks.extend(code_marks(
        &sq,
        format.two_d(),
        pw * 0.2,
        ph * 0.22,
        side,
        h,
        "",
    ));
    write(&[Sheet {
        size: (pw, ph),
        marks,
    }])
    .map_err(|e| format!("{e:?}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sheet_of_labels_and_a_page() {
        let layout = Layout::preset(0, Paper::A4).unwrap();
        let texts: Vec<String> = (1..=30).map(|n| format!("TUB-{n:04}")).collect();
        let pdf = labels(&layout, Format::Qr, &texts, 1, true, true).unwrap();
        assert_eq!(plenty_pdf::page_count(&pdf), Some(2));
        let one = page(Paper::A4, Format::Ean13, "9300633603205", "Oats").unwrap();
        assert_eq!(plenty_pdf::page_count(&one), Some(1));
        assert!(labels(&layout, Format::Ean13, &["12".into()], 1, false, false).is_err());
    }
}
