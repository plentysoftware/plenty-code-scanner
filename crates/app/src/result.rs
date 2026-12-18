//! A result and the other pages (handover §5.4, §5.5, §5.10, §5.12, §5.20): a code's result by its kind (product,
//! book, link with its checks, Wi-Fi, GS1, contact, event, email, message, phone, place, text, NFC tag, Home
//! Assistant tag), Show me why, the codes found in a picture, Folders, Count lists, and Show full screen.

use codescanner::model::Code;
use codescanner_logic::{act, fill, w};
use plenty_codes::content::{self, Content};
use plenty_codes::link;
use slint::SharedString;

use crate::{model, strings, AppPhone, CodesWindow, PageItem, Ui};

/// A page.
#[derive(Debug, Clone, PartialEq)]
pub enum Pg {
    /// A code in History (its id).
    Code(String),
    /// A code shown but not kept (Save to History off, or read from a tag).
    Shown(Box<Code>),
    /// Show me why, for a link.
    Why(String),
    /// The codes found in a picture.
    Found,
    /// Folders.
    Folders,
    /// Count lists.
    Counts,
    /// An NFC tag held to the phone (its words, its records' text).
    Tag(Vec<(String, String)>, Vec<String>),
    /// Write an NFC tag (what goes on it).
    Write(String),
}

fn item(kind: i32, id: &str, title: &str, line: &str, value: &str) -> PageItem {
    PageItem {
        kind,
        id: id.into(),
        title: title.into(),
        line: line.into(),
        value: value.into(),
        ..PageItem::default()
    }
}

/// Opens a page over what's showing.
pub fn open(win: &CodesWindow, st: &mut Ui, phone: &dyn AppPhone, p: Pg) {
    crate::scan::close(win, st, phone);
    st.pages.push(p);
    show(win, st, phone);
}

/// A code was read (camera, picture, clipboard, share): kept in History as set, then its result.
pub fn open_scanned(
    win: &CodesWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    c: &plenty_codes::Code,
    source: &str,
) {
    let scan = codescanner::history::Scan {
        format: c.format.clone(),
        text: c.text.clone(),
        source: source.into(),
    };
    let before = codescanner::history::seen_before(&st.k.codes(), &c.format, &c.text);
    if st.k.on("codes.scan.autocopy") {
        phone.copy(&w("app_home_name"), &c.text);
    }
    let pg = match act::scanned(&mut st.k, phone, &crate::prefix(phone), &scan) {
        act::Kept1::New(id) | act::Kept1::Again(id, _) => Pg::Code(id),
        act::Kept1::NotKept => Pg::Shown(Box::new(act::unkept(&scan, phone.now()))),
    };
    if before && st.k.on("codes.scan.dup_warn") {
        crate::say(win, &w("cs_seen_before"), false);
    }
    open(win, st, phone, pg);
    if let Content::HaTag(tag) = content::read(&c.format, &c.text) {
        ha_straight_away(win, st, phone, tag);
    }
}

/// Text shared in from another app: one code opens its result; two or more codes, one a line, are listed as several
/// codes in one picture are (`codescanner::history::shared_codes`).
pub fn open_shared(win: &CodesWindow, st: &mut Ui, phone: &dyn AppPhone, text: &str, format: &str) {
    let mut codes: Vec<plenty_codes::Code> = codescanner::history::shared_codes(text)
        .into_iter()
        .map(|t| plenty_codes::Code {
            format: format.to_string(),
            text: t,
        })
        .collect();
    match codes.len() {
        0 => {}
        1 => {
            if let Some(c) = codes.pop() {
                open_scanned(win, st, phone, &c, "share");
            }
        }
        _ => {
            for c in &mut codes {
                c.format = "QR_CODE".into();
            }
            st.found = codes;
            st.found_source = "share".into();
            open(win, st, phone, Pg::Found);
        }
    }
}

/// After a share: the page it opened replaces the one the last share opened (Back goes to where the app was, not
/// through earlier shares), and is noted for the next one. Nothing opened, nothing changes.
pub fn after_share(st: &mut Ui, before: usize) {
    if st.pages.len() <= before {
        return;
    }
    if let Some((i, pg)) = st.share_page.take() {
        if i < before && st.pages.get(i) == Some(&pg) {
            for _ in i..before {
                st.pages.remove(i);
            }
        }
    }
    let top = st.pages.len().saturating_sub(1);
    st.share_page = st.pages.last().cloned().map(|p| (top, p));
}

/// The Home Assistant tag a code's text is, if it is one.
fn ha_tag(text: &str) -> Option<String> {
    match content::read("QR_CODE", text) {
        Content::HaTag(t) => Some(t),
        _ => None,
    }
}

