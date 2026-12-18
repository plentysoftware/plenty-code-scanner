//! On Android: the app's start, the shell's hooks (background sync, the widgets) and the phone's side of the logic's
//! `Phone` and the screens' [`crate::AppPhone`], all through Plenty Core's shell.

use std::path::PathBuf;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

use codescanner_logic::keep::Kept;
use codescanner_logic::phone::{jobs, Phone};
use codescanner_logic::{sync, w};
use plenty_shell::phone::Phone as ShellPhone;
use plenty_sync::calendar_bridge::Zone as _;
use plenty_sync::{AppInfo, Client, SystemClock};
use slint::ComponentHandle;

use crate::CodesWindow;

/// Plenty Connect's client, made once.
static CLIENT: OnceLock<Option<Arc<Client>>> = OnceLock::new();
/// One change at a time from the hooks (background sync, the widgets).
static HOOKS: Mutex<()> = Mutex::new(());
static HANDED: Mutex<Option<String>> = Mutex::new(None);
/// The test build (`org.plentysoftware.codescanner.debug`): release builds never read the shared subject.
fn is_test_build(phone: &plenty_shell::phone::Phone) -> bool {
    plenty_shell::phone::package(phone).is_some_and(|p| p.ends_with(".debug"))
}
static HANDED_FORMAT: Mutex<Option<String>> = Mutex::new(None);

const FAVOURITE: &str = "org.plentysoftware.codescanner.FavouriteWidget";
const SCAN: &str = "org.plentysoftware.codescanner.ScanWidget";

/// The client: its details in a store in the app's own folder (`connect`), signing with a Keystore key.
fn client(p: &ShellPhone) -> Option<Arc<Client>> {
    CLIENT
        .get_or_init(|| {
            let files = p.files()?;
            let store = Arc::new(plenty_store::Store::open(&files.join("connect")).ok()?);
            let key = plenty_shell::android::KeystoreKey::for_phone(
                p,
                &plenty_shell::key_alias(codescanner_logic::APP),
            )
            .ok()?;
            let info = AppInfo {
                app: codescanner_logic::APP.into(),
                version: codescanner_logic::VERSION.into(),
                group: plenty_shell::phone::group(p),
                install: plenty_shell::phone::install(p),
            };
            Some(Arc::new(Client::new(
                info,
                Arc::new(plenty_sync::http::UreqHttp::new()),
                Arc::new(key),
                store,
                Arc::new(SystemClock),
            )))
        })
        .clone()
}

/// The shell's phone, as the logic and the screens ask of it.
struct Android<'a>(&'a ShellPhone);

fn random() -> u64 {
    use std::io::Read;
    let mut b = [0u8; 8];
    let ok = std::fs::File::open("/dev/urandom")
        .and_then(|mut f| f.read_exact(&mut b))
        .is_ok();
    if ok {
        u64::from_le_bytes(b)
    } else {
        crate::now_ms() as u64
    }
}

fn kept(p: &ShellPhone) -> Option<Kept> {
    Kept::open(&p.files()?.join("rust")).ok()
}

fn picture_of(bytes: &[u8]) -> Option<(u32, u32, Vec<u32>)> {
    let how = plenty_ui::picture::Read {
        max_side: 2400,
        upright: true,
    };
    let pic = plenty_ui::picture::decode(bytes, &how).ok()?;
    Some((pic.width, pic.height, pic.pixels))
}

impl Phone for Android<'_> {
    fn now(&self) -> i64 {
        crate::now_ms()
    }
    fn zone(&self) -> String {
        plenty_shell::zone::PhoneZone::new(self.0).id()
    }
    fn seed(&self) -> u64 {
        random()
    }
    fn data_dir(&self) -> Option<PathBuf> {
        Some(self.0.files()?.join("rust"))
    }
    fn run_job(&self, job: &str, network: bool) {
        let _ = plenty_shell::background::schedule(
            self.0,
            job,
            plenty_shell::background::When::Once(5),
            network,
        );
    }
    fn every(&self, job: &str, minutes: i64) {
        let name = format!("{job}_every");
        if minutes > 0 {
            let _ = plenty_shell::background::schedule(
                self.0,
                &name,
                plenty_shell::background::When::Every(minutes.max(15)),
                true,
            );
        } else {
            let _ = plenty_shell::background::cancel(self.0, &name);
        }
    }
    fn widgets_changed(&self) {
        let _ = plenty_shell::widget::refresh_all(self.0);
    }
    fn log(&self, line: &str) {
        self.0.log(line);
    }
    fn seal(&self, plain: &[u8]) -> Option<Vec<u8>> {
        use plenty_sync::phone::keep::Sealer;
        wifi_sealer(self.0)?.seal(plain).ok()
    }
    fn open_sealed(&self, sealed: &[u8]) -> Option<Vec<u8>> {
        use plenty_sync::phone::keep::Sealer;
        wifi_sealer(self.0)?.open(sealed)
    }
}

