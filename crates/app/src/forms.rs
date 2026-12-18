//! The forms (handover §5.8, §5.9, §5.13–§5.17): every Make form with its live preview and read-back check, Design a
//! code, My card, Batch make with its label sheet, Check a barcode, Write an NFC tag and Search sites. One Save
//! pinned at the bottom; leaving with changes asks "Save your changes?".

use codescanner::model::{Code, MyCard};
use codescanner_logic::{act, fill, w};
use plenty_codes::content::{self, Contact, Email, Event, Place, Sms, Wifi};
use plenty_codes::draw::Design;
use plenty_codes::gs1::{self, CheckDigit};
use plenty_codes::labels::{Layout, Paper};
use plenty_codes::make::Format;
use serde_json::Value;
use slint::Model;

use crate::{model, strings, AppPhone, CodesWindow, FormField, Ui};

/// What a form is for.
#[derive(Debug, Clone, PartialEq)]
pub enum What {
    /// A code: its format, the QR kind ("" for barcodes), the code it changes.
    Make(String, String, Option<String>),
    /// Design a code (back to the Make form).
    Design,
    /// My card.
    Card,
    /// Batch make and its label sheet.
    Batch,
    /// Check a barcode.
    Check,
    /// A search site (its place in the list, or a new one).
    Site(Option<usize>),
}

/// One field.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Field {
    kind: i32,
    key: String,
    label: String,
    value: String,
    options: Vec<String>,
    chosen: usize,
}

/// A field kept in the form but never shown (Batch make's CSV file).
const HIDDEN: i32 = 99;

/// Batch make's fields for one source only: a list, numbers, or a CSV file's column (all of them showed together).
fn batch_hidden(f: &Form, key: &str) -> bool {
    const LIST: [&str; 1] = ["list"];
    const NUMBERS: [&str; 5] = ["start", "finish", "before", "after", "digits"];
    const CSV: [&str; 3] = ["csv_pick", "csv_column", "csv_heading"];
    match f.pick("source") {
        1 => LIST.contains(&key) || CSV.contains(&key),
        2 => LIST.contains(&key) || NUMBERS.contains(&key),
        _ => NUMBERS.contains(&key) || CSV.contains(&key),
    }
}

/// How many rows the picked CSV file has.
fn text_lines(f: &Form) -> usize {
    f.fields
        .iter()
        .find(|x| x.key == "csv_text")
        .map_or(0, |x| {
            x.value.lines().filter(|l| !l.trim().is_empty()).count()
        })
}

/// Batch make's columns, from the CSV file picked and whether its first row is a heading.
fn csv_columns_now(f: &mut Form) {
    let text = f
        .fields
        .iter()
        .find(|x| x.key == "csv_text")
        .map(|x| x.value.clone())
        .unwrap_or_default();
    let heading = f.on("csv_heading");
    let cols = codescanner::batch::csv_columns(&text, heading);
    if let Some(x) = f.fields.iter_mut().find(|x| x.key == "csv_column") {
        x.options = if cols.is_empty() {
            vec![w("cs_csv_none_yet")]
        } else {
            cols
        };
        x.chosen = x.chosen.min(x.options.len().saturating_sub(1));
    }
}

fn f_text(key: &str, label: &str, value: &str) -> Field {
    Field {
        kind: 0,
        key: key.into(),
        label: w(label),
        value: value.into(),
        ..Field::default()
    }
}
fn f_number(key: &str, label: &str, value: &str) -> Field {
    Field {
        kind: 1,
        ..f_text(key, label, value)
    }
}
fn f_chips(key: &str, label: &str, options: Vec<String>, chosen: usize) -> Field {
    Field {
        kind: 2,
        key: key.into(),
        label: w(label),
        options,
        chosen,
        ..Field::default()
    }
}
fn f_switch(key: &str, label: &str, on: bool) -> Field {
    Field {
        kind: 3,
        key: key.into(),
        label: w(label),
        value: if on { "on".into() } else { String::new() },
        ..Field::default()
    }
}
fn f_button(key: &str, label: &str, value: &str) -> Field {
    Field {
        kind: 6,
        key: key.into(),
        label: w(label),
        value: value.into(),
        ..Field::default()
    }
}
fn preview() -> Field {
    Field {
        kind: 5,
        key: "preview".into(),
        ..Field::default()
    }
}

/// An open form.
#[derive(Debug, Clone, PartialEq)]
pub struct Form {
    what: What,
    fields: Vec<Field>,
    dirty: bool,
    /// The rows and the design as the form opened (or was last saved): Back asks only when they differ.
    start: Option<(Vec<Field>, Design)>,
    problem: String,
    design: Design,
    parent: Option<Box<Form>>,
}

impl Form {
    fn get(&self, key: &str) -> String {
        self.fields
            .iter()
            .find(|f| f.key == key)
            .map(|f| f.value.trim().to_string())
            .unwrap_or_default()
    }
    fn on(&self, key: &str) -> bool {
        self.fields.iter().any(|f| f.key == key && f.value == "on")
    }
    fn pick(&self, key: &str) -> usize {
        self.fields
            .iter()
            .find(|f| f.key == key)
            .map(|f| f.chosen)
            .unwrap_or(0)
    }
}

const SECURITY: [&str; 3] = ["WPA", "WEP", "nopass"];