/// "Send straight away" (handover §8): on a phone joined to Plenty Connect, "Sent to Home Assistant" with Undo, and
/// the tag goes 5 seconds later unless Undo is tapped. Not joined, nothing is sent (the result's card says why).
fn ha_straight_away(win: &CodesWindow, st: &mut Ui, phone: &dyn AppPhone, tag: String) {
    if st.k.text("codes.ha.mode") != "send" || crate::joined(phone).is_none() {
        return;
    }
    st.ha_wait = Some((phone.now() + 5_000, tag));
    crate::say(win, &w("cs_ha_sent"), true);
}

/// Sends a Home Assistant tag through Plenty Connect (`POST /api/v1/ha/tag`, the server's `ha-tags`), off the
/// screen's thread, and says how it went (`quiet`: "Sent" was already said). Not joined, nothing is sent.
pub fn send_ha(win: &CodesWindow, phone: &dyn AppPhone, tag: String, quiet: bool) {
    let Some(client) = phone.client().filter(|c| c.is_joined()) else {
        let said = format!("{}. {}", w("cs_ha_needs"), w("cs_ha_join"));
        crate::say(win, &said, false);
        return;
    };
    if !quiet {
        crate::say(win, &w("cs_ha_sending"), false);
    }
    std::thread::spawn(move || {
        let body = serde_json::json!({ "tag": tag });
        let said = match client.call("POST", "/api/v1/ha/tag", Some(&body)) {
            Ok(_) if quiet => None,
            Ok(_) => Some(w("cs_ha_sent")),
            // a server from before Plenty Connect 0.34.0 has no tag call
            Err(e) if e.status == 404 => Some(w("cs_ha_old_server")),
            Err(e) if !e.message.is_empty() => Some(e.message),
            Err(_) => Some(w("cs_ha_failed")),
        };
        if let Some(said) = said {
            crate::later(move |win, _, _| crate::say(win, &said, false));
        }
    });
}

/// What a result says about a Home Assistant tag: who it goes as, or that it needs Plenty Connect. Gives the main
/// button's words (Send to Home Assistant, when joined).
fn ha_items(phone: &dyn AppPhone, items: &mut Vec<PageItem>) -> String {
    match crate::joined(phone) {
        Some((_, name)) => {
            let as_who = if name.is_empty() {
                w("cs_ha_note")
            } else {
                fill("cs_ha_as", &[&name])
            };
            items.push(item(2, "", &as_who, "", ""));
            w("cs_ha_send")
        }
        None => {
            items.push(item(3, "", &w("cs_ha_needs"), &w("cs_ha_join"), ""));
            String::new()
        }
    }
}

/// A tag held to the phone: what's on it.
pub fn open_tag(win: &CodesWindow, st: &mut Ui, phone: &dyn AppPhone, tag: &crate::Tag) {
    if win.get_screen() == 7 && matches!(st.pages.last(), Some(Pg::Write(_))) {
        return;
    }
    let records = plenty_codes::ndef::read(&tag.ndef);
    let texts: Vec<String> = plenty_codes::ndef::as_code_text(&records)
        .into_iter()
        .collect();
    let mut facts = vec![
        (w("cs_tag_kind"), tag.kind.clone()),
        (
            w("cs_tag_used"),
            fill(
                "cs_bytes_used",
                &[&tag.used.to_string(), &tag.size.to_string()],
            ),
        ),
        (
            w("cs_tag_state"),
            w(if tag.writable {
                "cs_can_write"
            } else {
                "cs_locked"
            }),
        ),
    ];
    if texts.is_empty() {
        facts.push((w("cs_on_tag"), w("cs_tag_empty")));
    }
    let ha = texts.iter().find_map(|t| ha_tag(t.as_str()));
    open(win, st, phone, Pg::Tag(facts, texts));
    if let Some(tag) = ha {
        ha_straight_away(win, st, phone, tag);
    }
}

fn code_of(st: &Ui, p: &Pg) -> Option<(Option<String>, Code)> {
    match p {
        Pg::Code(id) | Pg::Why(id) => Some((Some(id.clone()), st.k.code(id)?)),
        Pg::Shown(c) => Some((None, (**c).clone())),
        _ => None,
    }
}

