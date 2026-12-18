//! The Scan tab (handover §5.2, §5.3): the camera's live picture under the window, its grey frames read by
//! `plenty_codes::reader` (two frames must agree), Single, Keep scanning and Count; a picture, a PDF page or the
//! clipboard read the same way (§5.5); NFC tags held to the phone; where the app was opened.

use codescanner::history::{Scan, Wait};
use codescanner_logic::act::{self, Kept1};
use codescanner_logic::{fill, w};
use plenty_codes::reader::{self, Agree, Options};
use slint::SharedString;

use crate::{model, AppPhone, CodesWindow, LineData, Ui};

/// Scanning's state while the app is open.
#[derive(Default)]
pub struct Scanning {
    /// The camera is open.
    pub open: bool,
    /// The torch is on.
    pub torch: bool,
    /// Two frames in a row must read the same.
    pub agree: Agree,
    /// Keep scanning's wait between the same code.
    pub wait: Wait,
    /// Keep scanning's codes this time: (id, title, format, when).
    pub kept: Vec<(String, String, String, i64)>,
    /// A code was just shown (Single waits until its result closes).
    pub paused: bool,
    /// Ticks since the last frame was read.
    pub ticks: u32,
}

fn options(st: &Ui) -> Options {
    Options {
        formats: codescanner_logic::pages::formats_on(&st.k),
        inverted: st.k.on("codes.scan.inverted"),
        harder: st.k.on("codes.scan.try_harder"),
    }
}

/// The scan mode: 0 Single, 1 Keep scanning, 2 Count.
pub fn mode(win: &CodesWindow, st: &mut Ui, phone: &dyn AppPhone, i: i32) {
    let key = match i {
        1 => "keep",
        2 => "count",
        _ => "single",
    };
    st.k.settings.insert(
        "codes.scan.mode".into(),
        serde_json::Value::String(key.into()),
    );
    if i == 2 && act::current_count(&st.k).is_none() {
        let name = fill(
            "cs_count_default",
            &[&codescanner_logic::data::DAY.to_string()],
        );
        let name = if name.contains(&codescanner_logic::data::DAY.to_string()) {
            w("cs_count_new")
        } else {
            name
        };
        let _ = act::start_count(&mut st.k, phone, &crate::prefix(phone), &name);
    }
    if i != 1 {
        st.scan.kept.clear();
    }
    let _ = st.k.save();
    show(win, st, phone);
}

/// Finish and save the count list.
pub fn finish_count(win: &CodesWindow, st: &mut Ui, phone: &dyn AppPhone) {
    act::finish_count(&mut st.k, phone);
    crate::say(win, &w("cs_count_saved"), false);
    mode(win, st, phone, 0);
}

/// The Scan tab's words and lists, and the camera opened or closed for where the app is.
pub fn show(win: &CodesWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let m = match st.k.text("codes.scan.mode").as_str() {
        "keep" => 1,
        "count" => 2,
        _ => 0,
    };
    win.set_scan_mode(m);
    win.set_scan_hint(
        w(match m {
            2 => "cs_scan_to_add",
            _ => "cs_point_at",
        })
        .into(),
    );
    let allowed = phone.camera_allowed();
    win.set_cam_allowed(allowed);
    win.set_torch_on(st.scan.torch);
    let now = phone.now();
    win.set_ks_count(fill("cs_n_scanned", &[&st.scan.kept.len().to_string()]).into());
    win.set_ks_line(w("cs_beeps_each").into());
    let rows: Vec<LineData> = st
        .scan
        .kept
        .iter()
        .rev()
        .take(3)
        .map(|(id, title, format, at)| LineData {
            id: id.as_str().into(),
            title: title.as_str().into(),
            line: format.as_str().into(),
            when: codescanner::words::ago(*at, now).into(),
            ..LineData::default()
        })
        .collect();
    win.set_ks_rows(model(rows));
    if let Some((_, c)) = act::current_count(&st.k) {
        win.set_ct_name(c.name.as_str().into());
        win.set_ct_totals(c.totals().into());
        let rows: Vec<LineData> = c
            .lines
            .iter()
            .map(|l| LineData {
                title: l.title.as_str().into(),
                line: plenty_codes::make::Format::from_key(&l.format)
                    .map(|f| f.name())
                    .unwrap_or("")
                    .into(),
                qty: l.qty.to_string().into(),
                ..LineData::default()
            })
            .collect();
        win.set_ct_rows(model(rows));
    }
    win.set_ct_finish(w("cs_finish_save").into());
    let want = win.get_screen() == 0 && win.get_tab() == 0 && allowed && !win.get_lock_shown();
    if want && !st.scan.open {
        phone.cam_open(st.k.text("codes.scan.camera") == "front");
        phone.keep_on(st.k.on("codes.scan.keep_on"));
        if st.k.on("codes.scan.torch") {
            st.scan.torch = true;
            phone.torch(true);
        }
        st.scan.open = true;
        st.scan.agree = Agree::default();
    } else if !want && st.scan.open {
        close(win, st, phone);
        return;
    }
    win.set_cam_live(st.scan.open);
}