/// The Keystore key the Wi-Fi passwords' key is kept under on this phone.
fn wifi_sealer(p: &ShellPhone) -> Option<plenty_shell::secret::KeystoreSealer> {
    plenty_shell::secret::KeystoreSealer::named(p, "plenty_codes_wifi").ok()
}

impl crate::AppPhone for Android<'static> {
    fn open_link(&self, url: &str) {
        let _ = plenty_shell::files::open_link(self.0, url);
    }
    fn open_system(&self, page: &str) {
        let _ = plenty_shell::files::open_system(self.0, page);
    }
    fn secure_screen(&self, on: bool) {
        let _ = plenty_shell::files::secure_screen(self.0, on);
    }
    fn allow_screenshots(&self, on: bool) {
        let _ = plenty_shell::screen::allow_while(self.0, on);
    }
    fn ask(&self, permission: &str) {
        if permission == "camera" {
            let _ = plenty_shell::permission::ask(self.0, &[plenty_shell::permission::CAMERA]);
        }
    }
    fn camera_allowed(&self) -> bool {
        plenty_shell::permission::has(self.0, plenty_shell::permission::CAMERA)
    }
    fn cam_open(&self, front: bool) {
        let (wd, ht) = crate::window()
            .map(|win| {
                let s = win.window().size();
                (s.width as i32, s.height as i32)
            })
            .unwrap_or((1080, 2400));
        let o = plenty_shell::camera::Open {
            front,
            what: "scan".into(),
            place: (0, 0, wd, ht),
            frames: true,
            frame_gap_ms: 100,
            quality: 90,
            ultra_hdr: false,
            extension: String::new(),
            video: String::new(),
            faces: false,
            flash: "off".into(),
            raw: false,
            slow_fps: 0,
            lapse_every_ms: 0,
        };
        let _ = plenty_shell::camera::open(self.0, &o);
    }
    fn cam_close(&self) {
        let _ = plenty_shell::camera::close(self.0);
    }
    fn cam_frame(&self) -> Option<(usize, usize, Vec<u8>)> {
        let f = plenty_shell::camera::frame(self.0)?.upright();
        Some((f.w, f.h, f.luma))
    }
    fn torch(&self, on: bool) {
        let _ = plenty_shell::camera::torch(self.0, on);
    }
    fn zoom(&self, ratio: f32) {
        let _ = plenty_shell::camera::zoom(self.0, ratio);
    }
    fn beep(&self) {
        plenty_shell::files::beep(self.0);
    }
    fn buzz(&self) {
        plenty_shell::files::tick(self.0);
    }
    fn copy(&self, label: &str, text: &str) {
        let _ = plenty_shell::files::copy_text(self.0, label, text);
    }
    fn paste(&self) -> Option<String> {
        plenty_shell::files::paste_text(self.0)
    }
    fn share_text(&self, title: &str, text: &str) {
        let _ = plenty_shell::files::share_text(self.0, title, text);
    }
    fn share_files(&self, files: &[(String, String, Vec<u8>)]) -> Result<(), String> {
        let mut paths = Vec::new();
        for (name, mime, bytes) in files {
            let path = plenty_shell::files::shared_file(self.0, name)
                .ok_or_else(|| w("plenty_move_failed"))?;
            std::fs::write(&path, bytes).map_err(|e| e.to_string())?;
            paths.push((path, mime.clone()));
        }
        plenty_shell::files::share_files(self.0, &paths, "Plenty Code Scanner")
    }
    fn save_file(
        &self,
        name: &str,
        mime: &str,
        bytes: Vec<u8>,
        then: Box<dyn FnOnce(bool) + Send>,
    ) {
        let p = self.0;
        let _ =
            plenty_shell::files::pick(
                p,
                &plenty_shell::files::Pick::Create(mime.into(), name.into()),
                move |got| {
                    then(got.is_some_and(|address| {
                        plenty_shell::files::write(p, &address, &bytes).is_ok()
                    }))
                },
            );
    }
    fn nearby(&self) -> Option<(String, String)> {
        let host = plenty_shell::net::local_address(self.0)?.to_string();
        Some((host, plenty_shell::phone::package(self.0)?))
    }
    fn pick_file(&self, mime: &str, then: Box<dyn FnOnce(Option<Vec<u8>>) + Send>) {
        let p = self.0;
        let _ = plenty_shell::files::pick(
            p,
            &plenty_shell::files::Pick::Open(mime.into()),
            move |got| then(got.and_then(|address| plenty_shell::files::read(p, &address).ok())),
        );
    }
    fn pick_picture(&self, then: crate::PixelsThen) {
        let p = self.0;
        let _ = plenty_shell::files::pick(p, &plenty_shell::files::Pick::Image, move |got| {
            then(
                got.and_then(|address| plenty_shell::files::read(p, &address).ok())
                    .and_then(|b| picture_of(&b)),
            )
        });
    }
    fn pick_pdf_page(&self, then: crate::PixelsThen) {
        let p = self.0;
        let _ = plenty_shell::files::pick(
            p,
            &plenty_shell::files::Pick::Open("application/pdf".into()),
            move |got| {
                then(
                    got.and_then(|address| plenty_shell::pdf::page(p, &address, 0, 1600).ok())
                        .map(|pic| (pic.width, pic.height, pic.pixels)),
                )
            },
        );
    }
    fn handed_picture(&self) -> Option<(u32, u32, Vec<u32>)> {
        static TAKEN: AtomicBool = AtomicBool::new(false);
        if TAKEN.swap(true, Ordering::SeqCst) && !plenty_shell::widget::took_new_intent(self.0) {
            return None;
        }
        let file = plenty_shell::inbound::handed(self.0).into_iter().next()?;
        if file.mime == "application/pdf" {
            return plenty_shell::pdf::page(self.0, &file.address, 0, 1600)
                .ok()
                .map(|p| (p.width, p.height, p.pixels));
        }
        if !file.mime.starts_with("image/") {
            return None;
        }
        let bytes = plenty_shell::inbound::read_handed(self.0, &file, 30 * 1024 * 1024).ok()?;
        picture_of(&bytes)
    }
    fn has_nfc(&self) -> bool {
        plenty_shell::nfc::has_nfc(self.0)
    }
    fn nfc_on(&self) -> bool {
        plenty_shell::nfc::available(self.0)
    }
    fn nfc_reading(&self, on: bool) {
        let _ = if on {
            plenty_shell::nfc::start_reading(self.0)
        } else {
            plenty_shell::nfc::stop_reading(self.0)
        };
    }
    fn nfc_tag(&self) -> Option<crate::Tag> {
        let t = plenty_shell::nfc::take_tag(self.0)?;
        Some(crate::Tag {
            kind: t.kind,
            size: t.size,
            used: t.used,
            writable: t.writable,
            ndef: t.ndef,
        })
    }
    fn nfc_opened_with(&self) -> Option<Vec<u8>> {
        plenty_shell::nfc::opened_with_message(self.0)
    }
    fn nfc_write(&self, ndef: &[u8], lock: bool) {
        let _ = plenty_shell::nfc::write_message(self.0, ndef, lock);
    }
    fn nfc_outcome(&self) -> (i32, String) {
        let o = plenty_shell::nfc::write_outcome(self.0);
        let state = match o {
            plenty_shell::nfc::Outcome::Waiting => 0,
            plenty_shell::nfc::Outcome::Written { .. } => 1,
            _ => 2,
        };
        (state, o.words())
    }
    fn nfc_cancel(&self) {
        plenty_shell::nfc::cancel(self.0);
    }
    fn add_wifi(&self, ssid: &str, password: &str, security: &str, hidden: bool) -> bool {
        plenty_shell::handoff::wifi(self.0, ssid, password, security, hidden)
    }
    fn add_contact(
        &self,
        name: &str,
        mobile: &str,
        email: &str,
        work: &str,
        address: &str,
    ) -> bool {
        plenty_shell::handoff::contact(self.0, name, mobile, email, work, address)
    }
    fn add_event(
        &self,
        title: &str,
        start: i64,
        end: i64,
        all_day: bool,
        place: &str,
        notes: &str,
    ) -> bool {
        plenty_shell::handoff::event(self.0, title, start, end, all_day, place, notes)
    }
    fn fetch(&self, url: &str, agent: &str) -> Result<String, String> {
        let limits = plenty_sync::http::FetchLimits {
            connect: std::time::Duration::from_secs(5),
            total: std::time::Duration::from_secs(10),
            max_bytes: 2 * 1024 * 1024,
        };
        plenty_sync::http::fetch_limited(url, limits, &[("User-Agent", agent)])
            .map(|b| String::from_utf8_lossy(&b).to_string())
            .map_err(|e| e.to_string())
    }
    fn keep_on(&self, on: bool) {
        let _ = plenty_shell::screen::keep_on(self.0, on);
    }
    fn brightness(&self, level: Option<f32>) {
        let _ = plenty_shell::screen::brightness(self.0, level);
    }
    fn phone_dark(&self) -> bool {
        plenty_shell::screen::phone_dark(self.0)
    }
    fn country(&self) -> String {
        plenty_shell::phone::country(self.0).unwrap_or_else(|| "AU".into())
    }
    fn client(&self) -> Option<Arc<Client>> {
        client(self.0)
    }
    fn join_link_opened(&self) -> Option<String> {
        plenty_shell::widget::opened_link(self.0, "plentyconnect")
    }
    fn join_host(&self) -> Option<Rc<dyn plenty_ui::join_start::Host>> {
        let p: &'static ShellPhone = self.0;
        let host = plenty_shell::join::ShellJoin::new(
            p,
            &w("app_name"),
            move || client(p).is_some_and(|c| c.is_joined() && !c.needs_rejoin()),
            move |link, _now| {
                let c = client(p).ok_or_else(|| w("plenty_connect_bad_link"))?;
                let name = plenty_shell::phone::device_name(p);
                c.join(&link, &name, None).map_err(|e| e.message)?;
                let _ = slint::invoke_from_event_loop(|| {
                    let Some(win) = crate::window() else { return };
                    crate::with_state(|st, phone| crate::joined_now(&win, st, phone));
                });
                Ok(())
            },
        )
        .with_syncs(vec![w("cs_syncs")]);
        Some(Rc::new(host))
    }
    fn about_phone(&self) -> (String, i32, String) {
        let sdk = plenty_shell::phone::sdk(self.0);
        (
            crate::android_version(sdk),
            sdk,
            plenty_shell::phone::device_name(self.0),
        )
    }
    fn clear_sent(&self) {
        plenty_shell::privacy_round::clear_sent();
    }
    fn privacy_apply(&self, shared: &plenty_ui::shared::Shared) -> Option<String> {
        privacy_on(self.0, shared)
    }
    fn privacy(&self, now: i64) -> plenty_ui::privacy::Privacy {
        let offset = jiff::Timestamp::from_millisecond(now)
            .map(|t| {
                i64::from(
                    t.to_zoned(codescanner_logic::phone::tz(self))
                        .offset()
                        .seconds(),
                ) * 1000
            })
            .unwrap_or(0);
        plenty_shell::privacy_round::privacy(
            plenty_shell::privacy_round::online_pieces(true),
            plenty_shell::privacy_round::genuine(self.0),
            now,
            offset,
        )
    }
    fn device_name(&self) -> String {
        plenty_shell::phone::device_name(self.0)
    }
    fn backup_to_folder(&self, k: &Kept, tree: &str) -> Result<(), String> {
        backup_to_tree(self.0, k, tree)
    }
    fn ask_fingerprint(&self, then: Box<dyn FnOnce(bool) + Send>) {
        let title = w("app_name");
        let cancel = w("cs_cancel");
        let _ = plenty_shell::biometric::ask(self.0, &title, &cancel, move |a| {
            then(matches!(a, plenty_shell::biometric::Answer::Yes))
        });
    }
    fn add_widget(&self, which: &str) -> bool {
        plenty_shell::widget::can_pin(self.0)
            && plenty_shell::widget::request_pin(
                self.0,
                if which == "scan" { SCAN } else { FAVOURITE },
            )
    }
    fn opened_at(&self) -> Option<String> {
        static FIRST: AtomicBool = AtomicBool::new(true);
        if !FIRST.swap(false, Ordering::SeqCst) && !plenty_shell::widget::took_new_intent(self.0) {
            return None;
        }
        // text shared in from another app (Share, or `am start` with a SEND of plain text) comes with the same new
        // intent: kept for `handed_text`
        if let Some(t) = plenty_shell::widget::opened_text(self.0) {
            if let Ok(mut h) = HANDED.lock() {
                *h = Some(t);
            }
        }
        // debug builds only (release builds don't read it): the mail subject of the share names the code kind to pretend
        if is_test_build(self.0) {
            if let Ok(mut f) = HANDED_FORMAT.lock() {
                *f = plenty_shell::widget::opened_subject(self.0);
            }
        }
        plenty_shell::nfc::opened_with(self.0, codescanner_logic::APP)
            .or_else(|| plenty_shell::widget::opened_at(self.0, &[]))
    }
    fn handed_format(&self) -> Option<String> {
        if is_test_build(self.0) {
            HANDED_FORMAT.lock().ok().and_then(|mut f| f.take())
        } else {
            None
        }
    }
    fn handed_text(&self) -> Option<String> {
        HANDED.lock().ok().and_then(|mut h| h.take())
    }
    fn other_sync_status(&self) -> Option<plenty_ui::settings::OtherSync> {
        let keep = sync_keep(self.0)?;
        let now = crate::now_ms();
        let s = keep.status();
        let paired = keep
            .pairs(now)
            .into_iter()
            .map(|p| plenty_ui::settings::Paired {
                last: s.pair_sync.get(&p.id).copied().unwrap_or(0),
                problem: s.pair_problem.get(&p.id).cloned(),
                name: p.name,
            })
            .collect();
        Some(plenty_ui::settings::OtherSync {
            app: w("app_name"),
            phone: true,
            folder: false,
            paired,
            running: plenty_sync::phone::runner::running(&keep),
            folder_name: None,
            lock: keep.lock().name().into(),
            folder_last: 0,
            folder_problem: None,
            every: 60,
            now,
        })
    }
    fn pair(
        &self,
        scanned: Option<String>,
        show: Box<dyn Fn(String) + Send + Sync>,
        check: Box<dyn Fn(String, String) -> bool + Send + Sync>,
        stop: Arc<AtomicBool>,
        then: Box<dyn FnOnce(Result<String, String>) + Send>,
    ) {
        use plenty_sync::phone::runner::{pair_scan, pair_show, PairProblem};
        let p: &'static ShellPhone = self.0;
        std::thread::spawn(move || {
            let (Some(keep), Ok(wifi)) = (sync_keep(p), plenty_shell::nearby::Wifi::new(p)) else {
                then(Err(w("plenty_sync_no_wifi")));
                return;
            };
            let name = plenty_shell::phone::device_name(p);
            let ask = |n: &str, c: &str| check(n.to_string(), c.to_string());
            let now = crate::now_ms;
            let r = match scanned {
                Some(text) => pair_scan(
                    &keep,
                    codescanner_logic::devices::APP,
                    &name,
                    &wifi,
                    &text,
                    &ask,
                    &now,
                ),
                None => pair_show(
                    &keep,
                    codescanner_logic::devices::APP,
                    &name,
                    &wifi,
                    &|l| show(l.to_string()),
                    &ask,
                    &stop,
                    &now,
                ),
            };
            then(
                r.map(|n| {
                    if n.is_empty() {
                        w("plenty_sync_phone")
                    } else {
                        n
                    }
                })
                .map_err(|e| match e {
                    PairProblem::NoWifi => w("plenty_sync_no_wifi"),
                    PairProblem::NotACode => w("plenty_sync_not_a_code"),
                    PairProblem::OtherApp(a) => {
                        codescanner_logic::fill("plenty_sync_other_app", &[&a])
                    }
                    PairProblem::CantConnect => w("plenty_sync_cant_connect"),
                    PairProblem::Itself => w("plenty_sync_itself"),
                    PairProblem::Stopped => String::new(),
                    PairProblem::NotPaired => w("plenty_sync_not_paired"),
                }),
            );
        });
    }
    fn other_sync(&self, manual: bool, then: Box<dyn FnOnce(Option<String>) + Send>) {
        let p: &'static ShellPhone = self.0;
        std::thread::spawn(move || {
            let ran = other_sync_here(
                p,
                if manual {
                    plenty_sync::phone::runner::NOW_MS
                } else {
                    plenty_sync::phone::runner::BACKGROUND_MS
                },
                manual,
            );
            then(ran.problem);
        });
    }
    fn scan_code(&self, prompt: &str, then: Box<dyn FnOnce(Option<String>) + Send>) {
        let _ = plenty_shell::files::pick(
            self.0,
            &plenty_shell::files::Pick::Code(prompt.into()),
            then,
        );
    }
    fn unpair(&self, row: usize) {
        if let Some(keep) = sync_keep(self.0) {
            if let Some(p) = keep.pairs(crate::now_ms()).into_iter().nth(row) {
                keep.remove_pair(&p.id, true, crate::now_ms());
            }
        }
    }
    fn pick_folder(&self, then: Box<dyn FnOnce(Option<String>) + Send>) {
        let _ = plenty_shell::files::pick(self.0, &plenty_shell::files::Pick::Folder, move |got| {
            then(got)
        });
    }
}