/// Shows the page on top, or the tabs when there's none.
pub fn show(win: &CodesWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let Some(p) = st.pages.last().cloned() else {
        st.beside = false;
        win.set_side_open(false);
        win.set_screen(0);
        crate::refresh(win, st, phone);
        return;
    };
    let mut items: Vec<PageItem> = Vec::new();
    let mut actions: Vec<(String, String)> = Vec::new();
    let mut main = String::new();
    let (title, sub) = match &p {
        Pg::Code(_) | Pg::Shown(_) => {
            let Some((id, c)) = code_of(st, &p) else {
                st.pages.pop();
                return show(win, st, phone);
            };
            main = code_page(st, phone, id.as_deref(), &c, &mut items, &mut actions);
            (
                codescanner::kinds::short_name(&c.content).to_string(),
                String::new(),
            )
        }
        Pg::Why(id) => {
            let c = st.k.code(id).map(|c| c.text).unwrap_or_default();
            let checked = link::check(&c);
            items.push(item(
                3,
                "",
                &w("cs_goes_to"),
                &checked.cleaned,
                &checked.site,
            ));
            for wn in &checked.warnings {
                let (t, l) = codescanner::words::warning(wn, &checked.site);
                items.push(item(3, "", &t, &l, ""));
            }
            if checked.warnings.is_empty() {
                items.push(item(2, "", &w("cs_all_checks_fine"), "", ""));
            }
            items.push(item(2, "", &w("cs_checked_here"), "", ""));
            (w("cs_show_why"), String::new())
        }
        Pg::Found => {
            items.push(item(
                2,
                "",
                &fill("cs_n_found", &[&st.found.len().to_string()]),
                "",
                "",
            ));
            for (i, c) in st.found.iter().enumerate() {
                let (kind, t) = codescanner::kinds::describe(&c.format, &c.text);
                items.push(item(
                    1,
                    &format!("found:{i}"),
                    &format!("{}. {t}", i + 1),
                    codescanner::kinds::short_name(kind),
                    "",
                ));
            }
            main = fill("cs_keep_all", &[&st.found.len().to_string()]);
            let title = if st.found_source == "share" {
                "cs_shared_in"
            } else {
                "cs_scan_picture"
            };
            (w(title), String::new())
        }
        Pg::Folders => {
            let counts = codescanner::history::folder_counts(&st.k.codes());
            for (id, f) in st.k.folders() {
                let n = counts.get(&id).copied().unwrap_or(0);
                items.push(item(
                    1,
                    &format!("folder:{id}"),
                    &f.name,
                    "",
                    &n.to_string(),
                ));
            }
            if items.is_empty() {
                items.push(item(2, "", &w("cs_no_folders"), "", ""));
            }
            main = w("cs_new_folder");
            (w("cs_folders"), String::new())
        }
        Pg::Counts => {
            for (id, c) in st.k.counts() {
                items.push(item(1, &format!("count:{id}"), &c.name, &c.totals(), ""));
            }
            if items.is_empty() {
                items.push(item(2, "", &w("cs_no_counts"), "", ""));
            } else {
                main = w("cs_export_counts");
            }
            (w("cs_count_lists"), String::new())
        }
        Pg::Tag(facts, texts) => {
            for (a, b) in facts {
                items.push(item(1, "", a, "", b));
            }
            if texts.iter().any(|t| ha_tag(t.as_str()).is_some()) {
                main = ha_items(phone, &mut items);
            }
            for (i, t) in texts.iter().enumerate() {
                let (kind, title) = codescanner::kinds::describe("QR_CODE", t);
                items.push(item(
                    1,
                    &format!("tagrec:{i}"),
                    &title,
                    codescanner::kinds::short_name(kind),
                    "",
                ));
            }
            (w("cs_nfc_tag"), String::new())
        }
        Pg::Write(text) => {
            let bytes = ndef_for(text).len();
            items.push(item(
                3,
                "",
                &w("cs_on_the_tag"),
                &fill("cs_n_bytes", &[&bytes.to_string()]),
                text,
            ));
            items.push(item(
                9,
                "lock",
                &w("cs_lock_after"),
                &w("cs_lock_after_line"),
                "",
            ));
            items.push(item(3, "", &w("cs_hold_tag"), &w("cs_hold_tag_line"), ""));
            main = w("cs_write_now");
            (w("cs_write_nfc"), String::new())
        }
    };
    win.set_pg_title(title.into());
    win.set_pg_subtitle(sub.into());
    win.set_pg_actions(strings(actions.iter().map(|(_, l)| l.clone()).collect()));
    win.set_pg_action_ids(strings(actions.into_iter().map(|(i, _)| i).collect()));
    win.set_pg_items(model(items));
    win.set_pg_main(main.into());
    // a code chosen from History on a wide screen stays beside the list (Plenty Core 0.33.0's two columns)
    if st.beside && st.pages.len() == 1 && win.get_screen() == 0 {
        win.set_side_empty(w("cs_side_empty").into());
        win.set_side_open(true);
    } else {
        win.set_screen(7);
    }
}

