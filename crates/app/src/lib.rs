//! Plenty Code Scanner in Rust (design handover 1.0.0): the screens wired to the app logic (`codescanner-logic`), the
//! engine (`codescanner`) and Plenty Core's pieces. The phone is reached only through [`AppPhone`] (the shell on
//! Android).

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use codescanner_logic::keep::Kept;
use codescanner_logic::phone::{jobs, Phone};
use codescanner_logic::{pages, w, ACCENT, BAR};
use plenty_ui::settings::{ids, Page, Value};
use plenty_ui::shared::{Ctx, Nav, Shared, Tapped};
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};

// Slint's generated code isn't held to the app's lints
#[allow(
    clippy::all,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic,
    missing_docs
)]
mod ui {
    slint::include_modules!();
}
pub use ui::*;

plenty_ui::slint_glue!(CodesWindow, app_icon);
plenty_ui::colour_glue!(CodesWindow, 11);
plenty_ui::lock_glue!(CodesWindow);
plenty_ui::join_glue!(CodesWindow);

#[cfg(target_os = "android")]
mod android;
mod draw;
mod forms;
mod more;
mod result;
mod scan;
mod tabs;

/// Codes' own icons (`ui/icons`, handover §12.1 item 9).
fn app_icon(name: &str) -> Option<&'static [u8]> {
    Some(match name {
        "batch-make" => include_bytes!("../ui/icons/batch-make.svg"),
        "check-barcode" => include_bytes!("../ui/icons/check-barcode.svg"),
        "count" => include_bytes!("../ui/icons/count.svg"),
        "design-code" => include_bytes!("../ui/icons/design-code.svg"),
        "keep-scanning" => include_bytes!("../ui/icons/keep-scanning.svg"),
        "label-sheet" => include_bytes!("../ui/icons/label-sheet.svg"),
        "link-check" => include_bytes!("../ui/icons/link-check.svg"),
        "make-code" => include_bytes!("../ui/icons/make-code.svg"),
        "my-card" => include_bytes!("../ui/icons/my-card.svg"),
        "nfc" => include_bytes!("../ui/icons/nfc.svg"),
        "scan-picture" => include_bytes!("../ui/icons/scan-picture.svg"),
        "show-full-screen" => include_bytes!("../ui/icons/show-full-screen.svg"),
        _ => return None,
    })
}

/// An icon by name: Codes' own, else Plenty Core's.
pub(crate) fn icon(name: &str) -> slint::Image {
    app_icon(name)
        .or_else(|| plenty_ui::icons::svg(name))
        .or_else(|| plenty_ui::icons::svg("scan"))
        .and_then(|b| slint::Image::load_from_svg_data(b).ok())
        .unwrap_or_default()
}

/// The app's own icon, for the Settings header card.
const APP_ICON: &[u8] = include_bytes!("../ui/logo.svg");

/// A picture's pixels: width, height, ARGB.
pub type Pixels = (u32, u32, Vec<u32>);
/// What hears a picked picture's pixels.
pub type PixelsThen = Box<dyn FnOnce(Option<Pixels>) + Send>;

/// An NFC tag held to the phone, as the shell read it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Tag {
    /// "NTAG215"…
    pub kind: String,
    /// Bytes it holds.
    pub size: u32,
    /// Bytes used.
    pub used: u32,
    /// It can be written.
    pub writable: bool,
    /// Its NDEF message.
    pub ndef: Vec<u8>,
}

