//! Plenty Core's Settings pages as Codes fills them (Plenty Connect, Backups, Permissions, Make it yours with the
//! widgets, Other ways to sync and pairing), and Your data's own rows (Bring in a CSV, Export History as CSV, count
//! lists as CSV, Export as JSON).

use codescanner_logic::phone::jobs;
use codescanner_logic::{data, fill, w};
use plenty_ui::settings::{Page, Row, Section};
use slint::ComponentHandle;

use crate::{prefix, AppPhone, CodesWindow, Ui};

/// Pairing: stops the code being shown, and the person's answer to "Check the code".
#[derive(Default)]
pub struct Pairing {
    /// Stops showing the code.
    pub stop: Option<std::sync::Arc<std::sync::atomic::AtomicBool>>,
    /// The answer to "Check the code".
    pub answer: Option<std::sync::mpsc::Sender<bool>>,
    /// A sync or a pairing is running.
    pub running: bool,
}

/// Your data's own actions; true when it was one of them.
pub fn data_action(win: &CodesWindow, st: &mut Ui, phone: &dyn AppPhone, id: &str) -> bool {
    match id {
        "backup_now" | "choose_export" => match data::backup(&st.k, phone) {
            Ok(zip) => {
                let _ =
                    phone.share_files(&[(data::backup_name(phone), "application/zip".into(), zip)]);
            }
            Err(e) => crate::say(win, &e, false),
        },
        "cs_export_json" => {
            let json = data::json_export(&st.k).into_bytes();
            let _ = phone.share_files(&[("codes.json".into(), "application/json".into(), json)]);
        }
        "cs_export_history" => {
            let csv = data::history_csv(&st.k, phone).into_bytes();
            let _ = phone.share_files(&[("codes-history.csv".into(), "text/csv".into(), csv)]);
        }
        "cs_export_counts" => {
            let files: Vec<(String, String, Vec<u8>)> = data::counts_csv(&st.k)
                .into_iter()
                .map(|(n, t)| (n, "text/csv".into(), t.into_bytes()))
                .collect();
            let _ = phone.share_files(&files);
        }
        "choose_import" | "cs_import_csv" | "cs_import_json" => pick_in(win, phone, id),
        _ => return false,
    }
    true
}

/// A file the person picks, brought in as `kind` says (a CSV, a JSON export, or a backup).
fn pick_in(win: &CodesWindow, phone: &dyn AppPhone, kind: &str) {
    let weak = win.as_weak();
    let kind = kind.to_string();
    phone.pick_file(
        if kind == "cs_import_csv" {
            "text/*"
        } else {
            "*/*"
        },
        Box::new(move |got| {
            let _ = slint::invoke_from_event_loop(move || {
                let (Some(win), Some(bytes)) = (weak.upgrade(), got) else {
                    return;
                };
                crate::with_state(|st, phone| take_in(&win, st, phone, &kind, &bytes));
            });
        }),
    );
}

/// A file (or what a device nearby sent) brought in: a CSV, a backup (a zip), or a JSON export.
fn take_in(win: &CodesWindow, st: &mut Ui, phone: &dyn AppPhone, kind: &str, bytes: &[u8]) {
    let said = if kind == "cs_import_csv" {
        let text = String::from_utf8_lossy(bytes).to_string();
        let n = data::csv_import(&mut st.k, phone, &prefix(phone), &text, 0, true);
        fill("cs_kept_n", &[&n.to_string()])
    } else if bytes.starts_with(b"PK") {
        match data::restore(&mut st.k, phone, bytes) {
            Ok(n) => fill("cs_restored", &[&n.to_string()]),
            Err(e) => e,
        }
    } else {
        data::json_import(&mut st.k, phone, &String::from_utf8_lossy(bytes))
    };
    crate::say(win, &said, false);
    crate::refresh(win, st, phone);
}