/// A code's result: the card, what it holds by its kind, its actions. Gives the main button's words.
fn code_page(
    st: &Ui,
    phone: &dyn AppPhone,
    id: Option<&str>,
    c: &Code,
    items: &mut Vec<PageItem>,
    actions: &mut Vec<(String, String)>,
) -> String {
    let d = crate::draw::design_of(&st.k, c.design.as_ref());
    let mut pic = item(
        6,
        "full",
        &c.title,
        &codescanner::kinds::format_and_kind(&c.format, &c.content),
        "",
    );
    if let Some((img, _)) = crate::draw::image(&c.format, &c.text, &d, 512) {
        pic.picture = img;
    }
    items.push(pic);
    let when = if c.times > 1 {
        format!(
            "{} · {}",
            codescanner::words::ago(c.last_seen, phone.now()),
            codescanner::words::times(c.times)
        )
    } else {
        codescanner::words::ago(c.last_seen, phone.now())
    };
    items.push(item(
        3,
        "",
        &w(if c.origin == "made" {
            "cs_made_on"
        } else {
            "cs_scanned_on"
        }),
        &when,
        &c.title,
    ));
    if id.is_some() {
        actions.push((
            "fav".into(),
            w(if c.favourite {
                "cs_unfavourite"
            } else {
                "cs_favourite"
            }),
        ));
    }
    actions.push(("share".into(), w("cs_share")));
    actions.push(("copy".into(), w("cs_copy")));
    actions.push(("menu".into(), w("cs_more")));
    let mut main = String::new();
    match content::read(&c.format, &c.text) {
        Content::Link(l) => {
            let checked = link::check(&l);
            if let Some(first) = checked.warnings.first() {
                let (t, line) = codescanner::words::warning(first, &checked.site);
                let more = checked.warnings.len() - 1;
                let line = if more > 0 {
                    format!("{line} {}", fill("cs_n_more", &[&more.to_string()]))
                } else {
                    line
                };
                items.push(item(7, "why", &t, &line, ""));
            }
            let shown = if st.k.on("codes.links.strip_tracking") {
                &checked.cleaned
            } else {
                &checked.original
            };
            items.push(item(3, "", &w("cs_goes_to"), shown, &checked.site));
            if checked.scheme == "https" {
                items.push(item(2, "", &w("cs_secure"), "", ""));
            }
            if checked.tracking_removed > 0 && st.k.on("codes.links.strip_tracking") {
                items.push(item(
                    1,
                    "original",
                    &fill("cs_tracking_off", &[&checked.tracking_removed.to_string()]),
                    &w("cs_show_original"),
                    "",
                ));
            }
            items.push(item(2, "", &w("cs_checked_here"), "", ""));
            main = w(if checked.safe() {
                "cs_open"
            } else {
                "cs_open_anyway"
            });
        }
        Content::Wifi(wf) => {
            items.push(item(1, "", &w("cs_network"), "", &wf.ssid));
            items.push(item(
                1,
                "",
                &w("cs_security"),
                "",
                if wf.security.is_empty() {
                    "None"
                } else {
                    &wf.security
                },
            ));
            if !wf.password.is_empty() {
                items.push(item(
                    1,
                    "copy_password",
                    &w("cs_password"),
                    &w("cs_tap_copy"),
                    "••••••••",
                ));
            }
            items.push(item(2, "", &w("cs_wifi_note"), "", ""));
            main = w("cs_connect");
        }
        Content::Contact(ct) => {
            items.push(item(1, "", &w("cs_name"), "", &ct.name));
            for p in &ct.phones {
                items.push(item(1, &format!("tel:{p}"), &w("cs_phone"), "", p));
            }
            for e in &ct.emails {
                items.push(item(1, &format!("mailto:{e}"), &w("cs_email"), "", e));
            }
            if !ct.work.is_empty() {
                items.push(item(1, "", &w("cs_work"), "", &ct.work));
            }
            if !ct.address.is_empty() {
                items.push(item(1, "", &w("cs_address"), "", &ct.address));
            }
            main = w("cs_add_contact");
        }
        Content::Event(e) => {
            items.push(item(1, "", &w("cs_event"), "", &e.title));
            if let Some(s) = e.start {
                items.push(item(1, "", &w("cs_when"), "", &when_words(&s)));
            }
            if !e.place.is_empty() {
                items.push(item(1, "", &w("cs_where"), "", &e.place));
            }
            main = w("cs_add_event");
        }
        Content::Email(e) => {
            items.push(item(1, "", &w("cs_to"), "", &e.to));
            items.push(item(1, "", &w("cs_subject"), "", &e.subject));
            main = w("cs_send_email");
        }
        Content::Sms(s) => {
            items.push(item(1, "", &w("cs_to"), "", &s.number));
            items.push(item(2, "", &s.body, "", ""));
            main = w("cs_send_message");
        }
        Content::Phone(n) => {
            items.push(item(1, "", &w("cs_phone"), "", &n));
            main = w("cs_call");
        }
        Content::Place(p) => {
            items.push(item(
                1,
                "",
                &w("cs_place"),
                "",
                &format!("{:.5}, {:.5}", p.lat, p.lon),
            ));
            main = w("cs_open_map");
        }
        Content::Product(n) | Content::Isbn(n) => {
            items.push(item(1, "", &w("cs_number"), "", &n));
            if let Some(p) = plenty_codes::gs1::prefix(&n) {
                let used_for = codescanner::words::prefix_use(p.used_for);
                // a book's or a magazine's prefix (978, 979, 977) says what it is, not a country
                if p.place.is_empty() {
                    items.push(item(1, "", &w("cs_used_for"), "", used_for));
                } else {
                    items.push(item(1, "", &w("cs_registered"), used_for, p.place));
                }
            }
            for s in codescanner::lookups::to_ask(&c.content, |k| st.k.on(k)) {
                let key = format!("{}:{n}", s.key());
                match st.k.cached(&key, phone.now()) {
                    Some(body) => match codescanner::lookups::read(s, &n, &body) {
                        codescanner::lookups::Answer::Found(info) => {
                            items.push(item(
                                3,
                                "",
                                &fill("cs_from", &[s.name()]),
                                &info.by,
                                &info.name,
                            ));
                            for (a, b) in info.rows {
                                items.push(item(1, "", &a, "", &b));
                            }
                        }
                        codescanner::lookups::Answer::NotFound => {
                            items.push(item(2, "", &fill("cs_not_in", &[s.name()]), "", ""));
                        }
                    },
                    None => items.push(item(
                        8,
                        &format!("lookup:{}", s.key()),
                        &fill("cs_look_up", &[s.name()]),
                        "",
                        "",
                    )),
                }
            }
            if codescanner::lookups::to_ask(&c.content, |_| true)
                .iter()
                .all(|s| !st.k.on(s.key()))
            {
                items.push(item(2, "", &w("cs_lookups_off"), "", ""));
            }
            main = w("cs_search");
        }
        Content::Gs1(els) | Content::DigitalLink(_, els) => {
            let year = jiff::Timestamp::from_millisecond(phone.now())
                .map(|t| i32::from(t.to_zoned(codescanner_logic::phone::tz(phone)).year()))
                .unwrap_or(2026);
            for e in &els {
                let value = match e.date(year) {
                    Some(d) => format!("{}-{:02}-{:02}", d.year, d.month, d.day),
                    None => e.value.clone(),
                };
                items.push(item(1, "", &meaning(&e.meaning, &e.ai), "", &value));
            }
            items.push(item(2, "", &w("cs_gs1_note"), "", ""));
            main = w("cs_search");
        }
        Content::HaTag(t) => {
            items.push(item(1, "", &w("cs_ha_tag"), "", &t));
            main.push_str(&ha_items(phone, items));
        }
        Content::Text(t) => {
            items.push(item(3, "", &w("cs_text"), "", &t));
            main = w("cs_search");
        }
    }
    main
}