/// What the screens need from the phone besides what the logic needs (the shell on Android).
pub trait AppPhone: Phone {
    /// Opens a link (a scanned link, Help, `tel:`, `mailto:`, `geo:`…).
    fn open_link(&self, _url: &str) {}
    /// One of Android's own settings pages (`app`, `nfc`, `wifi`).
    fn open_system(&self, _page: &str) {}
    /// Hide from screenshots.
    fn secure_screen(&self, _on: bool) {}
    /// Screenshots allowed while Show full screen or My card shows (answer C1), whatever Hide from screenshots says.
    fn allow_screenshots(&self, _on: bool) {}
    /// Asks for a permission (`camera`).
    fn ask(&self, _permission: &str) {}
    /// The camera may be used.
    fn camera_allowed(&self) -> bool {
        false
    }
    /// Opens the camera's live picture behind the window (front or back), with small grey frames for codes.
    fn cam_open(&self, _front: bool) {}
    /// Closes the camera.
    fn cam_close(&self) {}
    /// The newest grey frame, upright: (width, height, luma).
    fn cam_frame(&self) -> Option<(usize, usize, Vec<u8>)> {
        None
    }
    /// The torch.
    fn torch(&self, _on: bool) {}
    /// Zoom (1, 2, 4…).
    fn zoom(&self, _ratio: f32) {}
    /// A beep.
    fn beep(&self) {}
    /// A short buzz.
    fn buzz(&self) {}
    /// Copies words.
    fn copy(&self, _label: &str, _text: &str) {}
    /// What's on the clipboard.
    fn paste(&self) -> Option<String> {
        None
    }
    /// Android's share sheet with words.
    fn share_text(&self, _title: &str, _text: &str) {}
    /// Android's share sheet with files: (name, type, bytes) each.
    fn share_files(&self, _files: &[(String, String, Vec<u8>)]) -> Result<(), String> {
        Err(w("plenty_move_failed"))
    }
    /// Saves a file where the person chooses (Android's "create a document" picker): whether it was written.
    fn save_file(
        &self,
        _name: &str,
        _mime: &str,
        _bytes: Vec<u8>,
        then: Box<dyn FnOnce(bool) + Send>,
    ) {
        then(false);
    }
    /// This phone's address on the Wi-Fi and the app's package, for Send to a device nearby; None off the Wi-Fi.
    fn nearby(&self) -> Option<(String, String)> {
        None
    }
    /// Opens one file the person picks (by type): its bytes.
    fn pick_file(&self, _mime: &str, then: Box<dyn FnOnce(Option<Vec<u8>>) + Send>) {
        then(None);
    }
    /// One picture through Android's photo picker: its pixels (width, height, ARGB).
    fn pick_picture(&self, then: crate::PixelsThen) {
        then(None);
    }
    /// A PDF's first page as pixels (width, height, ARGB).
    fn pick_pdf_page(&self, then: crate::PixelsThen) {
        then(None);
    }
    /// A picture or PDF page handed in by another app (Share): its pixels, once.
    fn handed_picture(&self) -> Option<(u32, u32, Vec<u32>)> {
        None
    }
    /// Words handed in by another app (Share), once.
    fn handed_text(&self) -> Option<String> {
        None
    }
    /// Debug builds only: the code kind a shared text pretends to come from (a made-up barcode for testing, no
    /// camera needed); None in release builds.
    fn handed_format(&self) -> Option<String> {
        None
    }
    /// The phone has NFC.
    fn has_nfc(&self) -> bool {
        false
    }
    /// NFC is switched on.
    fn nfc_on(&self) -> bool {
        false
    }
    /// Reads tags held to the phone while the app is open (or stops).
    fn nfc_reading(&self, _on: bool) {}
    /// A tag held to the phone, once.
    fn nfc_tag(&self) -> Option<Tag> {
        None
    }
    /// The tag the app was opened with (a link tapped with Codes closed): its NDEF message.
    fn nfc_opened_with(&self) -> Option<Vec<u8>> {
        None
    }
    /// Writes an NDEF message to the next tag held to the phone (locking it after, when asked).
    fn nfc_write(&self, _ndef: &[u8], _lock: bool) {}
    /// How writing went: (0 waiting, 1 written, 2 failed; the words).
    fn nfc_outcome(&self) -> (i32, String) {
        (2, String::new())
    }
    /// Stops waiting for a tag to write.
    fn nfc_cancel(&self) {}
    /// Adds a Wi-Fi network through Android's own question (copies the password and opens Wi-Fi settings on older
    /// phones): true when Android was asked.
    fn add_wifi(&self, _ssid: &str, _password: &str, _security: &str, _hidden: bool) -> bool {
        false
    }
    /// Android's new-contact screen, filled in.
    fn add_contact(
        &self,
        _name: &str,
        _mobile: &str,
        _email: &str,
        _work: &str,
        _address: &str,
    ) -> bool {
        false
    }
    /// Android's new-event screen, filled in (ms since 1970).
    fn add_event(
        &self,
        _title: &str,
        _start: i64,
        _end: i64,
        _all_day: bool,
        _place: &str,
        _notes: &str,
    ) -> bool {
        false
    }
    /// Fetches an https address with a User-Agent: its body (off the screen's thread).
    fn fetch(&self, _url: &str, _agent: &str) -> Result<String, String> {
        Err(w("cs_offline"))
    }
    /// Keeps the screen on.
    fn keep_on(&self, _on: bool) {}
    /// The app window's brightness (None: the phone's own).
    fn brightness(&self, _level: Option<f32>) {}
    /// The phone's own dark mode is on.
    fn phone_dark(&self) -> bool {
        true
    }
    /// The phone's region.
    fn country(&self) -> String {
        "AU".into()
    }
    /// Plenty Connect's client, when the shell has one.
    fn client(&self) -> Option<Arc<plenty_sync::Client>> {
        None
    }
    /// This phone's name (for joining).
    fn device_name(&self) -> String {
        "Phone".into()
    }
    /// Writes a backup into the folder the person picked (its address).
    fn backup_to_folder(&self, _k: &Kept, _tree: &str) -> Result<(), String> {
        Ok(())
    }
    /// Android's fingerprint prompt for App lock.
    fn ask_fingerprint(&self, then: Box<dyn FnOnce(bool) + Send>) {
        then(false);
    }
    /// Asks the home screen to place a widget (`favourite`, `scan`).
    fn add_widget(&self, _which: &str) -> bool {
        false
    }
    /// Where the app was opened (a widget, the tile, a shortcut), once.
    /// The join link the app was opened with (`plentyconnect://join?…`), if any.
    fn join_link_opened(&self) -> Option<String> {
        None
    }
    /// Plenty Core's join flow's phone side (the shell's `ShellJoin`, with Code Scanner's own join).
    fn join_host(&self) -> Option<Rc<dyn plenty_ui::join_start::Host>> {
        None
    }
    /// Send feedback's details: (Android's version, its API level, the phone's maker and model).
    fn about_phone(&self) -> (String, i32, String) {
        ("?".into(), 0, String::new())
    }
    /// The privacy round's settings applied; a proxy's problem.
    fn privacy_apply(&self, _shared: &Shared) -> Option<String> {
        None
    }
    /// What Privacy and security and About show of the privacy round.
    fn privacy(&self, _now: i64) -> plenty_ui::privacy::Privacy {
        plenty_ui::privacy::Privacy::default()
    }
    /// What this app sent's Clear this list.
    fn clear_sent(&self) {}
    fn opened_at(&self) -> Option<String> {
        None
    }
    /// Other ways to sync's state, for its pages.
    fn other_sync_status(&self) -> Option<plenty_ui::settings::OtherSync> {
        None
    }
    /// Pairs with another phone: shows a code (`scanned` None) or uses a scanned one; `check` asks the person to
    /// check the six digits; `then` hears the other phone's name, or the problem in words ("" when stopped).
    fn pair(
        &self,
        _scanned: Option<String>,
        _show: Box<dyn Fn(String) + Send + Sync>,
        _check: Box<dyn Fn(String, String) -> bool + Send + Sync>,
        _stop: std::sync::Arc<std::sync::atomic::AtomicBool>,
        then: Box<dyn FnOnce(Result<String, String>) + Send>,
    ) {
        then(Err(w("plenty_sync_no_wifi")));
    }
    /// A sync with the paired phones now; `then` hears the problem in words, if any.
    fn other_sync(&self, _manual: bool, then: Box<dyn FnOnce(Option<String>) + Send>) {
        then(None);
    }
    /// Scans a QR code with the shell's scanner (pairing): its text.
    fn scan_code(&self, _prompt: &str, then: Box<dyn FnOnce(Option<String>) + Send>) {
        then(None);
    }
    /// Unpairs the paired phone at `row`.
    fn unpair(&self, _row: usize) {}
    /// Picks a folder (kept across restarts): its address.
    fn pick_folder(&self, then: Box<dyn FnOnce(Option<String>) + Send>) {
        then(None);
    }
}

thread_local! {
    /// The window, for answers that come back later on the screen's thread.
    static WINDOW: RefCell<Option<slint::Weak<CodesWindow>>> = const { RefCell::new(None) };
    /// The state and the phone, for answers that come back later on the screen's thread (a picked file).
    static STATE: RefCell<Option<(St, Rc<dyn AppPhone>)>> = const { RefCell::new(None) };
}

/// The window, while the app is open.
pub(crate) fn window() -> Option<CodesWindow> {
    WINDOW.with(|w| w.borrow().as_ref().and_then(|w| w.upgrade()))
}

/// Runs `f` with the state and the phone (on the screen's thread), unless something else has the state.
pub(crate) fn with_state(f: impl FnOnce(&mut Ui, &dyn AppPhone)) {
    let got = STATE.with(|s| s.borrow().as_ref().map(|(st, p)| (st.clone(), p.clone())));
    if let Some((st, phone)) = got {
        if let Ok(mut s) = st.try_borrow_mut() {
            f(&mut s, phone.as_ref());
        }
    }
}