/// A backup into the folder the person picked (Android's document tree), keeping the newest 7 there.
fn backup_to_tree(p: &ShellPhone, k: &Kept, tree: &str) -> Result<(), String> {
    use plenty_sync::phone::folder::Folder;
    use std::io::Write;
    let android = Android(p);
    let bytes = codescanner_logic::data::backup(k, &android)?;
    let folder = plenty_shell::files::TreeFolder::new(p, tree);
    let name = codescanner_logic::data::backup_name(&android);
    let mut out = folder.write(None, &name).map_err(|e| e.to_string())?;
    out.write_all(&bytes).map_err(|e| e.to_string())?;
    drop(out);
    let mut names: Vec<String> = folder
        .list(None)
        .map_err(|e| e.to_string())?
        .into_iter()
        .map(|l| l.name)
        .filter(|n| n.starts_with("plenty-codescanner-") && n.ends_with(".zip"))
        .collect();
    names.sort();
    while names.len() > 7 {
        let old = names.remove(0);
        let _ = folder.remove(None, &old);
    }
    Ok(())
}

/// Other ways to sync's place (`<no-backup>/plenty_sync`), made once.
fn sync_keep(p: &ShellPhone) -> Option<Arc<plenty_sync::phone::keep::Keep>> {
    static KEEP: OnceLock<Arc<plenty_sync::phone::keep::Keep>> = OnceLock::new();
    if let Some(k) = KEEP.get() {
        return Some(k.clone());
    }
    let dir = p.no_backup()?.join("plenty_sync");
    let sealer = plenty_shell::secret::KeystoreSealer::sync(p).ok()?;
    let keep = plenty_sync::phone::keep::Keep::new(dir, Box::new(sealer));
    Some(KEEP.get_or_init(|| Arc::new(keep)).clone())
}