fn when_words(s: &content::When) -> String {
    let d = jiff::civil::Date::new(s.year as i16, s.month as i8, s.day as i8)
        .map(codescanner::words::date)
        .unwrap_or_default();
    if s.all_day {
        d
    } else {
        format!("{d}, {}:{:02}", s.hour, s.minute)
    }
}

fn meaning(m: &plenty_codes::gs1::Meaning, ai: &str) -> String {
    use plenty_codes::gs1::Meaning::*;
    match m {
        Gtin => w("cs_ai_gtin"),
        Batch => w("cs_ai_batch"),
        Serial => w("cs_ai_serial"),
        UseBy | UseByTime => w("cs_ai_use_by"),
        BestBefore => w("cs_ai_best_before"),
        MadeOn => w("cs_ai_made_on"),
        MadeIn => w("cs_ai_made_in"),
        Count => w("cs_ai_count"),
        _ => fill("cs_ai_other", &[ai]),
    }
}

/// The NDEF message for a code's text: a link, Wi-Fi, a contact, or words.
pub fn ndef_for(text: &str) -> Vec<u8> {
    use plenty_codes::ndef;
    let rec = match content::read("QR_CODE", text) {
        Content::Link(l) => ndef::uri(&l),
        Content::HaTag(_) => ndef::uri(text),
        Content::Wifi(wf) => ndef::wifi(&wf),
        Content::Contact(c) => ndef::vcard(&content::make_vcard(&c)),
        _ => ndef::text(text, "en"),
    };
    ndef::write(&[rec])
}

fn current(st: &Ui) -> Option<(Option<String>, Code)> {
    st.pages.last().and_then(|p| code_of(st, p))
}