/// Transfer between devices' buttons and Your data's What's stored (Plenty Core 0.32.0's `Tapped::Move`): each does
/// what it says (four of them did nothing before).
pub fn moved(win: &CodesWindow, st: &mut Ui, phone: &dyn AppPhone, m: plenty_ui::transfer::Move) {
    use plenty_ui::transfer::Move;
    match m {
        Move::Save => match data::backup(&st.k, phone) {
            Ok(zip) => phone.save_file(
                &data::backup_name(phone),
                "application/zip",
                zip,
                Box::new(|ok| {
                    crate::later(move |win, _st, _phone| {
                        if ok {
                            crate::say(win, &w("cs_move_saved"), false);
                        }
                    });
                }),
            ),
            Err(e) => crate::say(win, &e, false),
        },
        Move::Share => match data::backup(&st.k, phone) {
            Ok(zip) => {
                if let Err(e) =
                    phone.share_files(&[(data::backup_name(phone), "application/zip".into(), zip)])
                {
                    crate::say(win, &e, false);
                }
            }
            Err(e) => crate::say(win, &e, false),
        },
        Move::FromFile => pick_in(win, phone, "choose_import"),
        Move::Nearby => send_nearby(win, st, phone),
        Move::Scan => phone.scan_code(
            &w("plenty_move_scan"),
            Box::new(|code| {
                let Some(code) = code else { return };
                crate::later(move |win, _st, _phone| receive_nearby(win, &code));
            }),
        ),
        Move::WhatsStored => {
            let own = vec![
                fill("cs_stored_codes", &[&st.k.codes().len().to_string()]),
                fill("cs_stored_folders", &[&st.k.folders().len().to_string()]),
                fill("cs_stored_counts", &[&st.k.counts().len().to_string()]),
                fill("cs_stored_bin", &[&st.k.bin().len().to_string()]),
            ];
            let dir = phone.data_dir();
            let (title, text) = plenty_ui::transfer::whats_stored(dir.as_deref(), &own);
            crate::ask(win, st, "stored", &title, &text, &w("ok"), false);
            win.set_ask_no(slint::SharedString::new());
        }
    }
}

/// Send to a device nearby: everything offered once over the Wi-Fi, its code shown for the other device to scan.
fn send_nearby(win: &CodesWindow, st: &Ui, phone: &dyn AppPhone) {
    let Some((host, package)) = phone.nearby() else {
        crate::say(win, &w("plenty_move_no_wifi"), false);
        return;
    };
    let zip = match data::backup(&st.k, phone) {
        Ok(z) => z,
        Err(e) => {
            crate::say(win, &e, false);
            return;
        }
    };
    let app = w("app_home_name");
    match codescanner_logic::plenty_backup::lan::send(&host, &package, &app, zip) {
        Ok((offer, sender)) => {
            win.set_qr_title(w("plenty_move_nearby").into());
            if let Some((wd, ht, px)) = plenty_ui::qr::rgba(&offer.link(), 6) {
                let buf =
                    slint::SharedPixelBuffer::<slint::Rgba8Pixel>::clone_from_slice(&px, wd, ht);
                win.set_qr_code(slint::Image::from_rgba8(buf));
            }
            win.set_qr_hint(fill("plenty_move_nearby_hint", &[&app]).into());
            win.set_dialog(12);
            std::thread::spawn(move || {
                let sent = sender.join().unwrap_or(false);
                crate::later(move |win, _st, _phone| {
                    if win.get_dialog() == 12
                        && win.get_qr_title().as_str() == w("plenty_move_nearby")
                    {
                        win.set_dialog(0);
                    }
                    if sent {
                        crate::say(win, &w("plenty_move_nearby_done"), false);
                    }
                });
            });
        }
        Err(_) => crate::say(win, &w("plenty_move_no_wifi"), false),
    }
}

/// Scan another device's code: what it offers, fetched over the Wi-Fi and brought in as a backup would be.
fn receive_nearby(win: &CodesWindow, code: &str) {
    let Some(offer) = codescanner_logic::plenty_backup::lan::Offer::parse(code.trim()) else {
        crate::say(win, &w("cs_move_failed"), false);
        return;
    };
    crate::say(win, &w("cs_move_receiving"), false);
    std::thread::spawn(move || {
        let mut got = Vec::new();
        let ok = codescanner_logic::plenty_backup::lan::receive(&offer, &mut got).is_ok();
        crate::later(move |win, st, phone| {
            if ok && !got.is_empty() {
                take_in(win, st, phone, "choose_import", &got);
            } else {
                crate::say(win, &w("cs_move_failed"), false);
            }
        });
    });
}