/// Later on the screen's thread, with the window and the state.
pub(crate) fn later(f: impl FnOnce(&CodesWindow, &mut Ui, &dyn AppPhone) + Send + 'static) {
    let _ = slint::invoke_from_event_loop(move || {
        let Some(win) = window() else { return };
        with_state(|st, phone| f(&win, st, phone));
    });
}

/// The person on this phone as Plenty Connect knows them: (person id, name).
pub(crate) fn joined(phone: &dyn AppPhone) -> Option<(String, String)> {
    let c = phone.client().filter(|c| c.is_joined())?;
    Some((c.person_id()?, c.person_name().unwrap_or_default()))
}

/// The start of every id this phone makes (the server's device prefix once joined).
pub(crate) fn prefix(phone: &dyn AppPhone) -> String {
    phone.client().and_then(|c| c.prefix()).unwrap_or_default()
}

/// Everything the screens keep while the app is open.
pub struct Ui {
    pub(crate) k: Kept,
    pub(crate) nav: Nav,
    pub(crate) shared: Shared,
    /// The last change, for Undo: ids put in the bin.
    pub(crate) undo: Vec<String>,
    /// Scanning.
    pub(crate) scan: scan::Scanning,
    /// History's filter, sort and selection.
    pub(crate) hist: tabs::History,
    /// The pages open (a result, folders…), newest last.
    pub(crate) pages: Vec<result::Pg>,
    /// The form open.
    pub(crate) form: Option<forms::Form>,
    /// The form was opened from Settings (My card, a search site), so leaving it goes back there.
    pub(crate) form_from_settings: bool,
    /// What a choice (dialog 1), a line to type (8) or a question (9) is for.
    pub(crate) asking: String,
    /// The join link last opened with, so it opens Join Plenty Connect once.
    pub(crate) join_link_seen: String,
    /// A code shows beside History's list (a wide screen).
    pub(crate) beside: bool,
    /// The codes found in a picture.
    pub(crate) found: Vec<plenty_codes::Code>,
    /// The private folder is open (App lock passed) until the app goes.
    pub(crate) private_open: bool,
    /// Show full screen came from this screen.
    pub(crate) full_from: i32,
    /// Pairing.
    pub(crate) pairing: more::Pairing,
    /// Write was tapped and a tag is being waited for (the outcome means nothing before that).
    pub(crate) nfc_waiting: bool,
    /// Where the codes in `found` came from (`picture`, `share`).
    pub(crate) found_source: String,
    /// The page the last share opened and where it sits, so the next share replaces it.
    pub(crate) share_page: Option<(usize, result::Pg)>,
    /// A Home Assistant tag to send when Undo's time is up ("Send straight away"): when, and the tag.
    pub(crate) ha_wait: Option<(i64, String)>,
}

impl Ui {
    pub(crate) fn ctx(&self, phone: &dyn AppPhone) -> Ctx {
        Ctx {
            app: pages::app(),
            bar: BAR,
            accent: ACCENT,
            phone_country: phone.country(),
            phone_first_day: None,
            today: {
                let z = jiff::Timestamp::from_millisecond(phone.now())
                    .map(|t| t.to_zoned(codescanner_logic::phone::tz(phone)).date())
                    .unwrap_or_default();
                (i32::from(z.year()), z.month() as u32, z.day() as u32)
            },
            licence: "GPL-3.0".into(),
            credits: pages::credits(),
            internet: true,
            your_data: more::your_data(),
            lock: {
                let l = self.lock();
                (l.on, l.after_ms)
            },
            online: pages::privacy_rows(&self.k, self.lock().on),
            privacy: phone.privacy(phone.now()),
        }
    }

    pub(crate) fn page(&self, phone: &dyn AppPhone) -> Page {
        let mine = more::make_it_yours(self);
        let (has, on) = (phone.has_nfc(), phone.nfc_on());
        self.nav.page(&self.shared, &self.ctx(phone), &|id| {
            match id {
                ids::MAKE_IT_YOURS => return Some(mine.clone()),
                ids::CONNECT => return Some(more::connect_page(phone)),
                ids::BACKUPS => return Some(more::backups_page(self, phone)),
                ids::PERMISSIONS => return Some(more::permissions_page(phone)),
                _ => {}
            }
            if let Some(p) = more::other_sync_page(self, phone, id) {
                return Some(p);
            }
            pages::own_page(id, &self.k, has, on)
        })
    }

    /// App lock, kept beside the shared settings.
    pub(crate) fn lock(&self) -> plenty_ui::lock::Lock {
        plenty_ui::lock::Lock::from_prefs(&self.k.state.shared)
    }

    /// Keeps the shared settings and App lock.
    pub(crate) fn keep_prefs(&mut self, lock: Option<&plenty_ui::lock::Lock>) {
        let l = lock.cloned().unwrap_or_else(|| self.lock());
        let mut m = self.shared.to_prefs();
        m.extend(l.to_prefs());
        self.k.state.shared = m;
        let _ = self.k.save();
    }
}

pub(crate) type St = Rc<RefCell<Ui>>;

pub(crate) fn model<T: Clone + 'static>(v: Vec<T>) -> ModelRc<T> {
    ModelRc::new(VecModel::from(v))
}

pub(crate) fn strings(v: Vec<String>) -> ModelRc<SharedString> {
    model(v.into_iter().map(SharedString::from).collect())
}

fn tab_bar() -> ModelRc<Tab> {
    model(vec![
        Tab {
            label: w("cs_tab_scan").into(),
            icon: icon("code-scan"),
            action: false,
        },
        Tab {
            label: w("cs_tab_history").into(),
            icon: icon("history"),
            action: false,
        },
        Tab {
            label: w("cs_tab_make").into(),
            icon: icon("make-code"),
            action: false,
        },
    ])
}

pub(crate) fn apply_look(win: &CodesWindow, st: &Ui, phone: &dyn AppPhone) {
    apply_theme_over(
        win,
        &st.shared.choices,
        phone.phone_dark(),
        BAR,
        ACCENT,
        None,
    );
}

/// Everything on the tabs again.
pub(crate) fn refresh(win: &CodesWindow, st: &mut Ui, phone: &dyn AppPhone) {
    apply_look(win, st, phone);
    scan::show(win, st, phone);
    tabs::show_history(win, st, phone);
    tabs::show_make(win);
}