/// Closes the camera (another screen is up).
pub fn close(win: &CodesWindow, st: &mut Ui, phone: &dyn AppPhone) {
    if st.scan.open {
        phone.cam_close();
        phone.keep_on(false);
        st.scan.open = false;
        st.scan.torch = false;
    }
    win.set_cam_live(false);
}

/// Ten times a second: the camera's newest frame, NFC, where the app was opened, things handed in.
pub fn tick(win: &CodesWindow, st: &mut Ui, phone: &dyn AppPhone) {
    if let Some(place) = phone.opened_at() {
        opened(win, st, phone, &place);
    }
    crate::join_link_opened(win, st, phone);
    if let Some(t) = phone.handed_text() {
        let format = phone.handed_format().unwrap_or_else(|| "QR_CODE".into());
        let before = st.pages.len();
        crate::result::open_shared(win, st, phone, &t, &format);
        crate::result::after_share(st, before);
    }
    if let Some((wd, ht, px)) = phone.handed_picture() {
        let before = st.pages.len();
        read_picture(win, st, phone, wd, ht, &px);
        crate::result::after_share(st, before);
    }
    // "Send straight away": Undo's 5 seconds are up
    if st
        .ha_wait
        .as_ref()
        .is_some_and(|(due, _)| phone.now() >= *due)
    {
        if let Some((_, tag)) = st.ha_wait.take() {
            crate::result::send_ha(win, phone, tag, true);
        }
    }
    if let Some(tag) = phone.nfc_tag() {
        crate::result::open_tag(win, st, phone, &tag);
    }
    if win.get_screen() == 7 {
        crate::forms::nfc_tick(win, st, phone);
    }
    let on_scan = win.get_screen() == 0 && win.get_tab() == 0 && win.get_dialog() == 0;
    if on_scan != st.scan.open && phone.camera_allowed() {
        show(win, st, phone);
    } else if on_scan && !phone.camera_allowed() && win.get_cam_allowed() {
        win.set_cam_allowed(false);
    } else if on_scan && phone.camera_allowed() && !win.get_cam_allowed() {
        show(win, st, phone);
    }
    if !st.scan.open || !on_scan {
        return;
    }
    st.scan.ticks += 1;
    let Some((fw, fh, luma)) = phone.cam_frame() else {
        return;
    };
    let read = reader::frame(&luma, fw, fh, &options(st)).map(|f| f.code);
    let Some(code) = st.scan.agree.see(read.as_ref()) else {
        return;
    };
    found(win, st, phone, &code);
}