/// The code's format and text from a Make form (or the problem in words).
fn made(f: &Form) -> Result<(String, String), String> {
    let What::Make(format, kind, _) = &f.what else {
        return Err(String::new());
    };
    let t = match kind.as_str() {
        "link" => {
            let l = f.get("link");
            if l.contains("://") || l.is_empty() {
                l
            } else {
                format!("https://{l}")
            }
        }
        "wifi" => content::make_wifi(&Wifi {
            ssid: f.get("ssid"),
            password: f.get("password"),
            security: SECURITY
                .get(f.pick("security"))
                .unwrap_or(&"WPA")
                .to_string(),
            hidden: f.on("hidden"),
            other: Vec::new(),
        }),
        "contact" => content::make_vcard(&Contact {
            name: f.get("name"),
            phones: Some(f.get("phone"))
                .filter(|s| !s.is_empty())
                .into_iter()
                .collect(),
            emails: Some(f.get("email"))
                .filter(|s| !s.is_empty())
                .into_iter()
                .collect(),
            work: f.get("work"),
            address: f.get("address"),
            ..Contact::default()
        }),
        "event" => content::make_event(&Event {
            title: f.get("title"),
            start: typed_when(&f.get("start")),
            end: typed_when(&f.get("end")),
            place: f.get("place"),
            notes: f.get("notes"),
            other: Vec::new(),
        }),
        "email" => content::make_email(&Email {
            to: f.get("to"),
            subject: f.get("subject"),
            body: f.get("body"),
        }),
        "sms" => content::make_sms(&Sms {
            number: f.get("number"),
            body: f.get("body"),
        }),
        "phone" => content::make_phone(&f.get("number")),
        "place" => content::make_place(&Place {
            lat: f.get("lat").parse().unwrap_or(0.0),
            lon: f.get("lon").parse().unwrap_or(0.0),
            query: String::new(),
        }),
        _ => f.get("text"),
    };
    if t.trim().is_empty() || t == "https://" {
        return Err(w("cs_fill_in"));
    }
    let fm = Format::from_key(format).ok_or_else(|| w("cs_fill_in"))?;
    plenty_codes::make::prepare(fm, &t).map_err(|e| e.words())?;
    Ok((format.clone(), t))
}

/// "2026-12-17 10:00" (or a date alone) as a calendar time.
fn typed_when(s: &str) -> Option<content::When> {
    let digits: String = s.chars().filter(char::is_ascii_digit).collect();
    match digits.len() {
        8 => content::when(&digits),
        12 => content::when(&format!("{}T{}00", digits.get(..8)?, digits.get(8..)?)),
        _ => None,
    }
}

/// A Make tile, or a tool.
pub fn tile(win: &CodesWindow, st: &mut Ui, phone: &dyn AppPhone, key: &str) {
    if let Some(kind) = key.strip_prefix("qr:") {
        open_make(win, st, phone, "QR_CODE", kind, None, &[]);
    } else if let Some(format) = key.strip_prefix("format:") {
        open_make(win, st, phone, format, "", None, &[]);
    } else if let Some(tool) = key.strip_prefix("tool:") {
        match tool {
            "my-card" => open_card(win, st, phone),
            "batch-make" | "label-sheet" => open_batch(win, st, phone),
            "check-barcode" => {
                let f = Form {
                    what: What::Check,
                    fields: vec![
                        f_number("number", "cs_number", ""),
                        Field {
                            kind: 4,
                            key: "verdict".into(),
                            label: w("cs_check_hint"),
                            ..Field::default()
                        },
                    ],
                    dirty: false,
                    start: None,
                    problem: String::new(),
                    design: Design::default(),
                    parent: None,
                };
                show_form(win, st, f, &w("cs_check_barcode"));
            }
            "write-nfc" => crate::type_line(
                win,
                st,
                "nfc_text",
                &w("cs_write_nfc"),
                &w("cs_nfc_what"),
                "",
            ),
            "scan-picture" => crate::scan::pick_picture(phone, false),
            _ => {}
        }
    }
}