/// A tap on a page.
pub fn tapped(win: &CodesWindow, st: &mut Ui, phone: &dyn AppPhone, id: &str) {
    let code = current(st);
    match id {
        "full" => {
            if let Some((Some(cid), _)) = &code {
                full(win, st, phone, &cid.clone());
            }
        }
        "fav" => {
            if let Some((Some(cid), _)) = &code {
                act::change_code(&mut st.k, phone, cid, |c| c.favourite = !c.favourite);
                show(win, st, phone);
            }
        }
        "share" => {
            if let Some((_, c)) = code {
                if let Some(note) = codescanner::wifi::share_note(&c.format, &c.text) {
                    ask(win, st, "share_wifi", note);
                } else {
                    share(win, st, phone, &c);
                }
            }
        }
        "copy" => {
            if let Some((_, c)) = code {
                phone.copy(&c.title, &c.text);
                crate::say(win, &w("cs_copied"), false);
            }
        }
        "copy_password" => {
            if let Some((_, c)) = code {
                if let Content::Wifi(wf) = content::read(&c.format, &c.text) {
                    phone.copy(&w("cs_password"), &wf.password);
                    crate::say(win, &w("cs_copied"), false);
                }
            }
        }
        "menu" => {
            let mut opts = vec![
                w("cs_show_full"),
                w("cs_edit_copy"),
                w("cs_move"),
                w("cs_phone_only"),
                w("cs_write_nfc"),
                w("cs_raw"),
                w("cs_move_to_bin"),
            ];
            if code.as_ref().is_some_and(|(i, _)| i.is_none()) {
                opts.truncate(2);
            }
            crate::choose(win, st, "code_menu", &w("cs_more"), opts, 0);
        }
        "why" => {
            if let Some((Some(cid), _)) = code {
                st.pages.push(Pg::Why(cid));
                show(win, st, phone);
            }
        }
        "original" => {
            if let Some((_, c)) = code {
                crate::ask(win, st, "raw", &w("cs_raw"), &c.text, &w("ok"), false);
                win.set_ask_no(slint::SharedString::new());
            }
        }
        "lock" => {}
        other => {
            if let Some(n) = other.strip_prefix("found:") {
                let c = n
                    .parse::<usize>()
                    .ok()
                    .and_then(|i| st.found.get(i).cloned());
                if let Some(c) = c {
                    let source = st.found_source.clone();
                    open_scanned(win, st, phone, &c, &source);
                }
            } else if let Some(fid) = other.strip_prefix("folder:") {
                let names = vec![w("cs_rename"), w("cs_move_to_bin")];
                crate::choose(
                    win,
                    st,
                    &format!("folder_menu:{fid}"),
                    &w("cs_folder"),
                    names,
                    0,
                );
            } else if let Some(cid) = other.strip_prefix("count:") {
                if let Some(c) = st.k.counts().into_iter().find(|(i, _)| i == cid) {
                    let _ = phone.share_files(&[(
                        format!("{}.csv", c.1.name),
                        "text/csv".into(),
                        c.1.csv().into_bytes(),
                    )]);
                }
            } else if let Some(i) = other.strip_prefix("tagrec:") {
                let text = match st.pages.last() {
                    Some(Pg::Tag(_, texts)) => {
                        i.parse::<usize>().ok().and_then(|i| texts.get(i).cloned())
                    }
                    _ => None,
                };
                if let Some(t) = text {
                    let c = plenty_codes::Code {
                        format: "QR_CODE".into(),
                        text: t,
                    };
                    open_scanned(win, st, phone, &c, "nfc");
                }
            } else if let Some(key) = other.strip_prefix("lookup:") {
                lookup(win, st, phone, key);
            } else if other.starts_with("tel:") || other.starts_with("mailto:") {
                phone.open_link(other);
            }
        }
    }
}

/// A switch on a page (Write an NFC tag's lock).
pub fn toggled(_win: &CodesWindow, st: &mut Ui, _phone: &dyn AppPhone, id: &str, on: bool) {
    if id == "lock" {
        st.scan.paused = on;
    }
}

fn ask(win: &CodesWindow, st: &mut Ui, what: &str, text: &str) {
    crate::ask(win, st, what, &w("cs_share"), text, &w("cs_share"), false);
}

fn share(win: &CodesWindow, st: &Ui, phone: &dyn AppPhone, c: &Code) {
    let d = crate::draw::design_of(&st.k, c.design.as_ref());
    let kind = st.k.text("codes.save.kind");
    let px = st.k.setting("codes.save.size").as_u64().unwrap_or(1024) as u32;
    match crate::draw::file(&c.format, &c.text, &d, &kind, px, &c.title) {
        Some(f) => {
            if phone.share_files(&[f]).is_err() {
                phone.share_text(&c.title, &c.text);
            }
        }
        None => phone.share_text(&c.title, &c.text),
    }
    let _ = win;
}