/// A code the camera read (two frames agreeing).
fn found(win: &CodesWindow, st: &mut Ui, phone: &dyn AppPhone, code: &plenty_codes::Code) {
    let now = phone.now();
    match win.get_scan_mode() {
        1 => {
            let wait = Wait::ms(&st.k.text("codes.scan.wait"));
            if !st.scan.wait.fresh(&code.format, &code.text, now, wait) {
                return;
            }
            feedback(st, phone);
            let scan = Scan {
                format: code.format.clone(),
                text: code.text.clone(),
                source: "camera".into(),
            };
            let id = match act::scanned(&mut st.k, phone, &crate::prefix(phone), &scan) {
                Kept1::New(id) | Kept1::Again(id, _) => id,
                Kept1::NotKept => String::new(),
            };
            let (_, title) = codescanner::kinds::describe(&code.format, &code.text);
            let format = codescanner::kinds::format_and_kind(
                &code.format,
                codescanner::kinds::describe(&code.format, &code.text).0,
            );
            st.scan.kept.push((id, title, format, now));
            show(win, st, phone);
        }
        2 => {
            let wait = Wait::ms(&st.k.text("codes.scan.wait"));
            if !st.scan.wait.fresh(&code.format, &code.text, now, wait) {
                return;
            }
            feedback(st, phone);
            let (_, title) = codescanner::kinds::describe(&code.format, &code.text);
            act::change_count(&mut st.k, phone, |c| {
                c.scanned(&code.format, &code.text, &title)
            });
            show(win, st, phone);
        }
        _ => {
            feedback(st, phone);
            crate::result::open_scanned(win, st, phone, code, "camera");
        }
    }
}

fn feedback(st: &Ui, phone: &dyn AppPhone) {
    if st.k.on("codes.scan.beep") {
        phone.beep();
    }
    if st.k.on("codes.scan.buzz") {
        phone.buzz();
    }
}

/// Picks a picture (or a PDF page) and reads every code in it.
pub fn pick_picture(phone: &dyn AppPhone, pdf: bool) {
    let then: crate::PixelsThen = Box::new(move |got| {
        let Some((wd, ht, px)) = got else { return };
        crate::later(move |win, st, phone| read_picture(win, st, phone, wd, ht, &px));
    });
    if pdf {
        phone.pick_pdf_page(then);
    } else {
        phone.pick_picture(then);
    }
}

/// Every code in a picture: one goes straight to its result; several are listed; none says so.
pub fn read_picture(
    win: &CodesWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    wd: u32,
    ht: u32,
    px: &[u32],
) {
    let found: Vec<plenty_codes::Code> =
        reader::picture(px, wd as usize, ht as usize, &options(st))
            .into_iter()
            .map(|f| f.code)
            .collect();
    match found.len() {
        0 => crate::say(win, &w("cs_none_in_picture"), false),
        1 => {
            if let Some(c) = found.first() {
                crate::result::open_scanned(win, st, phone, c, "picture");
            }
        }
        _ => {
            st.found = found;
            st.found_source = "picture".into();
            crate::result::open(win, st, phone, crate::result::Pg::Found);
        }
    }
}

/// Reads the clipboard as a code's text.
pub fn from_clipboard(win: &CodesWindow, st: &mut Ui, phone: &dyn AppPhone) {
    match phone.paste().filter(|t| !t.trim().is_empty()) {
        Some(t) => {
            let c = plenty_codes::Code {
                format: "QR_CODE".into(),
                text: t,
            };
            crate::result::open_scanned(win, st, phone, &c, "clipboard");
        }
        None => crate::say(win, &w("cs_clipboard_empty"), false),
    }
}

/// Where the app was opened: a shortcut, the tile, a widget, a tag's link.
pub fn opened(win: &CodesWindow, st: &mut Ui, phone: &dyn AppPhone, place: &str) {
    let place = place.trim_start_matches("open/");
    match place {
        "scan" | "" => {
            win.set_screen(0);
            win.set_tab(0);
        }
        "scan-picture" => pick_picture(phone, false),
        "make-qr" => crate::forms::tile(win, st, phone, "qr:link"),
        "my-card" => crate::forms::open_card(win, st, phone),
        other => {
            if let Some(id) = other.strip_prefix("code/") {
                if st.k.code(id).is_some() {
                    crate::result::full(win, st, phone, id);
                }
            }
        }
    }
    if st.k.state.welcomed && win.get_screen() == 2 {
        win.set_screen(0);
    }
    let _ = SharedString::new();
}