fn open_make(
    win: &CodesWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    format: &str,
    kind: &str,
    id: Option<String>,
    values: &[(&str, String)],
) {
    let mut fields = vec![preview()];
    match kind {
        "link" => fields.push(f_text("link", "cs_f_link", "https://")),
        "text" => fields.push(f_text("text", "cs_text", "")),
        "wifi" => {
            fields.push(f_text("ssid", "cs_network", ""));
            fields.push(Field {
                kind: 7,
                ..f_text("password", "cs_password", "")
            });
            fields.push(f_chips(
                "security",
                "cs_security",
                vec!["WPA2 or WPA3".into(), "WEP".into(), w("cs_none")],
                0,
            ));
            fields.push(f_switch("hidden", "cs_hidden", false));
        }
        "contact" => {
            for (k, l) in [
                ("name", "cs_name"),
                ("phone", "cs_phone"),
                ("email", "cs_email"),
                ("work", "cs_work"),
                ("address", "cs_address"),
            ] {
                fields.push(f_text(k, l, ""));
            }
        }
        "event" => {
            fields.push(f_text("title", "cs_event", ""));
            fields.push(f_text("start", "cs_starts", ""));
            fields.push(f_text("end", "cs_ends", ""));
            fields.push(f_text("place", "cs_where", ""));
            fields.push(f_text("notes", "cs_notes", ""));
        }
        "email" => {
            fields.push(f_text("to", "cs_to", ""));
            fields.push(f_text("subject", "cs_subject", ""));
            fields.push(f_text("body", "cs_message", ""));
        }
        "sms" => {
            fields.push(f_number("number", "cs_phone", ""));
            fields.push(f_text("body", "cs_message", ""));
        }
        "phone" => fields.push(f_number("number", "cs_phone", "")),
        "place" => {
            fields.push(f_number("lat", "cs_lat", ""));
            fields.push(f_number("lon", "cs_lon", ""));
        }
        _ => fields.push(f_text("text", "cs_f_code", "")),
    }
    fields.push(f_text("title", "cs_name_in_history", ""));
    fields.push(f_button("design", "cs_design", ""));
    for (k, v) in values {
        if let Some(f) = fields.iter_mut().find(|f| f.key == *k) {
            f.value = v.clone();
        }
    }
    let design = id
        .as_deref()
        .and_then(|i| st.k.code(i))
        .map(|c| crate::draw::design_of(&st.k, c.design.as_ref()))
        .unwrap_or_else(|| crate::draw::starting(&st.k));
    let title = if kind.is_empty() {
        Format::from_key(format)
            .map(|f| f.name().to_string())
            .unwrap_or_default()
    } else {
        codescanner::kinds::short_name(kind).to_string()
    };
    let f = Form {
        what: What::Make(format.into(), kind.into(), id),
        fields,
        dirty: false,
        start: None,
        problem: String::new(),
        design,
        parent: None,
    };
    crate::scan::close(win, st, phone);
    show_form(win, st, f, &fill("cs_make_a", &[&title]));
}

/// Edit a copy: the Make form filled from a code.
pub fn edit_copy(win: &CodesWindow, st: &mut Ui, phone: &dyn AppPhone, c: &Code) {
    let mut values: Vec<(&str, String)> = vec![("title", c.title.clone())];
    let kind = match content::read(&c.format, &c.text) {
        content::Content::Link(l) => {
            values.push(("link", l));
            "link"
        }
        content::Content::Wifi(wf) => {
            values.push(("ssid", wf.ssid));
            values.push(("password", wf.password));
            "wifi"
        }
        _ if c.format == "QR_CODE" => {
            values.push(("text", c.text.clone()));
            "text"
        }
        _ => {
            values.push(("text", c.text.clone()));
            ""
        }
    };
    open_make(win, st, phone, &c.format, kind, None, &values);
}

/// My card (§5.17): its form, with the card's code at the top; screenshots allowed while it shows (C1).
pub fn open_card(win: &CodesWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let c = st.k.my_card().unwrap_or_default();
    let inc = |f: &str| c.includes(f);
    let fields = vec![
        preview(),
        f_text("name", "cs_name", &c.name),
        f_text("mobile", "cs_mobile", &c.mobile),
        f_switch("i_mobile", "cs_include_mobile", inc("mobile")),
        f_text("email", "cs_email", &c.email),
        f_switch("i_email", "cs_include_email", inc("email")),
        f_text("work", "cs_work", &c.work),
        f_switch("i_work", "cs_include_work", inc("work")),
        f_text("address", "cs_address", &c.address),
        f_switch("i_address", "cs_include_address", inc("address")),
        f_button("full", "cs_show_full", ""),
    ];
    let f = Form {
        what: What::Card,
        fields,
        dirty: false,
        start: None,
        problem: String::new(),
        design: Design::default(),
        parent: None,
    };
    crate::scan::close(win, st, phone);
    phone.allow_screenshots(true);
    show_form(win, st, f, &w("cs_my_card"));
}

fn card_of(f: &Form, old: Option<MyCard>) -> MyCard {
    let mut c = old.unwrap_or_default();
    c.name = f.get("name");
    c.mobile = f.get("mobile");
    c.email = f.get("email");
    c.work = f.get("work");
    c.address = f.get("address");
    for k in ["mobile", "email", "work", "address"] {
        c.include
            .insert(k.into(), Value::Bool(f.on(&format!("i_{k}"))));
    }
    c
}

fn open_batch(win: &CodesWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let presets: Vec<String> = plenty_codes::labels::PRESETS
        .iter()
        .map(|p| p.name.to_string())
        .collect();
    let preset = plenty_codes::labels::PRESETS
        .iter()
        .position(|p| p.key == st.k.text("codes.labels.preset"))
        .unwrap_or(0);
    let fields = vec![
        f_chips(
            "source",
            "cs_source",
            vec![w("cs_a_list"), w("cs_numbers"), w("cs_a_csv")],
            0,
        ),
        f_button("csv_pick", "cs_csv_file", ""),
        f_chips("csv_column", "cs_csv_column", vec![w("cs_csv_none_yet")], 0),
        f_switch("csv_heading", "cs_csv_heading", true),
        Field {
            kind: HIDDEN,
            key: "csv_text".into(),
            ..Field::default()
        },
        Field {
            kind: 8,
            ..f_text("list", "cs_list", "")
        },
        f_number("start", "cs_start_at", "1"),
        f_number("finish", "cs_finish_at", "100"),
        f_text("before", "cs_before", ""),
        f_text("after", "cs_after", ""),
        f_number("digits", "cs_digits", "4"),
        f_chips(
            "format",
            "cs_kind",
            vec!["QR".into(), "Code 128".into(), "Data Matrix".into()],
            0,
        ),
        Field {
            kind: 4,
            key: "summary".into(),
            ..Field::default()
        },
        f_chips(
            "paper",
            "cs_paper",
            vec![w("cs_a4"), w("cs_letter")],
            usize::from(st.k.text("codes.labels.paper") == "letter"),
        ),
        f_chips("preset", "cs_labels", presets, preset),
        f_number("label", "cs_start_label", "1"),
        f_switch("captions", "cs_text_under", true),
        f_switch("lines", "cs_cut_lines", false),
        f_button("history", "cs_save_all", ""),
    ];
    let f = Form {
        what: What::Batch,
        fields,
        dirty: false,
        start: None,
        problem: String::new(),
        design: Design::default(),
        parent: None,
    };
    crate::scan::close(win, st, phone);
    show_form(win, st, f, &w("cs_batch_make"));
}