pub(crate) fn show_settings(win: &CodesWindow, st: &Ui, phone: &dyn AppPhone) {
    let p = st.page(phone);
    let main = st.nav.depth() == 0;
    win.set_settings_title(p.title.clone().into());
    win.set_settings_header(if main {
        w("app_home_name").into()
    } else {
        p.title.clone().into()
    });
    win.set_settings_line(p.description.clone().into());
    let (has, on) = (phone.has_nfc(), phone.nfc_on());
    let icon = st.nav.header_icon(&st.shared, &st.ctx(phone), &|id| {
        pages::own_page(id, &st.k, has, on)
    });
    let (img, has_icon, is_app) = settings_header_icon(&icon, APP_ICON);
    win.set_settings_header_icon(img);
    win.set_settings_has_header_icon(has_icon);
    win.set_settings_header_is_app(is_app);
    win.set_settings_sections(settings_sections(&p));
}

pub(crate) fn say(win: &CodesWindow, text: &str, undo: bool) {
    win.set_message_undo(undo);
    win.set_message(text.into());
}

/// A choice (dialog 1) for `what`.
pub(crate) fn choose(
    win: &CodesWindow,
    st: &mut Ui,
    what: &str,
    title: &str,
    options: Vec<String>,
    chosen: i32,
) {
    st.asking = what.to_string();
    win.set_choice_title(title.into());
    win.set_choice_options(strings(options));
    win.set_choice_index(chosen);
    // a menu acts on one tap; a choice of a value is picked, then Use (every menu took two taps: the phone check)
    win.set_choice_instant(
        what.ends_with("_menu")
            || what.starts_with("folder_menu:")
            || what == "move_to"
            || what == "search",
    );
    win.set_dialog(1);
}

/// A question (dialog 9) for `what`.
pub(crate) fn ask(
    win: &CodesWindow,
    st: &mut Ui,
    what: &str,
    title: &str,
    text: &str,
    yes: &str,
    danger: bool,
) {
    st.asking = what.to_string();
    win.set_ask_title(title.into());
    win.set_ask_text(text.into());
    win.set_ask_yes(yes.into());
    win.set_ask_no(w("cs_cancel").into());
    win.set_ask_danger(danger);
    win.set_dialog(9);
}

/// A line to type (dialog 8) for `what`.
pub(crate) fn type_line(
    win: &CodesWindow,
    st: &mut Ui,
    what: &str,
    title: &str,
    hint: &str,
    text: &str,
) {
    st.asking = what.to_string();
    win.set_link_title(title.into());
    win.set_link_hint(hint.into());
    win.set_link_text(text.into());
    win.set_link_problem(SharedString::new());
    win.set_link_secret(what.starts_with("wifi_pw"));
    win.set_dialog(8);
}

/// Settings › Privacy and security › Wi-Fi passwords on Plenty Connect (Declan, 17 December 2026): set the password
/// on the first phone, type it once on each other one.
fn wifi_sync_tapped(win: &CodesWindow, st: &mut Ui) {
    use codescanner_logic::wifikey::{status, Status};
    match status(&st.k) {
        Status::NotJoined => say(win, &w("cs_wifi_sync_join"), false),
        Status::NotSet => type_line(
            win,
            st,
            "wifi_pw_new",
            &w("cs_wifi_pw_new"),
            &w("cs_wifi_pw_new_hint"),
            "",
        ),
        Status::TypeHere => type_line(
            win,
            st,
            "wifi_pw_type",
            &w("cs_wifi_pw_type"),
            &w("cs_wifi_pw_type_hint"),
            "",
        ),
        Status::On => say(win, &w("cs_wifi_sync_on"), false),
    }
}

/// The Wi-Fi passwords' password typed: kept, or the problem shown in the dialog.
fn wifi_password_typed(
    win: &CodesWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    what: &str,
    text: &str,
) {
    use codescanner_logic::wifikey;
    let first = what == "wifi_pw_new";
    let problem = if first && text.chars().count() < wifikey::MIN_CHARS {
        Some("cs_wifi_pw_short")
    } else if first {
        (!wifikey::set_password(&mut st.k, phone, text, codescanner::wifi::ROUNDS))
            .then_some("cs_wifi_pw_failed")
    } else {
        (!wifikey::with_password(&mut st.k, phone, text)).then_some("cs_wifi_pw_wrong")
    };
    match problem {
        Some(p) => {
            win.set_link_problem(w(p).into());
            st.asking = what.to_string();
        }
        None => {
            win.set_link_text(SharedString::new());
            win.set_link_secret(false);
            win.set_dialog(0);
            say(win, &w("cs_wifi_pw_done"), false);
            show_settings(win, st, phone);
        }
    }
}

fn settings_tapped(win: &CodesWindow, st: &mut Ui, phone: &dyn AppPhone, s: usize, r: usize) {
    let Some(row) = st
        .page(phone)
        .sections
        .get(s)
        .and_then(|x| x.rows.get(r))
        .cloned()
    else {
        return;
    };
    match st.nav.tap(&row) {
        Tapped::Opened => show_settings(win, st, phone),
        Tapped::Choose {
            title,
            options,
            chosen,
        } => {
            st.asking.clear();
            win.set_choice_title(title.into());
            win.set_choice_options(strings(options));
            win.set_choice_index(chosen as i32);
            win.set_dialog(1);
        }
        Tapped::Set(key, v) => set_value(win, st, phone, &key, &v),
        Tapped::Action(id) if more::other_sync_action(win, st, phone, &id, r) => {}
        Tapped::Action(id) => settings_action(win, st, phone, &id, r),
        Tapped::Colour => {
            if let plenty_ui::settings::Row::Colour {
                title,
                key,
                palette,
                chosen,
                ..
            } = row.base().clone()
            {
                open_colour(win, &title, key, &palette, chosen);
            }
        }
        Tapped::Open(url) => phone.open_link(&url),
        Tapped::Join => open_join(win, phone),
        Tapped::Move(m) => more::moved(win, st, phone, m),
        Tapped::Nothing => {}
    }
}

pub(crate) fn set_value(
    win: &CodesWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    key: &str,
    v: &Value,
) {
    if key == "sync_minutes" {
        if let Value::Int(m) = v {
            if let Some(d) = phone.data_dir() {
                codescanner_logic::keep::SyncInfo::change(&d, |i| i.minutes = *m);
            }
            phone.every(jobs::SYNC, *m);
        }
        show_settings(win, st, phone);
        return;
    }
    if st.shared.set(key, v) {
        st.keep_prefs(None);
        if key == "plenty_secure_screen" {
            phone.secure_screen(matches!(v, Value::Bool(true)));
        }
        if key == "plenty_offline" || key == "plenty_proxy" {
            if let Some(problem) = phone.privacy_apply(&st.shared) {
                say(win, &problem, false);
            }
        }
    } else if pages::set(&mut st.k, key, v) {
        if key == "codes.nfc.read_open" {
            phone.nfc_reading(matches!(v, Value::Bool(true)));
        }
        if key.starts_with("codes.online.") && matches!(v, Value::Bool(false)) {
            st.k.clear_cache();
        }
    }
    let _ = st.k.save();
    apply_look(win, st, phone);
    show_settings(win, st, phone);
}