/// Asks a lookup service (only the number goes), keeps its answer 30 days on this phone, then shows it.
fn lookup(win: &CodesWindow, st: &mut Ui, phone: &dyn AppPhone, key: &str) {
    let Some((_, c)) = current(st) else { return };
    let Some(s) = codescanner::lookups::ALL
        .into_iter()
        .find(|s| s.key() == key)
    else {
        return;
    };
    let number = c.text.clone();
    let Some(url) = s.address(&number) else {
        return;
    };
    crate::say(win, &fill("cs_asking", &[s.name()]), false);
    let agent = codescanner::lookups::user_agent(codescanner_logic::VERSION);
    let body = phone.fetch(&url, &agent);
    match body {
        Ok(b) => {
            st.k.cache(&format!("{}:{number}", s.key()), &b, phone.now());
            show(win, st, phone);
        }
        Err(e) => crate::say(win, &e, false),
    }
}

/// The page's main button.
pub fn main_tapped(win: &CodesWindow, st: &mut Ui, phone: &dyn AppPhone) {
    match st.pages.last().cloned() {
        Some(Pg::Found) => {
            let all = std::mem::take(&mut st.found);
            for c in &all {
                let scan = codescanner::history::Scan {
                    format: c.format.clone(),
                    text: c.text.clone(),
                    source: st.found_source.clone(),
                };
                act::scanned(&mut st.k, phone, &crate::prefix(phone), &scan);
            }
            st.pages.pop();
            crate::say(win, &fill("cs_kept_n", &[&all.len().to_string()]), false);
            show(win, st, phone);
        }
        Some(Pg::Folders) => crate::type_line(
            win,
            st,
            "new_folder",
            &w("cs_new_folder"),
            &w("cs_name"),
            "",
        ),
        Some(Pg::Counts) => {
            let files: Vec<(String, String, Vec<u8>)> = codescanner_logic::data::counts_csv(&st.k)
                .into_iter()
                .map(|(n, t)| (n, "text/csv".into(), t.into_bytes()))
                .collect();
            let _ = phone.share_files(&files);
        }
        Some(Pg::Tag(_, texts)) => {
            if let Some(tag) = texts.iter().find_map(|t| ha_tag(t.as_str())) {
                send_ha(win, phone, tag, false);
            }
        }
        Some(Pg::Write(text)) => {
            phone.nfc_write(&ndef_for(&text), st.scan.paused);
            st.nfc_waiting = true;
            crate::say(win, &w("cs_hold_tag"), false);
        }
        Some(_) => {
            if let Some((_, c)) = current(st) {
                act_on(win, st, phone, &c);
            }
        }
        None => {}
    }
}

fn act_on(win: &CodesWindow, st: &mut Ui, phone: &dyn AppPhone, c: &Code) {
    match content::read(&c.format, &c.text) {
        Content::Link(l) => {
            let checked = link::check(&l);
            let go = if st.k.on("codes.links.strip_tracking") {
                checked.cleaned
            } else {
                checked.original
            };
            phone.open_link(&go);
        }
        Content::Wifi(wf) => {
            if !phone.add_wifi(&wf.ssid, &wf.password, &wf.security, wf.hidden) {
                phone.copy(&w("cs_password"), &wf.password);
                phone.open_system("wifi");
                crate::say(win, &w("cs_password_copied"), false);
            }
        }
        Content::Contact(ct) => {
            let _ = phone.add_contact(
                &ct.name,
                ct.phones.first().map(String::as_str).unwrap_or(""),
                ct.emails.first().map(String::as_str).unwrap_or(""),
                &ct.work,
                &ct.address,
            );
        }
        Content::Event(e) => {
            let ms = |x: Option<content::When>| {
                x.and_then(|v| {
                    let d = jiff::civil::date(v.year as i16, v.month as i8, v.day as i8).at(
                        v.hour as i8,
                        v.minute as i8,
                        0,
                        0,
                    );
                    d.to_zoned(codescanner_logic::phone::tz(phone))
                        .ok()
                        .map(|z| z.timestamp().as_millisecond())
                })
                .unwrap_or(0)
            };
            let all_day = e.start.is_some_and(|s| s.all_day);
            let _ = phone.add_event(
                &e.title,
                ms(e.start),
                ms(e.end),
                all_day,
                &e.place,
                &e.notes,
            );
        }
        Content::Email(e) => phone.open_link(&format!(
            "mailto:{}?subject={}&body={}",
            e.to,
            content::pct_encode(&e.subject),
            content::pct_encode(&e.body)
        )),
        Content::Sms(s) => phone.open_link(&format!(
            "smsto:{}?body={}",
            s.number,
            content::pct_encode(&s.body)
        )),
        Content::Phone(n) => phone.open_link(&format!("tel:{n}")),
        Content::Place(p) => phone.open_link(&format!("geo:{},{}", p.lat, p.lon)),
        Content::HaTag(t) => send_ha(win, phone, t, false),
        _ => {
            let names: Vec<String> = st.k.sites().into_iter().map(|(_, s)| s.name).collect();
            crate::choose(win, st, "search", &w("cs_search"), names, 0);
        }
    }
}