/// Your data's own section (handover §7.7).
pub fn your_data() -> Vec<Section> {
    use plenty_ui::settings::make::{action, section};
    vec![section(
        Some(&w("cs_other_apps_files")),
        vec![
            action(
                &w("cs_import_csv"),
                Some(&w("cs_import_csv_info")),
                "cs_import_csv",
                None,
                false,
            ),
            action(&w("cs_import_json"), None, "cs_import_json", None, false),
            action(
                &w("cs_export_history"),
                None,
                "cs_export_history",
                None,
                false,
            ),
            action(
                &w("cs_export_counts"),
                None,
                "cs_export_counts",
                None,
                false,
            ),
            action(&w("cs_export_json"), None, "cs_export_json", None, false),
        ],
    )]
}

/// Make it yours with Codes' widgets.
pub fn make_it_yours(st: &Ui) -> Page {
    let mut app = codescanner_logic::pages::app();
    app.widgets = widgets();
    plenty_ui::settings::make_it_yours_with(
        &st.shared.choices,
        &app,
        st.shared.choices.bar.unwrap_or(crate::BAR),
        st.shared.choices.accent.unwrap_or(crate::ACCENT),
        Vec::new(),
    )
}

/// Make it yours' widget rows (§7.9).
pub fn widgets() -> Vec<Row> {
    use plenty_ui::settings::make::{action, note};
    vec![
        action(
            &w("cs_widget_favourite"),
            None,
            "cs_widget_favourite",
            None,
            false,
        ),
        action(&w("cs_widget_scan"), None, "cs_widget_scan", None, false),
        action(
            &w("cs_tile_add"),
            Some(&w("cs_tile_line")),
            "add_tile",
            None,
            false,
        ),
        note(&w("cs_shortcuts_line")),
    ]
}

/// The backup folder.
pub fn pick_backup_folder(win: &CodesWindow, phone: &dyn AppPhone) {
    let weak = win.as_weak();
    phone.pick_folder(Box::new(move |got| {
        let _ = slint::invoke_from_event_loop(move || {
            let (Some(win), Some(tree)) = (weak.upgrade(), got) else {
                return;
            };
            crate::with_state(|st, phone| {
                st.k.state.backup_tree = tree.clone();
                let _ = st.k.save();
                let said = match phone.backup_to_folder(&st.k, &tree) {
                    Ok(()) => w("cs_backup_folder_set"),
                    Err(e) => e,
                };
                crate::say(&win, &said, false);
                crate::show_settings(&win, st, phone);
            });
        });
    }));
}

/// "Leave Plenty Connect?"
pub fn leave_ask(win: &CodesWindow, st: &mut Ui, all: bool) {
    let (title, text) = if all {
        (
            w("plenty_connect_leave_all"),
            w("plenty_connect_leave_all_info"),
        )
    } else {
        (
            w("plenty_connect_leave"),
            w("plenty_connect_leave_one_confirm").replace("%1$s", &w("plenty_connect")),
        )
    };
    crate::ask(
        win,
        st,
        if all { "leave_all" } else { "leave_one" },
        &title,
        &text,
        &title,
        true,
    );
}

/// Leaves the server (away from the screen), then says so. What's on this phone stays.
pub fn leave(win: &CodesWindow, phone: &dyn AppPhone, all: bool) {
    let Some(c) = phone.client() else {
        return;
    };
    let weak = win.as_weak();
    std::thread::spawn(move || {
        let r = c.leave(all).map_err(|e| e.message);
        let _ = slint::invoke_from_event_loop(move || {
            let Some(win) = weak.upgrade() else {
                return;
            };
            crate::with_state(|st, phone| {
                if r.is_ok() {
                    phone.every(jobs::SYNC, 0);
                    st.k.state.person.clear();
                    let _ = st.k.save();
                }
                let said = r
                    .map(|_| w("plenty_connect_left_keep"))
                    .unwrap_or_else(|e| e);
                crate::say(&win, &said, false);
                crate::show_settings(&win, st, phone);
            });
        });
    });
}