fn settings_action(win: &CodesWindow, st: &mut Ui, phone: &dyn AppPhone, id: &str, row: usize) {
    match id {
        // Plenty Core 0.33.0's own Help and Send feedback pages (Help opened the GitHub README, Send feedback the mail
        // chooser straight away)
        "help" => open_help(win),
        "help_web" => phone.open_link(&plenty_ui::help::web_page(&pages::app())),
        // What this app sent's Clear this list (the privacy round)
        x if x == plenty_ui::privacy::CLEAR_SENT => {
            phone.clear_sent();
            show_settings(win, st, phone);
        }
        "plenty_bin" | "bin" | "recycle_bin" => show_bin(win, st),
        // every way in to joining opens Plenty Core's one flow (Use Plenty Connect, or Scan and Paste)
        "paste" | "join" => open_join(win, phone),
        "add_widget" | "cs_widget_favourite" => {
            if !phone.add_widget("favourite") {
                say(win, &w("cs_widgets_line"), false);
            }
        }
        "cs_widget_scan" => {
            if !phone.add_widget("scan") {
                say(win, &w("cs_widgets_line"), false);
            }
        }
        "add_tile" => say(win, &w("cs_tile_line"), false),
        "app_lock" => {
            let lock = st.lock();
            let purpose = if lock.on {
                plenty_ui::lock::Purpose::TurnOff
            } else {
                plenty_ui::lock::Purpose::TurnOn
            };
            open_lock(win, purpose, &lock);
        }
        "sync_now" => {
            say(win, &w("plenty_connect_syncing"), false);
            phone.run_job(jobs::SYNC, true);
        }
        "leave" | "leave_all" => more::leave_ask(win, st, id == "leave_all"),
        "android_permissions" => phone.open_system("app"),
        "camera" => phone.ask("camera"),
        "nfc" | "cs_nfc_fix" => phone.open_system("nfc"),
        "feedback" => {
            win.set_fb_details(feedback_details(phone).into());
            win.set_screen(11);
        }
        "privacy_link" => phone.open_link("https://apps.plentysoftware.org/privacy/"),
        // Help's Plenty Software row (Plenty Core before housekeeping-core passes it here)
        "plenty_software" => phone.open_link(plenty_ui::actions::WEBSITE),
        "made_by" | "source" => {
            phone.open_link("https://github.com/plentysoftware/plenty-code-scanner")
        }
        "reset_settings" => {
            st.k.settings.clear();
            let _ = st.k.save();
            show_settings(win, st, phone);
        }
        "backup_folder" | "choose_folder" => more::pick_backup_folder(win, phone),
        // Results › Product lookups: its own page, so Back comes back to Results
        "cs_lookups_page" => {
            st.nav.open(pages::LOOKUPS);
            show_settings(win, st, phone);
        }
        "cs_private_needs_lock" => say(win, &w("cs_needs_lock_line"), false),
        "cs_always_on" => say(win, &w("cs_always_on_line"), false),
        "cs_wifi_sync" => wifi_sync_tapped(win, st),
        "cs_my_card" => forms::open_card(win, st, phone),
        "cs_fg" | "cs_bg" => {
            let key = if id == "cs_fg" {
                "codes.make.fg"
            } else {
                "codes.make.bg"
            };
            let now = plenty_codes::draw::rgb(&st.k.text(key));
            let rgb = (u32::from(now.0) << 16) | (u32::from(now.1) << 8) | u32::from(now.2);
            open_colour(
                win,
                &w(id),
                key,
                &[0x000000, 0xFFFFFF, BAR, ACCENT, 0x1B5E20, 0xB71C1C],
                rgb,
            );
        }
        "cs_site" => forms::open_site(win, st, phone, Some(row)),
        "cs_add_site" => forms::open_site(win, st, phone, None),
        "cs_sites_reset" => {
            let starting: Vec<(String, String)> = codescanner::sites::STARTING
                .iter()
                .map(|(n, t)| (n.to_string(), t.to_string()))
                .collect();
            codescanner_logic::act::save_sites(&mut st.k, phone, &prefix(phone), &starting);
            // said, so the tap visibly did something even when the list was already the starting one
            say(win, &w("cs_sites_reset_done"), false);
            show_settings(win, st, phone);
        }
        "cs_style" => {
            if let Some((sid, _)) = st.k.styles().get(row).cloned() {
                ask(
                    win,
                    st,
                    &format!("style_bin:{sid}"),
                    &w("cs_style_bin"),
                    &w("cs_style_bin_line"),
                    &w("cs_move_to_bin"),
                    true,
                );
            }
        }
        other if more::data_action(win, st, phone, other) => {}
        _ => phone.log(&format!("settings: {id} not here yet")),
    }
}

pub(crate) fn show_bin(win: &CodesWindow, st: &Ui) {
    let items: Vec<BinItem> =
        st.k.bin()
            .into_iter()
            .map(|(_, title, _)| BinItem {
                title: title.into(),
                line: SharedString::new(),
            })
            .collect();
    win.set_bin_title(w("plenty_bin").into());
    win.set_bin_items(model(items));
    win.set_screen(6);
}

/// Joined through Plenty Core's flow: the person, a first sync, and on from first open.
pub(crate) fn joined_now(win: &CodesWindow, st: &mut Ui, phone: &dyn AppPhone) {
    if let Some(client) = phone.client() {
        let _ = client.hello();
    }
    if let Some((person, _)) = joined(phone) {
        st.k.state.person = person;
    }
    phone.every(jobs::SYNC, 15);
    phone.run_job(jobs::SYNC, true);
    if !st.k.state.welcomed {
        st.k.state.welcomed = true;
        win.set_screen(0);
    }
    let _ = st.k.save();
    if win.get_screen() == 1 {
        show_settings(win, st, phone);
    } else {
        refresh(win, st, phone);
    }
}

/// Join Plenty Connect: Plenty Core's one flow over everything (Plenty Core 0.33.0).
pub(crate) fn open_join(win: &CodesWindow, phone: &dyn AppPhone) {
    if let Some(host) = phone.join_host() {
        join_open(win, host);
    }
}