fn batch_texts(f: &Form) -> Result<Vec<String>, String> {
    let src = if f.pick("source") == 2 {
        // the raw file, not trimmed
        let text = f
            .fields
            .iter()
            .find(|x| x.key == "csv_text")
            .map(|x| x.value.clone())
            .unwrap_or_default();
        codescanner::batch::Source::Csv {
            text,
            column: f.pick("csv_column"),
            heading: f.on("csv_heading"),
        }
    } else if f.pick("source") == 1 {
        codescanner::batch::Source::Numbers {
            start: f.get("start").parse().unwrap_or(1),
            finish: f.get("finish").parse().unwrap_or(1),
            before: f.get("before"),
            after: f.get("after"),
            digits: f.get("digits").parse().unwrap_or(0),
        }
    } else {
        codescanner::batch::Source::List(f.get("list").replace([',', ';'], "\n"))
    };
    codescanner::batch::texts(&src).map_err(|p| p.words())
}

fn batch_format(f: &Form) -> Format {
    match f.pick("format") {
        1 => Format::Code128,
        2 => Format::DataMatrix,
        _ => Format::Qr,
    }
}

/// A search site's form.
pub fn open_site(win: &CodesWindow, st: &mut Ui, _phone: &dyn AppPhone, row: Option<usize>) {
    let s = row
        .and_then(|r| st.k.sites().get(r).cloned())
        .map(|(_, s)| s)
        .unwrap_or_default();
    let fields = vec![
        f_text("name", "cs_name", &s.name),
        f_text("template", "cs_address_code", &s.template),
    ];
    let f = Form {
        what: What::Site(row),
        fields,
        dirty: false,
        start: None,
        problem: String::new(),
        design: Design::default(),
        parent: None,
    };
    // titled for the site (or Add a site), apart from the Search sites page it opens from
    let title = if row.is_some() && !s.name.trim().is_empty() {
        s.name.trim().to_string()
    } else {
        w("cs_add_site")
    };
    show_form(win, st, f, &title);
}

fn show_form(win: &CodesWindow, st: &mut Ui, f: Form, title: &str) {
    win.set_fm_title(title.into());
    // a form opened over another form (Design) keeps where the first came from
    if win.get_screen() != 8 {
        st.form_from_settings = win.get_screen() == 1;
    }
    st.form = Some(f);
    // a new form starts with a new list of rows; edits after that change the rows in place
    win.set_fm_fields(model(Vec::new()));
    redraw(win, st);
    // as it opened, once drawn (the drawing fills in rows worked out from the others)
    if let Some(f) = st.form.as_mut() {
        if f.start.is_none() {
            f.start = Some((f.fields.clone(), f.design.clone()));
        }
    }
    win.set_screen(8);
}