/// Settings › Plenty Connect: Plenty Core's page, filled from the client.
pub fn connect_page(phone: &dyn AppPhone) -> Page {
    use plenty_ui::settings::{Connect, Encrypted, SyncNow};
    let c = phone.client();
    let joined = c.as_ref().is_some_and(|c| c.is_joined());
    let info = phone
        .data_dir()
        .map(|d| codescanner_logic::keep::SyncInfo::read(&d))
        .unwrap_or_default();
    let encrypted = match c.as_ref() {
        Some(c) if c.needs_rejoin() => Encrypted::Rejoin,
        Some(c) if c.is_key_checked() => Encrypted::Yes,
        Some(c) if c.is_encrypted() => Encrypted::Unchecked,
        _ => Encrypted::No,
    };
    let mut p = plenty_ui::settings::connect(&Connect {
        description: None,
        note: Some(w("cs_connect_note")),
        joined,
        needs_rejoin: c.as_ref().is_some_and(|c| c.needs_rejoin()),
        server: c.as_ref().and_then(|c| c.server_name()),
        person: c.as_ref().and_then(|c| c.person_name()),
        device: c.as_ref().and_then(|c| c.device_name()),
        home: c.as_ref().and_then(|c| c.home()),
        away: c.as_ref().and_then(|c| c.away()),
        encrypted,
        last_sync: info.last,
        now: phone.now(),
        last_problem: Some(info.problem).filter(|p| !p.is_empty()),
        sync_now: SyncNow::Idle,
        waiting_for: None,
        every: if info.minutes > 0 { info.minutes } else { 15 },
        kinds: Vec::new(),
        stays_here: Vec::new(),
        welcome_back: None,
    });
    for s in &mut p.sections {
        s.rows
            .retain(|r| !matches!(r, Row::Action { id: "scan", .. }));
    }
    p.sections.retain(|s| !s.rows.is_empty());
    p
}

/// Settings › Backups: a backup a day, the newest 7 kept, a second copy in a folder the person picks, Back up now.
pub fn backups_page(st: &Ui, phone: &dyn AppPhone) -> Page {
    let last = phone
        .data_dir()
        .and_then(|d| std::fs::read_dir(d.join("backups")).ok())
        .and_then(|d| {
            d.filter_map(|e| e.ok()?.metadata().ok()?.modified().ok())
                .max()
        })
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0);
    let tree = &st.k.state.backup_tree;
    let mut p = plenty_ui::settings::backups(&plenty_ui::settings::Backups {
        folder: (!tree.is_empty()).then(|| w("cs_picked_folder")),
        every: "DAILY".into(),
        password: false,
        joined: false,
        to_connect: false,
        last,
        now: phone.now(),
        problem: None,
        keep: 7,
    });
    for s in &mut p.sections {
        s.rows.retain(|r| matches!(r, Row::Action { .. }));
    }
    p
}

/// Settings › Permissions: the camera (and NFC's own switch, which is Android's).
pub fn permissions_page(phone: &dyn AppPhone) -> Page {
    plenty_ui::settings::permissions(
        &[plenty_ui::settings::Need {
            id: "camera",
            title: w("plenty_perm_camera"),
            why: w("cs_camera_why"),
            allowed: phone.camera_allowed(),
        }],
        if phone.has_nfc() {
            vec![plenty_ui::settings::make::action(
                &w("cs_set_nfc"),
                Some(&w("cs_nfc_why")),
                "nfc",
                Some(&w(if phone.nfc_on() { "cs_on" } else { "cs_off" })),
                false,
            )]
        } else {
            Vec::new()
        },
    )
}

/// Other ways to sync's pages (Plenty Core's), or None.
pub fn other_sync_page(st: &Ui, phone: &dyn AppPhone, id: &str) -> Option<Page> {
    use plenty_ui::settings::{self, ids};
    if ![ids::OTHER_SYNC, settings::PHONE, "pair"].contains(&id) {
        return None;
    }
    let mut o = phone.other_sync_status()?;
    o.running = o.running || st.pairing.running;
    Some(match id {
        ids::OTHER_SYNC => settings::other_sync(&o),
        settings::PHONE => settings::phone_sync(&o),
        _ => settings::pair_page(&w("app_name")),
    })
}