/// Opened with a join link (`plentyconnect://join?…`): Join Plenty Connect opens with the link in its box. Each link
/// once.
pub(crate) fn join_link_opened(win: &CodesWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let Some(link) = phone.join_link_opened() else {
        return;
    };
    if st.join_link_seen == link || plenty_sync::link::JoinLink::read(&link).is_none() {
        return;
    }
    st.join_link_seen = link.clone();
    open_join(win, phone);
    plenty_join_with(|f| f.typed(&link));
    plenty_join_show(win);
}

/// Help: Code Scanner's own questions, then the family's.
fn open_help(win: &CodesWindow) {
    let own: Vec<(String, String)> = (1..=5)
        .map(|i| (w(&format!("cs_help_q{i}")), w(&format!("cs_help_a{i}"))))
        .collect();
    let items: Vec<HelpItem> = plenty_ui::help::items(&own)
        .into_iter()
        .map(|(q, a)| HelpItem {
            question: q.into(),
            answer: a.into(),
        })
        .collect();
    win.set_help_items(model(items));
    win.set_screen(10);
}

/// Android's version from its API level ("16" for 36), for Send feedback's details.
pub(crate) fn android_version(sdk: i32) -> String {
    match sdk {
        36 => "16",
        35 => "15",
        34 => "14",
        33 => "13",
        31 | 32 => "12",
        30 => "11",
        29 => "10",
        28 => "9",
        26 | 27 => "8",
        _ => "?",
    }
    .into()
}

/// What Send feedback's tick box adds.
fn feedback_details(phone: &dyn AppPhone) -> String {
    let (android, sdk, phone_name) = phone.about_phone();
    plenty_ui::feedback::details(
        &w("app_name"),
        Some(codescanner_logic::VERSION),
        None,
        &android,
        sdk,
        "",
        &phone_name,
    )
}

fn link_done(win: &CodesWindow, st: &mut Ui, phone: &dyn AppPhone, text: &str) {
    let what = std::mem::take(&mut st.asking);
    match what.as_str() {
        "wifi_pw_new" | "wifi_pw_type" => wifi_password_typed(win, st, phone, &what, text),
        _ => {
            win.set_dialog(0);
            forms::line_typed(win, st, phone, &what, text);
        }
    }
}

/// Starts the app on `win`.
pub fn run(win: &CodesWindow, phone: Rc<dyn AppPhone>) {
    let dir = phone
        .data_dir()
        .unwrap_or_else(|| std::env::temp_dir().join("codescanner"));
    let Ok(mut k) = Kept::open(&dir) else {
        phone.log("start: the store couldn't open");
        return;
    };
    if k.state.me.is_empty() {
        k.state.me = format!("phone{:x}", phone.seed());
        let _ = k.save();
    }
    let shared = Shared::from_prefs(&k.state.shared);
    // the privacy round at the start (Plenty Core 0.33.0)
    let _ = phone.privacy_apply(&shared);
    let st: St = Rc::new(RefCell::new(Ui {
        k,
        nav: Nav::default(),
        shared,
        undo: Vec::new(),
        scan: scan::Scanning::default(),
        hist: tabs::History::default(),
        pages: Vec::new(),
        form: None,
        form_from_settings: false,
        asking: String::new(),
        join_link_seen: String::new(),
        beside: false,
        found: Vec::new(),
        private_open: false,
        full_from: 0,
        pairing: more::Pairing::default(),
        nfc_waiting: false,
        found_source: "picture".into(),
        share_page: None,
        ha_wait: None,
    }));
    words(win);
    win.set_tabs(tab_bar());
    {
        let mut s = st.borrow_mut();
        phone.secure_screen(s.shared.hide_screens);
        let start = match s.k.text("codes.start_tab").as_str() {
            "history" => 1,
            "make" => 2,
            _ => 0,
        };
        win.set_tab(start);
        win.set_screen(if s.k.state.welcomed { 0 } else { 2 });
        if s.k.on("codes.nfc.read_open") {
            phone.nfc_reading(true);
        }
        refresh(win, &mut s, phone.as_ref());
    }
    if joined(phone.as_ref()).is_some() {
        phone.every(jobs::SYNC, 15);
        phone.run_job(jobs::SYNC, true);
    }
    wire(win, &st, &phone);
    STATE.with(|s| *s.borrow_mut() = Some((st.clone(), phone.clone())));
    WINDOW.with(|w| *w.borrow_mut() = Some(win.as_weak()));
    {
        let weak = win.as_weak();
        wire_colour(win, move |key, colour| {
            let Some(win) = weak.upgrade() else { return };
            with_state(|s, phone| {
                if key.starts_with("codes.") {
                    s.k.settings.insert(
                        key.to_string(),
                        serde_json::Value::String(format!("#{colour:06X}")),
                    );
                    let _ = s.k.save();
                } else if key.starts_with("design.") {
                    forms::design_colour(&win, s, phone, key, colour);
                    return;
                } else {
                    s.shared.set(key, &Value::Int(i64::from(colour)));
                    s.keep_prefs(None);
                }
                apply_look(&win, s, phone);
                if win.get_screen() == 1 {
                    show_settings(&win, s, phone);
                }
            });
        });
    }
    {
        let (st_get, st_put, w2, p2) = (st.clone(), st.clone(), win.as_weak(), phone.clone());
        wire_lock(
            win,
            move || st_get.try_borrow().map(|s| s.lock()).unwrap_or_default(),
            move |lock, outcome| {
                let Ok(mut s) = st_put.try_borrow_mut() else {
                    return;
                };
                s.keep_prefs(Some(&lock));
                if let Some(win) = w2.upgrade() {
                    match outcome {
                        Some(plenty_ui::lock::Outcome::On(said)) => {
                            win.set_message(said.as_str().into());
                        }
                        Some(plenty_ui::lock::Outcome::Opened) if s.asking == "private" => {
                            s.asking.clear();
                            s.private_open = true;
                            tabs::show_history(&win, &mut s, p2.as_ref());
                        }
                        _ => {}
                    }
                    if win.get_screen() == 1 {
                        show_settings(&win, &s, p2.as_ref());
                    }
                }
            },
            {
                let p3 = phone.clone();
                move |then| p3.ask_fingerprint(then)
            },
        );
    }
    {
        let s = st.borrow();
        let lock = s.lock();
        if lock.locks(phone.now()) {
            open_lock(win, plenty_ui::lock::Purpose::Open, &lock);
        }
    }
    // the camera's frames, the keep-scanning list, NFC tags and where the app was opened, ten times a second
    let timer = slint::Timer::default();
    {
        let (weak, st, phone) = (win.as_weak(), st.clone(), phone.clone());
        timer.start(
            slint::TimerMode::Repeated,
            std::time::Duration::from_millis(100),
            move || {
                let (Some(win), Ok(mut s)) = (weak.upgrade(), st.try_borrow_mut()) else {
                    return;
                };
                scan::tick(&win, &mut s, phone.as_ref());
            },
        );
    }
    std::mem::forget(timer);
}