/// Back from a page.
pub fn back(win: &CodesWindow, st: &mut Ui, phone: &dyn AppPhone) {
    if matches!(st.pages.last(), Some(Pg::Write(_))) {
        phone.nfc_cancel();
        st.nfc_waiting = false;
    }
    st.pages.pop();
    show(win, st, phone);
}

/// A choice made in a menu (dialog 1) for `what`.
pub fn chose(win: &CodesWindow, st: &mut Ui, phone: &dyn AppPhone, what: &str, i: usize) {
    if crate::tabs::chose(win, st, phone, what, i) || crate::forms::chose(win, st, phone, what, i) {
        return;
    }
    let code = current(st);
    match what {
        "search" => {
            if let (Some((_, c)), Some((_, s))) = (code, st.k.sites().get(i).cloned()) {
                phone.open_link(&codescanner::sites::address(&s.template, &c.text));
            }
        }
        "code_menu" => {
            let Some((id, c)) = code else { return };
            match (i, id) {
                (0, Some(cid)) => full(win, st, phone, &cid),
                (0, None) => crate::say(win, &w("cs_keep_first"), false),
                (1, _) => crate::forms::edit_copy(win, st, phone, &c),
                (2, Some(cid)) => {
                    st.hist.selected = vec![cid];
                    crate::tabs::move_to_folder(win, st, phone);
                }
                (3, Some(cid)) => {
                    act::phone_only(&mut st.k, phone, &cid, !c.phone_only);
                    crate::say(
                        win,
                        &w(if c.phone_only {
                            "cs_may_sync"
                        } else {
                            "cs_stays_here"
                        }),
                        false,
                    );
                }
                (4, _) => {
                    st.pages.push(Pg::Write(c.text.clone()));
                    show(win, st, phone);
                }
                // the whole text in a dialog (a short message cut it off: the phone check of 18 Dec)
                (5, _) => {
                    crate::ask(win, st, "raw", &w("cs_raw"), &c.text, &w("ok"), false);
                    win.set_ask_no(slint::SharedString::new());
                }
                (6, Some(cid)) => {
                    st.pages.pop();
                    crate::tabs::to_bin(win, st, phone, vec![cid]);
                    show(win, st, phone);
                }
                _ => {}
            }
        }
        _ => {}
    }
}

/// The answer to a question (dialog 9) for `what`.
pub fn asked(win: &CodesWindow, st: &mut Ui, phone: &dyn AppPhone, what: &str, yes: bool) {
    if what == "share_wifi" && yes {
        if let Some((_, c)) = current(st) {
            share(win, st, phone, &c);
        }
    } else if let Some(sid) = what.strip_prefix("style_bin:") {
        if yes {
            act::to_bin(&mut st.k, phone, &[sid.to_string()]);
            crate::show_settings(win, st, phone);
        }
    } else if what.starts_with("leave_") {
        if yes {
            crate::more::leave(win, phone, what == "leave_all");
        }
    } else {
        crate::forms::asked(win, st, phone, what, yes);
    }
}

/// Show full screen (§5.12): the code large on white, brightness up, the screen on, and screenshots allowed (C1).
pub fn full(win: &CodesWindow, st: &mut Ui, phone: &dyn AppPhone, id: &str) {
    let Some(c) = st.k.code(id) else { return };
    let d = crate::draw::design_of(&st.k, c.design.as_ref());
    show_full(win, st, phone, &c.format, &c.text, &c.title, &d.caption);
    let _ = d;
}

/// Shows any code full screen.
pub fn show_full(
    win: &CodesWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    format: &str,
    text: &str,
    name: &str,
    caption: &str,
) {
    crate::scan::close(win, st, phone);
    let d = plenty_codes::draw::Design::default();
    if let Some((img, _)) = crate::draw::image(format, text, &d, 1024) {
        win.set_full_picture(img);
    }
    win.set_full_name(name.into());
    win.set_full_caption(caption.into());
    st.full_from = win.get_screen();
    phone.brightness(Some(1.0));
    phone.keep_on(true);
    phone.allow_screenshots(true);
    win.set_screen(9);
}

/// Show full screen closed: everything as it was.
pub fn full_closed(win: &CodesWindow, st: &mut Ui, phone: &dyn AppPhone) {
    phone.brightness(None);
    phone.keep_on(false);
    phone.allow_screenshots(false);
    win.set_screen(st.full_from);
    if st.full_from == 0 {
        crate::refresh(win, st, phone);
    }
    let _ = SharedString::new();
}