/// One sync with the paired phones, here and now; then the next one is set.
fn other_sync_here(
    p: &ShellPhone,
    listen_ms: i64,
    manual: bool,
) -> plenty_sync::phone::runner::Ran {
    use plenty_sync::phone::runner::{self, App};
    let (Some(keep), Ok(wifi)) = (sync_keep(p), plenty_shell::nearby::Wifi::new(p)) else {
        return runner::Ran::default();
    };
    let Ok(_one) = HOOKS.lock() else {
        return runner::Ran::default();
    };
    let Some(k) = kept(p) else {
        return runner::Ran::default();
    };
    let joined = client(p).is_some_and(|c| c.is_joined());
    let store = codescanner_logic::devices::Phones {
        store: &k.store,
        joined,
    };
    let name = plenty_shell::phone::device_name(p);
    let app = App {
        app: codescanner_logic::devices::APP,
        name: &name,
        collections: vec![codescanner_logic::COLLECTION.to_string()],
        store: &store,
        phone: true,
        folder: false,
        files: false,
    };
    let open = |_: &str| -> Option<Box<dyn plenty_sync::phone::folder::Folder>> { None };
    let ran = runner::run(
        &keep,
        &app,
        &wifi,
        &open,
        &|| None,
        listen_ms,
        manual,
        &crate::now_ms,
    );
    if keep.is_set_up(crate::now_ms()) {
        let _ = plenty_shell::background::schedule(
            p,
            codescanner_logic::devices::JOB,
            plenty_shell::background::When::Once(codescanner_logic::devices::next_in(
                crate::now_ms(),
                60,
            )),
            false,
        );
    }
    ran
}