/// Draws the form again (the preview and the live notes follow what's typed).
fn redraw(win: &CodesWindow, st: &mut Ui) {
    let Some(f) = st.form.as_mut() else { return };
    let mut note = String::new();
    let mut bad = false;
    let mut pic: Option<slint::Image> = None;
    match &f.what {
        What::Make(..) | What::Design => {
            let target = if f.what == What::Design {
                f.parent.as_deref()
            } else {
                Some(&*f)
            };
            match target.map(made) {
                Some(Ok((format, t))) => match crate::draw::image(&format, &t, &f.design, 512) {
                    Some((img, ok)) => {
                        pic = Some(img);
                        note = w(if ok {
                            "cs_scans_well"
                        } else {
                            "cs_might_not_scan"
                        });
                        bad = !ok;
                    }
                    None => {
                        note = w("cs_fill_in");
                    }
                },
                Some(Err(e)) => {
                    note = if e.is_empty() { w("cs_fill_in") } else { e };
                    bad = true;
                }
                None => {}
            }
        }
        What::Card => {
            let card = card_of(f, None);
            if let Some((img, _)) =
                crate::draw::image("QR_CODE", &card.vcard(), &Design::default(), 512)
            {
                pic = Some(img);
            }
            note = card.name.clone();
        }
        What::Batch => {
            let summary = match batch_texts(f) {
                Ok(t) => {
                    let (a, b) = codescanner::batch::preview(&t);
                    let failed = codescanner::batch::make(batch_format(f), &t).summary();
                    format!("{a} · {b} {failed}")
                }
                Err(e) => e,
            };
            if let Some(x) = f.fields.iter_mut().find(|x| x.key == "summary") {
                x.label = summary;
            }
        }
        What::Check => {
            let n: String = f
                .get("number")
                .chars()
                .filter(char::is_ascii_digit)
                .collect();
            let mut lines = Vec::new();
            match gs1::check_state(&n) {
                Some(CheckDigit::Right) => lines.push(w("cs_check_right")),
                Some(CheckDigit::Wrong(d)) => lines.push(fill("cs_check_wrong", &[&d.to_string()])),
                Some(CheckDigit::Needs(d)) => lines.push(fill("cs_check_needs", &[&d.to_string()])),
                None => {}
            }
            if let Some(p) = gs1::prefix(&n) {
                let used_for = codescanner::words::prefix_use(p.used_for);
                lines.push(if p.place.is_empty() {
                    used_for.to_string()
                } else {
                    format!("{} · {used_for}", p.place)
                });
            }
            f.problem = lines.join("\n");
            // the answer is its own line under the box, as you type (it was the box's label, hidden behind the
            // typed number, so the check seemed to do nothing: the phone check of 18 Dec)
            if let Some(x) = f.fields.iter_mut().find(|x| x.key == "verdict") {
                x.label = if f.problem.is_empty() {
                    w(if n.is_empty() {
                        "cs_check_hint"
                    } else {
                        "cs_check_short"
                    })
                } else {
                    f.problem.clone()
                };
            }
        }
        What::Site(_) => {}
    }
    let batch = f.what == What::Batch;
    let fields: Vec<FormField> = f
        .fields
        .iter()
        .map(|x| FormField {
            kind: if batch && batch_hidden(f, &x.key) {
                HIDDEN
            } else {
                x.kind
            },
            key: x.key.as_str().into(),
            label: if x.kind == 5 {
                note.as_str().into()
            } else {
                x.label.as_str().into()
            },
            value: x.value.as_str().into(),
            hint: Default::default(),
            options: strings(x.options.clone()),
            chosen: x.chosen as i32,
            picture: if x.kind == 5 {
                pic.clone().unwrap_or_default()
            } else {
                Default::default()
            },
            problem: if x.kind == 5 && bad {
                "!".into()
            } else {
                Default::default()
            },
        })
        .collect();
    // Rows are changed in place: replacing the whole list rebuilt the box being typed in, so the keyboard
    // closed and the cursor was lost after every letter (Pixel check, 17 Dec).
    let rows = win.get_fm_fields();
    let same = rows.row_count() == fields.len()
        && fields.iter().enumerate().all(|(i, n)| {
            rows.row_data(i)
                .is_some_and(|r| r.key == n.key && r.kind == n.kind)
        });
    if same {
        for (i, n) in fields.into_iter().enumerate() {
            rows.set_row_data(i, n);
        }
    } else {
        win.set_fm_fields(model(fields));
    }
    win.set_fm_problem(if f.what == What::Check {
        "".into()
    } else {
        f.problem.as_str().into()
    });
    win.set_fm_save(
        w(match f.what {
            What::Batch => "cs_make_sheet",
            What::Check => "cs_make_barcode",
            What::Design => "cs_use_design",
            _ => "cs_save",
        })
        .into(),
    );
}

/// Words typed in a field.
pub fn text(win: &CodesWindow, st: &mut Ui, _phone: &dyn AppPhone, i: usize, t: &str) {
    if let Some(f) = st.form.as_mut() {
        if let Some(x) = f.fields.get_mut(i) {
            x.value = t.to_string();
            f.dirty = true;
        }
        if f.what == What::Design {
            f.design.caption = f.get("caption");
            if let Ok(m) = f.get("margin").parse::<u8>() {
                f.design.margin = m.min(10);
            }
        }
    }
    redraw(win, st);
}

/// A chip chosen.
pub fn chip(win: &CodesWindow, st: &mut Ui, _phone: &dyn AppPhone, i: usize, j: usize) {
    if let Some(f) = st.form.as_mut() {
        if let Some(x) = f.fields.get_mut(i) {
            x.chosen = j;
            f.dirty = true;
            let key = x.key.clone();
            if f.what == What::Design {
                let pick = |list: &[&str]| list.get(j).copied().unwrap_or("square").to_string();
                match key.as_str() {
                    "dots" => {
                        f.design.dots = pick(&["square", "rounded", "round", "diamond", "bars"])
                    }
                    "corners" => f.design.corners = pick(&["square", "rounded", "round", "leaf"]),
                    "ecc" => f.design.ecc = pick(&["low", "medium", "quartile", "high"]),
                    "mode" => {
                        f.design.colour_mode = ["one", "fade", "corners"]
                            .get(j)
                            .copied()
                            .unwrap_or("one")
                            .to_string();
                        if f.design.colour_mode == "corners" {
                            f.design.corner_colours = vec![f.design.fg.clone(); 3];
                        }
                    }
                    "frame" => {
                        f.design.frame = ["none", "rounded", "label"]
                            .get(j)
                            .copied()
                            .unwrap_or("none")
                            .to_string()
                    }
                    "centre" => {
                        let icon = CENTRES.get(j).map_or("none", |c| c.0);
                        if icon == "none" {
                            f.design.centre.kind = "none".into();
                        } else {
                            f.design.centre.kind = "icon".into();
                            f.design.centre.icon = icon.into();
                            // a picture in the middle needs the code to carry more spare: the highest level
                            f.design.ecc = "high".into();
                        }
                    }
                    _ => {}
                }
            }
        }
    }
    redraw(win, st);
}