fn words(win: &CodesWindow) {
    let fo = plenty_ui::first_open::one_screen_join(&w("app_name"), &w("cs_promise"));
    win.set_fo_title(fo.title.into());
    win.set_fo_body(fo.body.into());
    win.set_fo_main(w("cs_start_fresh").into());
    win.set_fo_second(w("cs_bring_in_backup").into());
    win.set_fo_third(w("cs_join_connect").into());
    win.set_fo_link(w("cs_privacy_link").into());
    win.set_w_use(w("cs_use").into());
    win.set_w_cancel(w("cs_cancel").into());
    win.set_w_close(w("cs_close").into());
    win.set_w_settings(w("cs_settings").into());
    win.set_w_save(w("cs_save").into());
    win.set_w_more(w("cs_more").into());
    win.set_w_done(w("cs_done").into());
    win.set_w_torch(w("cs_torch").into());
    win.set_w_picture(w("cs_scan_picture").into());
    win.set_w_less(w("cs_one_less").into());
    win.set_w_more_one(w("cs_one_more").into());
    win.set_w_move(w("cs_move").into());
    win.set_w_share(w("cs_share").into());
    win.set_w_bin(w("cs_move_to_bin").into());
    win.set_scan_title(w("cs_tab_scan").into());
    win.set_scan_modes(strings(vec![
        w("cs_single"),
        w("cs_keep_scanning"),
        w("cs_count"),
    ]));
    win.set_zooms(strings(vec!["1×".into(), "2×".into(), "4×".into()]));
    win.set_cam_ask(w("cs_cam_ask").into());
    win.set_cam_ask_line(w("cs_cam_ask_line").into());
    win.set_cam_allow(w("cs_cam_allow").into());
    win.set_history_title(w("cs_tab_history").into());
    win.set_search_hint(w("cs_search_codes").into());
    win.set_h_chips(strings(vec![
        w("cs_all"),
        w("cs_scanned"),
        w("cs_made"),
        w("cs_favourites"),
    ]));
    win.set_nothing_yet(w("cs_nothing_yet").into());
    win.set_nothing_yet_line(w("cs_nothing_yet_line").into());
    win.set_scan_a_code(w("cs_scan_a_code").into());
    win.set_make_title(w("cs_tab_make").into());
    win.set_full_hint(w("cs_full_hint").into());
    win.set_bin_explain(plenty_ui::bin::words().explain.into());
    win.set_bin_nothing(w("plenty_bin_nothing").into());
    win.set_bin_empty_label(w("plenty_bin_empty").into());
    win.set_bin_restore(w("plenty_bin_restore").into());
}