/// Background jobs: Plenty Connect's sync, Other ways to sync, and a backup a day.
/// The privacy round (Plenty Core 0.33.0): Code Scanner goes online (lookups, Plenty Connect) and shares files, so
/// every online piece.
fn privacy_on(p: &ShellPhone, shared: &plenty_ui::shared::Shared) -> Option<String> {
    plenty_shell::privacy_round::start(p.files(), plenty_shell::privacy_round::online_pieces(true));
    plenty_shell::privacy_round::apply(shared)
}

fn background_hook(job: &str, p: &ShellPhone) -> bool {
    // the privacy round before a background job (offline mode, the proxy, What this app sent)
    if let Some(k) = kept(p) {
        let _ = privacy_on(p, &plenty_ui::shared::Shared::from_prefs(&k.state.shared));
    }
    if job == codescanner_logic::devices::JOB {
        let _ = other_sync_here(p, plenty_sync::phone::runner::BACKGROUND_MS, false);
        return true;
    }
    if job.starts_with(jobs::SYNC) {
        let Ok(_one) = HOOKS.lock() else { return false };
        if let (Some(c), Some(mut k)) = (client(p).filter(|c| c.is_joined()), kept(p)) {
            let _ = sync::round(&c, &mut k, &Android(p));
        }
    }
    if let (Some(k), Some(files)) = (kept(p), p.files()) {
        let dir = files.join("rust").join("backups");
        let last = std::fs::read_dir(&dir)
            .ok()
            .and_then(|d| {
                d.filter_map(|e| e.ok()?.metadata().ok()?.modified().ok())
                    .max()
            })
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| d.as_millis() as i64)
            .unwrap_or(0);
        if codescanner_logic::data::backup_due(last, crate::now_ms()) {
            let _ = codescanner_logic::data::daily_backup(&k, &Android(p), &dir);
            if !k.state.backup_tree.is_empty() {
                let _ = backup_to_tree(p, &k, &k.state.backup_tree);
            }
        }
    }
    true
}