/// A switch.
pub fn switch(win: &CodesWindow, st: &mut Ui, _phone: &dyn AppPhone, i: usize, on: bool) {
    if let Some(f) = st.form.as_mut() {
        if let Some(x) = f.fields.get_mut(i) {
            x.value = if on { "on".into() } else { String::new() };
            f.dirty = true;
        }
        if f.what == What::Design {
            f.design.transparent = f.on("transparent");
        }
        if f.what == What::Batch {
            csv_columns_now(f);
        }
    }
    redraw(win, st);
}

/// A row that opens something (Design ›, Show full screen, a colour, Save all to History).
pub fn button(win: &CodesWindow, st: &mut Ui, phone: &dyn AppPhone, i: usize) {
    let Some(f) = st.form.clone() else { return };
    let key = f.fields.get(i).map(|x| x.key.clone()).unwrap_or_default();
    match key.as_str() {
        "design" => {
            let idx = |v: &str, list: &[&str]| list.iter().position(|x| *x == v).unwrap_or(0);
            let d = f.design.clone();
            let fields = vec![
                preview(),
                // the README's fades, a picture in the middle (an icon), a frame and the see-through background were
                // missing from the page (the phone check of 18 Dec); the preview's "Scans well" is the contrast check
                f_chips(
                    "mode",
                    "cs_colour_mode",
                    ["cs_one_colour", "cs_fade", "cs_corner_colours"]
                        .iter()
                        .map(|k| w(k))
                        .collect(),
                    idx(&d.colour_mode, &["one", "fade", "corners"]),
                ),
                f_button("fg", "cs_fg", &d.fg),
                f_button("fg2", "cs_fg2", &d.fg2),
                f_button("bg", "cs_bg", &d.bg),
                f_switch("transparent", "cs_see_through", d.transparent),
                f_chips(
                    "dots",
                    "cs_dots",
                    [
                        "cs_square",
                        "cs_rounded",
                        "cs_round",
                        "cs_diamond",
                        "cs_bars",
                    ]
                    .iter()
                    .map(|k| w(k))
                    .collect(),
                    idx(&d.dots, &["square", "rounded", "round", "diamond", "bars"]),
                ),
                f_chips(
                    "corners",
                    "cs_corners",
                    ["cs_square", "cs_rounded", "cs_round", "cs_leaf"]
                        .iter()
                        .map(|k| w(k))
                        .collect(),
                    idx(&d.corners, &["square", "rounded", "round", "leaf"]),
                ),
                f_chips(
                    "ecc",
                    "cs_ecc",
                    [
                        "cs_ecc_low",
                        "cs_ecc_medium",
                        "cs_ecc_quartile",
                        "cs_ecc_high",
                    ]
                    .iter()
                    .map(|k| w(k))
                    .collect(),
                    idx(&d.ecc, &["low", "medium", "quartile", "high"]),
                ),
                f_chips(
                    "centre",
                    "cs_centre",
                    CENTRES.iter().map(|(_, k)| w(k)).collect(),
                    CENTRES
                        .iter()
                        .position(|(i, _)| {
                            (*i == "none" && d.centre.kind != "icon")
                                || (d.centre.kind == "icon" && *i == d.centre.icon)
                        })
                        .unwrap_or(0),
                ),
                f_chips(
                    "frame",
                    "cs_frame",
                    ["cs_frame_none", "cs_frame_rounded", "cs_frame_label"]
                        .iter()
                        .map(|k| w(k))
                        .collect(),
                    idx(&d.frame, &["none", "rounded", "label"]),
                ),
                f_number("margin", "cs_margin_dots", &d.margin.to_string()),
                f_text("caption", "cs_caption", &d.caption),
                f_button("style", "cs_save_style", ""),
            ];
            let child = Form {
                what: What::Design,
                fields,
                dirty: false,
                start: None,
                problem: String::new(),
                design: d,
                parent: Some(Box::new(f)),
            };
            show_form(win, st, child, &w("cs_design"));
        }
        "csv_pick" => phone.pick_file(
            "text/*",
            Box::new(|got| {
                let Some(bytes) = got else { return };
                crate::later(move |win, st, _phone| {
                    if bytes.len() > 4_000_000 {
                        crate::say(win, &w("cs_csv_too_big"), false);
                        return;
                    }
                    if let Some(f) = st.form.as_mut() {
                        let text = String::from_utf8_lossy(&bytes).to_string();
                        if let Some(x) = f.fields.iter_mut().find(|x| x.key == "csv_text") {
                            x.value = text;
                        }
                        let n = text_lines(f);
                        if let Some(x) = f.fields.iter_mut().find(|x| x.key == "csv_pick") {
                            x.value = fill("cs_csv_rows", &[&n.to_string()]);
                        }
                        csv_columns_now(f);
                        f.dirty = true;
                    }
                    redraw(win, st);
                });
            }),
        ),
        "fg" | "fg2" | "bg" => {
            let now = plenty_codes::draw::rgb(match key.as_str() {
                "fg" => &f.design.fg,
                "fg2" => &f.design.fg2,
                _ => &f.design.bg,
            });
            let rgb = (u32::from(now.0) << 16) | (u32::from(now.1) << 8) | u32::from(now.2);
            let k: &'static str = match key.as_str() {
                "fg" => "design.fg",
                "fg2" => "design.fg2",
                _ => "design.bg",
            };
            crate::open_colour(
                win,
                &w(match key.as_str() {
                    "fg" => "cs_fg",
                    "fg2" => "cs_fg2",
                    _ => "cs_bg",
                }),
                k,
                &[
                    0x000000,
                    0xFFFFFF,
                    crate::BAR,
                    crate::ACCENT,
                    0x1B5E20,
                    0xB71C1C,
                ],
                rgb,
            );
        }
        "style" => crate::type_line(
            win,
            st,
            "style_name",
            &w("cs_save_style"),
            &w("cs_name"),
            "",
        ),
        "full" => {
            let card = card_of(&f, st.k.my_card());
            crate::result::show_full(win, st, phone, "QR_CODE", &card.vcard(), &card.name, "");
        }
        "history" => {
            if let Ok(texts) = batch_texts(&f) {
                let format = batch_format(&f);
                let m = codescanner::batch::make(format, &texts);
                for t in &m.ready {
                    act::save_made(
                        &mut st.k,
                        phone,
                        &crate::prefix(phone),
                        None,
                        format.key(),
                        t,
                        "",
                        None,
                    );
                }
                crate::say(
                    win,
                    &fill("cs_kept_n", &[&m.ready.len().to_string()]),
                    false,
                );
            }
        }
        _ => {}
    }
}