fn wire(win: &CodesWindow, st: &St, phone: &Rc<dyn AppPhone>) {
    macro_rules! on {
        ($name:ident, |$w:ident, $s:ident, $p:ident $(, $a:ident : $t:ty)*| $body:block) => {{
            let (weak, st, phone) = (win.as_weak(), st.clone(), phone.clone());
            win.$name(move |$($a: $t),*| {
                let Some($w) = weak.upgrade() else { return Default::default() };
                let Ok(mut guard) = st.try_borrow_mut() else { return Default::default() };
                let $s: &mut Ui = &mut guard;
                let $p: &dyn AppPhone = phone.as_ref();
                $body
            });
        }};
    }
    on!(on_refresh, |win, st, phone| {
        refresh(&win, st, phone);
    });
    on!(on_undo, |win, st, phone| {
        // "Send straight away": Undo within 5 seconds and the tag never goes
        if st.ha_wait.take().is_some() {
            say(&win, &w("cs_ha_not_sent"), false);
            return;
        }
        let ids = std::mem::take(&mut st.undo);
        codescanner_logic::act::put_back(&mut st.k, phone, &ids);
        refresh(&win, st, phone);
    });
    on!(on_tab_chosen, |win, st, phone, i: i32| {
        if st.beside {
            st.beside = false;
            st.pages.clear();
            win.set_side_open(false);
        }
        win.set_tab(i);
        st.hist.selecting = false;
        win.set_selecting(false);
        refresh(&win, st, phone);
    });
    on!(on_settings_opened, |win, st, phone| {
        st.nav = Nav::default();
        scan::close(&win, st, phone);
        win.set_screen(1);
        show_settings(&win, st, phone);
    });
    on!(on_menu_opened, |win, st, phone| {
        tabs::menu(&win, st, phone);
    });
    // Scan
    on!(on_scan_mode_chosen, |win, st, phone, i: i32| {
        scan::mode(&win, st, phone, i);
    });
    on!(on_cam_allow_tapped, |win, st, phone| {
        let _ = (&win, &st);
        phone.ask("camera");
    });
    on!(on_zoom_chosen, |win, st, phone, i: i32| {
        let _ = st;
        win.set_zoom(i);
        phone.zoom(
            [1.0, 2.0, 4.0]
                .get(i.max(0) as usize)
                .copied()
                .unwrap_or(1.0),
        );
    });
    on!(on_torch_tapped, |win, st, phone| {
        st.scan.torch = !st.scan.torch;
        phone.torch(st.scan.torch);
        win.set_torch_on(st.scan.torch);
    });
    on!(on_picture_tapped, |win, st, phone| {
        let _ = (&win, &st);
        scan::pick_picture(phone, false);
    });
    on!(on_ks_done, |win, st, phone| {
        scan::mode(&win, st, phone, 0);
    });
    on!(on_ct_step, |win, st, phone, i: i32, more: bool| {
        codescanner_logic::act::change_count(&mut st.k, phone, |c| c.step(i.max(0) as usize, more));
        scan::show(&win, st, phone);
    });
    on!(on_ct_finish_tapped, |win, st, phone| {
        scan::finish_count(&win, st, phone);
    });
    on!(on_ct_rename, |win, st, phone| {
        let _ = phone;
        let name = codescanner_logic::act::current_count(&st.k)
            .map(|(_, c)| c.name)
            .unwrap_or_default();
        type_line(
            &win,
            st,
            "count_name",
            &w("cs_count_name"),
            &w("cs_name"),
            &name,
        );
    });
    // History
    on!(on_searched, |win, st, phone, t: SharedString| {
        st.hist.filter.search = t.to_string();
        tabs::show_history(&win, st, phone);
    });
    on!(on_h_chip_chosen, |win, st, phone, i: i32| {
        tabs::chip(&win, st, phone, i);
    });
    on!(on_folder_chosen, |win, st, phone, i: i32| {
        tabs::folder_chip(&win, st, phone, i);
    });
    on!(on_row_tapped, |win, st, phone, id: SharedString| {
        tabs::row_tapped(&win, st, phone, &id);
    });
    on!(on_select_done, |win, st, phone| {
        st.hist.selecting = false;
        st.hist.selected.clear();
        win.set_selecting(false);
        tabs::show_history(&win, st, phone);
    });
    on!(on_sel_move, |win, st, phone| {
        tabs::move_to_folder(&win, st, phone);
    });
    on!(on_sel_share, |win, st, phone| {
        tabs::share_selected(&win, st, phone);
    });
    on!(on_sel_bin, |win, st, phone| {
        let ids = std::mem::take(&mut st.hist.selected);
        tabs::to_bin(&win, st, phone, ids);
    });
    // Make
    on!(on_tile_tapped, |win, st, phone, key: SharedString| {
        forms::tile(&win, st, phone, &key);
    });
    // a page and a form
    on!(on_pg_tapped, |win, st, phone, id: SharedString| {
        result::tapped(&win, st, phone, &id);
    });
    on!(on_pg_toggled, |win,
                        st,
                        phone,
                        id: SharedString,
                        on: bool| {
        result::toggled(&win, st, phone, &id, on);
    });
    on!(on_pg_main_tapped, |win, st, phone| {
        result::main_tapped(&win, st, phone);
    });
    on!(on_page_back, |win, st, phone| {
        result::back(&win, st, phone);
    });
    on!(on_fm_text, |win, st, phone, i: i32, t: SharedString| {
        forms::text(&win, st, phone, i.max(0) as usize, &t);
    });
    on!(on_fm_choose, |win, st, phone, i: i32| {
        let _ = phone;
        let rows = win.get_fm_fields();
        if let Some(row) = slint::Model::row_data(&rows, i.max(0) as usize) {
            let options: Vec<String> = slint::Model::iter(&row.options)
                .map(|o| o.to_string())
                .collect();
            choose(
                &win,
                st,
                &format!("form:{}", i.max(0)),
                &row.label,
                options,
                row.chosen,
            );
        }
    });
    on!(on_fm_chip, |win, st, phone, i: i32, j: i32| {
        forms::chip(&win, st, phone, i.max(0) as usize, j.max(0) as usize);
    });
    on!(on_fm_switch, |win, st, phone, i: i32, on: bool| {
        forms::switch(&win, st, phone, i.max(0) as usize, on);
    });
    on!(on_fm_button, |win, st, phone, i: i32| {
        forms::button(&win, st, phone, i.max(0) as usize);
    });
    on!(on_fm_save_tapped, |win, st, phone| {
        forms::save(&win, st, phone);
    });
    on!(on_form_back, |win, st, phone| {
        forms::back(&win, st, phone);
    });
    on!(on_full_closed, |win, st, phone| {
        result::full_closed(&win, st, phone);
    });
    // first open
    on!(on_fo_start, |win, st, phone| {
        st.k.state.welcomed = true;
        let _ = st.k.save();
        win.set_screen(0);
        refresh(&win, st, phone);
    });
    on!(on_fo_backup, |win, st, phone| {
        st.k.state.welcomed = true;
        let _ = st.k.save();
        st.nav = Nav::default();
        st.nav.open(ids::YOUR_DATA);
        win.set_screen(1);
        show_settings(&win, st, phone);
    });
    on!(on_fo_join, |win, st, phone| {
        let _ = st;
        open_join(&win, phone);
    });
    on!(on_help_web, |win, st, phone| {
        settings_action(&win, st, phone, "help_web", 0);
    });
    on!(on_fb_sent, |win,
                     st,
                     phone,
                     email: bool,
                     message: SharedString,
                     add: bool| {
        let _ = st;
        let form = plenty_ui::feedback::Form::new(&pages::app(), &feedback_details(phone));
        let link = if email {
            form.email(&message, add)
        } else {
            form.github(&message, add)
        };
        match link {
            Some(l) => phone.open_link(&l),
            None => say(&win, &w("plenty_core_feedback_empty"), false),
        }
    });
    on!(on_fo_privacy, |win, st, phone| {
        let _ = (&win, &st);
        phone.open_link("https://apps.plentysoftware.org/privacy/");
    });
    // Settings and dialogs
    on!(on_settings_back, |win, st, phone| {
        if st.nav.back() {
            show_settings(&win, st, phone);
        } else {
            win.set_screen(if st.k.state.welcomed { 0 } else { 2 });
            refresh(&win, st, phone);
        }
    });
    on!(
        on_settings_searched,
        |win, st, phone, text: SharedString| {
            st.nav.query = text.to_string();
            show_settings(&win, st, phone);
        }
    );
    on!(on_settings_tapped, |win, st, phone, s: i32, r: i32| {
        settings_tapped(&win, st, phone, s.max(0) as usize, r.max(0) as usize);
    });
    on!(
        on_settings_toggled,
        |win, st, phone, s: i32, r: i32, _on: bool| {
            settings_tapped(&win, st, phone, s.max(0) as usize, r.max(0) as usize);
        }
    );
    on!(on_chose, |win, st, phone, i: i32| {
        win.set_choice_instant(false);
        if st.asking.is_empty() {
            let pick = (i >= 0).then_some(i as usize);
            if let Some((key, v)) = st.nav.chose(pick) {
                set_value(&win, st, phone, &key, &v);
            }
        } else {
            let what = std::mem::take(&mut st.asking);
            if let Some(f) = what
                .strip_prefix("form:")
                .and_then(|f| f.parse::<usize>().ok())
            {
                if i >= 0 {
                    forms::chip(&win, st, phone, f, i as usize);
                }
            } else if i >= 0 {
                result::chose(&win, st, phone, &what, i as usize);
            }
        }
    });
    on!(on_link_done, |win, st, phone, text: SharedString| {
        link_done(&win, st, phone, &text);
    });
    on!(on_asked, |win, st, phone, yes: bool| {
        let what = std::mem::take(&mut st.asking);
        if what == "pair" {
            more::pair_answered(st, yes);
        } else {
            result::asked(&win, st, phone, &what, yes);
        }
    });
    on!(on_qr_closed, |win, st, phone| {
        let _ = (&win, phone);
        more::code_closed(st);
    });
    on!(on_bin_restored, |win, st, phone, i: i32| {
        if let Some((id, _, _)) = st.k.bin().get(i.max(0) as usize).cloned() {
            codescanner_logic::act::put_back(&mut st.k, phone, &[id]);
        }
        show_bin(&win, st);
    });
    on!(on_bin_empty, |win, st, phone| {
        let _ = st.k.store.empty_bin(phone.now(), true);
        show_bin(&win, st);
    });
}

/// Now, in ms since 1970.
pub fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}