/// Other ways to sync's actions; true when it was one of them.
pub fn other_sync_action(
    win: &CodesWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    id: &str,
    row: usize,
) -> bool {
    match id {
        "phone_sync_now" => sync_now(win, st, phone),
        "pair" => {
            st.nav.open("pair");
            crate::show_settings(win, st, phone);
        }
        "pair_show" => pair(st, phone, None),
        "pair_scan" => {
            phone.scan_code(
                &w("plenty_sync_scan_prompt"),
                Box::new(move |code| {
                    let Some(code) = code else { return };
                    crate::later(move |win, st, phone| {
                        crate::say(win, &w("plenty_sync_connecting"), false);
                        pair(st, phone, Some(code));
                    });
                }),
            );
        }
        "unpair" => {
            phone.unpair(row);
            crate::show_settings(win, st, phone);
        }
        _ => return false,
    }
    true
}

/// Sync now with the paired phones.
pub fn sync_now(win: &CodesWindow, st: &mut Ui, phone: &dyn AppPhone) {
    if st.pairing.running {
        return;
    }
    st.pairing.running = true;
    crate::say(win, &w("plenty_sync_syncing"), false);
    crate::show_settings(win, st, phone);
    phone.other_sync(
        true,
        Box::new(move |problem| {
            crate::later(move |win, st, phone| {
                st.pairing.running = false;
                crate::say(
                    win,
                    &problem.unwrap_or_else(|| w("plenty_sync_done")),
                    false,
                );
                if win.get_screen() == 1 {
                    crate::show_settings(win, st, phone);
                }
            });
        }),
    );
}

fn pair(st: &mut Ui, phone: &dyn AppPhone, scanned: Option<String>) {
    let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    if scanned.is_none() {
        if let Some(old) = st.pairing.stop.replace(stop.clone()) {
            old.store(true, std::sync::atomic::Ordering::Relaxed);
        }
    }
    let check: Box<dyn Fn(String, String) -> bool + Send + Sync> = Box::new(|name, code| {
        let (tx, rx) = std::sync::mpsc::channel::<bool>();
        crate::later(move |win, st, _phone| {
            st.pairing.answer = Some(tx);
            win.set_dialog(0);
            let (title, body, yes, no) = plenty_ui::settings::pair_check(&name, &code);
            crate::ask(win, st, "pair", &title, &body, &yes, false);
            win.set_ask_no(no.into());
        });
        rx.recv_timeout(std::time::Duration::from_secs(180))
            .unwrap_or(false)
    });
    phone.pair(
        scanned,
        Box::new(|link| {
            crate::later(move |win, _st, _phone| {
                win.set_qr_title(w("plenty_sync_pair_title").into());
                if let Some((wd, ht, px)) = plenty_ui::qr::rgba(&link, 6) {
                    let buf = slint::SharedPixelBuffer::<slint::Rgba8Pixel>::clone_from_slice(
                        &px, wd, ht,
                    );
                    win.set_qr_code(slint::Image::from_rgba8(buf));
                }
                win.set_qr_hint(fill("plenty_sync_qr_hint", &[&w("app_name")]).into());
                win.set_dialog(12);
            });
        }),
        check,
        stop,
        Box::new(|r| {
            crate::later(move |win, st, phone| {
                st.pairing.stop = None;
                st.pairing.answer = None;
                if win.get_dialog() == 12 {
                    win.set_dialog(0);
                }
                match r {
                    Ok(name) => {
                        if st.nav.stack.last().map(String::as_str) == Some("pair") {
                            st.nav.stack.pop();
                        }
                        crate::say(win, &fill("plenty_sync_paired_with", &[&name]), false);
                        crate::show_settings(win, st, phone);
                        sync_now(win, st, phone);
                    }
                    Err(problem) if problem.is_empty() => {}
                    Err(problem) => crate::say(win, &problem, false),
                }
            });
        }),
    );
}

/// The code was closed: nobody can use it any more.
pub fn code_closed(st: &mut Ui) {
    if let Some(stop) = st.pairing.stop.take() {
        stop.store(true, std::sync::atomic::Ordering::Relaxed);
    }
}

/// The answer to "Check the code".
pub fn pair_answered(st: &mut Ui, yes: bool) {
    if let Some(tx) = st.pairing.answer.take() {
        let _ = tx.send(yes);
    }
}