fn notification_hook(_action: &str, _note: i32, _p: &ShellPhone) {}

/// The widgets (§5.18): Favourite code (its name; a tap shows it full screen) and Scan (a tap opens Scan).
fn widget_hook(
    widget: i32,
    _tap: Option<&str>,
    p: &ShellPhone,
) -> Option<plenty_shell::widget::WidgetView> {
    let provider = plenty_shell::widget::provider_of(p, widget).unwrap_or_default();
    let view = plenty_shell::widget::WidgetView::new("cs_widget_live");
    if provider == SCAN {
        return Some(
            view.text("cs_w_title", &w("cs_tab_scan"))
                .open("cs_w_box", "scan"),
        );
    }
    let k = kept(p)?;
    let pick = if k.state.widget_code.is_empty() {
        k.codes()
            .into_iter()
            .find(|(_, c)| c.favourite && !c.private)
    } else {
        k.code(&k.state.widget_code)
            .map(|c| (k.state.widget_code.clone(), c))
            .filter(|(_, c)| !c.private)
    };
    Some(match pick {
        Some((id, c)) => view
            .text("cs_w_title", &c.title)
            .open("cs_w_box", &format!("code/{id}")),
        None => view
            .text("cs_w_title", &w("cs_widget_empty"))
            .open("cs_w_box", "scan"),
    })
}

fn door_hook(_p: &ShellPhone) -> Option<Box<dyn plenty_sync::family::Door + '_>> {
    None
}

// The name android-activity's NativeActivity looks for (reviewed: it only starts the app).
#[allow(unsafe_code)]
#[no_mangle]
fn android_main(app: slint::android::AndroidApp) {
    let app2 = app.clone();
    if slint::android::init(app).is_err() {
        return;
    }
    let Ok(phone) = ShellPhone::kept(&app2) else {
        return;
    };
    if let Ok(win) = CodesWindow::new() {
        crate::run(&win, Rc::new(Android(phone)));
        let _ = win.run();
    }
}

plenty_shell::app_hooks! {
    background: background_hook,
    door: door_hook,
    notification: notification_hook,
    widget: widget_hook,
}