/// Design's middle: none, or one of Plenty Core's icons drawn there (`plenty_ui::icons`' names).
const CENTRES: [(&str, &str); 9] = [
    ("none", "cs_centre_none"),
    ("link", "cs_centre_link"),
    ("call", "cs_centre_phone"),
    ("message", "cs_centre_message"),
    ("place", "cs_centre_place"),
    ("person", "cs_centre_contact"),
    ("shopping", "cs_centre_shop"),
    ("home", "cs_centre_home"),
    ("heart", "cs_centre_heart"),
];

/// A colour picked in Design a code.
pub fn design_colour(
    win: &CodesWindow,
    st: &mut Ui,
    _phone: &dyn AppPhone,
    key: &str,
    colour: u32,
) {
    if let Some(f) = st.form.as_mut() {
        let hex = format!("#{colour:06X}");
        match key {
            "design.fg" => {
                f.design.fg = hex.clone();
                if f.design.colour_mode == "corners" {
                    f.design.corner_colours = vec![hex.clone(); 3];
                }
            }
            "design.fg2" => f.design.fg2 = hex.clone(),
            _ => f.design.bg = hex.clone(),
        }
        let k = key.trim_start_matches("design.");
        if let Some(x) = f.fields.iter_mut().find(|x| x.key == k) {
            x.value = hex;
        }
        f.dirty = true;
    }
    redraw(win, st);
}

/// Save (the one pinned button).
pub fn save(win: &CodesWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let Some(f) = st.form.clone() else { return };
    match &f.what {
        What::Make(_, _, id) => match made(&f) {
            Ok((format, t)) => {
                let design = serde_json::to_value(&f.design).ok();
                if let Some(new) = act::save_made(
                    &mut st.k,
                    phone,
                    &crate::prefix(phone),
                    id.as_deref(),
                    &format,
                    &t,
                    &f.get("title"),
                    design,
                ) {
                    st.form = None;
                    crate::say(win, &w("cs_saved"), false);
                    crate::result::open(win, st, phone, crate::result::Pg::Code(new));
                }
            }
            Err(e) => {
                if let Some(x) = st.form.as_mut() {
                    x.problem = if e.is_empty() { w("cs_fill_in") } else { e };
                }
                redraw(win, st);
            }
        },
        What::Design => {
            if let Some(mut parent) = f.parent.clone() {
                parent.design = f.design.clone();
                parent.dirty = true;
                st.form = Some(*parent);
                win.set_fm_title(w("cs_make_code").into());
                redraw(win, st);
            }
        }
        What::Card => {
            let card = card_of(&f, st.k.my_card());
            act::save_card(&mut st.k, phone, &card);
            if let Some(x) = st.form.as_mut() {
                x.dirty = false;
                x.start = Some((x.fields.clone(), x.design.clone()));
            }
            crate::say(win, &w("cs_saved"), false);
        }
        What::Batch => {
            let texts = match batch_texts(&f) {
                Ok(t) => t,
                Err(e) => {
                    crate::say(win, &e, false);
                    return;
                }
            };
            let paper = if f.pick("paper") == 1 {
                Paper::Letter
            } else {
                Paper::A4
            };
            let Some(layout) = Layout::preset(f.pick("preset"), paper) else {
                return;
            };
            let start = f.get("label").parse().unwrap_or(1);
            match codescanner_logic::sheet::labels(
                &layout,
                batch_format(&f),
                &texts,
                start,
                f.on("captions"),
                f.on("lines"),
            ) {
                Ok(pdf) => {
                    let _ =
                        phone.share_files(&[("labels.pdf".into(), "application/pdf".into(), pdf)]);
                }
                Err(e) => crate::say(win, &e, false),
            }
        }
        What::Check => {
            let n: String = f
                .get("number")
                .chars()
                .filter(char::is_ascii_digit)
                .collect();
            let format = match n.len() {
                8 => "EAN_8",
                12 => "UPC_A",
                _ => "EAN_13",
            };
            open_make(win, st, phone, format, "", None, &[("text", n)]);
        }
        What::Site(row) => {
            let template = f.get("template");
            if let Err(e) = codescanner::sites::check(&template) {
                crate::say(win, e, false);
                return;
            }
            let mut list: Vec<(String, String)> =
                st.k.sites()
                    .into_iter()
                    .map(|(_, s)| (s.name, s.template))
                    .collect();
            match row.and_then(|r| list.get_mut(r)) {
                Some(x) => *x = (f.get("name"), template),
                None => list.push((f.get("name"), template)),
            }
            act::save_sites(&mut st.k, phone, &crate::prefix(phone), &list);
            st.form = None;
            win.set_screen(1);
            crate::show_settings(win, st, phone);
        }
    }
}

/// Back from a form: "Save your changes?" when something changed.
pub fn back(win: &CodesWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let Some(f) = st.form.clone() else {
        win.set_screen(0);
        return;
    };
    // changed and then put back as it was (a switch turned on and off again) isn't a change
    let changed = f.dirty && f.start.as_ref() != Some(&(f.fields.clone(), f.design.clone()));
    if changed && !matches!(f.what, What::Batch | What::Check | What::Design) {
        crate::ask(
            win,
            st,
            "form",
            &w("cs_save_changes"),
            &w("cs_save_changes_line"),
            &w("cs_save"),
            false,
        );
        win.set_ask_no(w("cs_dont_save").into());
        return;
    }
    leave(win, st, phone);
}

fn leave(win: &CodesWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let f = st.form.take();
    if let Some(Form {
        what: What::Design,
        parent: Some(p),
        ..
    }) = f
    {
        st.form = Some(*p);
        redraw(win, st);
        return;
    }
    if matches!(
        f,
        Some(Form {
            what: What::Card,
            ..
        })
    ) {
        phone.allow_screenshots(false);
    }
    if std::mem::take(&mut st.form_from_settings)
        || matches!(
            f,
            Some(Form {
                what: What::Site(_),
                ..
            })
        )
    {
        win.set_screen(1);
        crate::show_settings(win, st, phone);
        return;
    }
    crate::result::show(win, st, phone);
}

/// A question answered for a form.
pub fn asked(win: &CodesWindow, st: &mut Ui, phone: &dyn AppPhone, what: &str, yes: bool) {
    if what == "form" {
        if yes {
            save(win, st, phone);
        } else {
            leave(win, st, phone);
        }
    }
}

/// A choice for a folder's menu. True when it was one.
pub fn chose(win: &CodesWindow, st: &mut Ui, phone: &dyn AppPhone, what: &str, i: usize) -> bool {
    let Some(fid) = what.strip_prefix("folder_menu:") else {
        return false;
    };
    if i == 0 {
        let name =
            st.k.folders()
                .into_iter()
                .find(|(id, _)| id == fid)
                .map(|(_, f)| f.name)
                .unwrap_or_default();
        crate::type_line(
            win,
            st,
            &format!("rename_folder:{fid}"),
            &w("cs_rename"),
            &w("cs_name"),
            &name,
        );
    } else {
        act::to_bin(&mut st.k, phone, &[fid.to_string()]);
        crate::result::show(win, st, phone);
    }
    true
}

/// A line typed (dialog 8) for `what`.
pub fn line_typed(win: &CodesWindow, st: &mut Ui, phone: &dyn AppPhone, what: &str, text: &str) {
    match what {
        "count_name" => {
            act::change_count(&mut st.k, phone, |c| c.name = text.trim().to_string());
            crate::scan::show(win, st, phone);
        }
        "new_folder" | "new_folder_move" => {
            let id = act::new_folder(&mut st.k, phone, &crate::prefix(phone), text);
            if what == "new_folder_move" {
                if let Some(id) = id {
                    crate::tabs::put_in_folder(win, st, phone, &id);
                }
            } else {
                crate::result::show(win, st, phone);
            }
        }
        "style_name" => {
            if let Some(f) = st.form.as_ref() {
                if let Ok(v) = serde_json::to_value(&f.design) {
                    act::save_style(&mut st.k, phone, &crate::prefix(phone), text, v);
                    crate::say(win, &w("cs_style_saved"), false);
                }
            }
        }
        "nfc_text" => {
            if !text.trim().is_empty() {
                crate::result::open(
                    win,
                    st,
                    phone,
                    crate::result::Pg::Write(text.trim().to_string()),
                );
            }
        }
        other => {
            if let Some(fid) = other.strip_prefix("rename_folder:") {
                act::rename_folder(&mut st.k, phone, fid, text);
                crate::result::show(win, st, phone);
            }
        }
    }
}

/// While Write an NFC tag shows: how writing went.
pub fn nfc_tick(win: &CodesWindow, st: &mut Ui, phone: &dyn AppPhone) {
    if !matches!(st.pages.last(), Some(crate::result::Pg::Write(_))) {
        return;
    }
    // before Write is tapped there is no outcome yet (it showed "This tag can't take a message" on opening)
    if !st.nfc_waiting {
        return;
    }
    let (state, words) = phone.nfc_outcome();
    if state == 1 || (state == 2 && !words.is_empty()) {
        crate::say(win, &words, false);
        phone.nfc_cancel();
        st.nfc_waiting = false;
    }
}
