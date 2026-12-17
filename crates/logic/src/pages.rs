//! Codes' Settings (design handover §7): the main page's own section (Scanning, Results, Making codes, NFC) in the
//! family order, those pages, Search sites and Saved styles, and the rows Codes adds to Privacy and security (the
//! private folder and Going online). Every other page is Plenty Core's.

use plenty_codes::make::{Format, ALL};
use plenty_ui::settings::make::{action, choice, note, opens, page, section, toggle};
use plenty_ui::settings::{App, Page, Row, Value};
use serde_json::Value as Json;

use crate::keep::Kept;
use crate::w;

/// Scanning.
pub const SCANNING: &str = "cs_scanning";
/// Results.
pub const RESULTS: &str = "cs_results";
/// Making codes.
pub const MAKING: &str = "cs_making";
/// NFC.
pub const NFC: &str = "cs_nfc";
/// Search sites.
pub const SITES: &str = "cs_sites";
/// Saved styles.
pub const STYLES: &str = "cs_styles";
/// Product lookups (Results › Product lookups): each site's own switch, the same ones as Privacy and security ›
/// Going online.
pub const LOOKUPS: &str = "cs_lookups";

/// The app, as Plenty Core's Settings sees it.
pub fn app() -> App {
    App {
        name: w("app_home_name"),
        description: w("cs_settings_line"),
        connect: true,
        other_sync: true,
        backups: true,
        bin: true,
        own: vec![section(
            Some(&w("app_home_name")),
            vec![
                opens(&w("cs_set_scanning"), "code-scan", SCANNING),
                opens(&w("cs_set_results"), "check", RESULTS),
                opens(&w("cs_set_making"), "edit", MAKING),
                opens(&w("cs_set_nfc"), "nfc", NFC),
            ],
        )],
        notifications: false,
        permissions: true,
        advanced: false,
        help_page: Some(crate::HELP.into()),
        version: crate::VERSION.into(),
        home_assistant: false,
        widgets: Vec::new(),
        bottom_bar: true,
        export: Default::default(),
    }
}

/// The crates and projects About thanks.
pub fn credits() -> Vec<String> {
    [
        "Plenty Core (GPL-3.0)",
        "Slint (GPL-3.0)",
        "rxing (Apache-2.0)",
        "psl (MIT or Apache-2.0)",
        "resvg and tiny-skia (MIT or Apache-2.0, BSD-3-Clause)",
        "jiff (MIT or Unlicense)",
        "serde and serde_json (MIT or Apache-2.0)",
        "csv (MIT or Unlicense)",
        "rusqlite and SQLite (MIT, public domain)",
        "Open Food Facts, Open Beauty Facts, Open Pet Food Facts, Open Products Facts (ODbL)",
        "Open Library",
        "MusicBrainz",
        "GS1 prefixes",
        "Ideas from Barcode Scanner by Atharok (ideas only, no code)",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect()
}

fn t(k: &Kept, title: &str, key: &'static str, info: Option<&str>) -> Row {
    toggle(&w(title), info.map(w).as_deref(), key, k.on(key), None)
}

fn texts(pairs: &[(&str, &str)]) -> Vec<(Value, String)> {
    pairs
        .iter()
        .map(|(v, words)| (Value::Text((*v).into()), w(words)))
        .collect()
}

fn chosen(k: &Kept, key: &str) -> Value {
    match k.setting(key) {
        Json::Number(n) => Value::Int(n.as_i64().unwrap_or(0)),
        Json::Bool(b) => Value::Bool(b),
        other => Value::Text(other.as_str().unwrap_or("").to_string()),
    }
}

/// The formats Codes looks for.
pub fn formats_on(k: &Kept) -> Vec<Format> {
    let list = k.setting("codes.scan.formats");
    let keys: Vec<&str> = list
        .as_array()
        .map(|a| a.iter().filter_map(Json::as_str).collect())
        .unwrap_or_default();
    ALL.iter()
        .copied()
        .filter(|f| keys.contains(&f.key()))
        .collect()
}

/// Codes' own pages, or None for Plenty Core's. `has_nfc`/`nfc_on`: the phone's NFC.
pub fn own_page(id: &str, k: &Kept, has_nfc: bool, nfc_on: bool) -> Option<Page> {
    Some(match id {
        SCANNING => {
            let on = formats_on(k);
            let kinds: Vec<Row> = ALL
                .iter()
                .map(|f| {
                    let name = if f.makeable() {
                        f.name().to_string()
                    } else {
                        crate::fill("cs_read_only", &[f.name()])
                    };
                    toggle(&name, None, f.key(), on.contains(f), None)
                })
                .collect();
            page(
                SCANNING,
                &w("cs_set_scanning"),
                &w("cs_scanning_line"),
                vec![
                    section(
                        Some(&w("cs_g_found")),
                        vec![
                            t(k, "cs_beep", "codes.scan.beep", None),
                            t(k, "cs_buzz", "codes.scan.buzz", None),
                            t(k, "cs_save_history", "codes.scan.save", None),
                            t(k, "cs_autocopy", "codes.scan.autocopy", None),
                            choice(
                                &w("cs_wait"),
                                None,
                                "codes.scan.wait",
                                texts(&[
                                    ("0.5", "cs_half_s"),
                                    ("1", "cs_1_s"),
                                    ("2", "cs_2_s"),
                                    ("3", "cs_3_s"),
                                ]),
                                chosen(k, "codes.scan.wait"),
                            ),
                        ],
                    ),
                    section(
                        Some(&w("cs_g_camera")),
                        vec![
                            choice(
                                &w("cs_opens_on"),
                                None,
                                "codes.start_tab",
                                texts(&[
                                    ("scan", "cs_tab_scan"),
                                    ("history", "cs_tab_history"),
                                    ("make", "cs_tab_make"),
                                ]),
                                chosen(k, "codes.start_tab"),
                            ),
                            choice(
                                &w("cs_camera"),
                                None,
                                "codes.scan.camera",
                                texts(&[("back", "cs_back"), ("front", "cs_front")]),
                                chosen(k, "codes.scan.camera"),
                            ),
                            t(k, "cs_keep_on", "codes.scan.keep_on", None),
                            t(k, "cs_torch_starts", "codes.scan.torch", None),
                        ],
                    ),
                    section(Some(&w("cs_g_look_for")), kinds),
                    section(
                        None,
                        vec![
                            t(k, "cs_inverted", "codes.scan.inverted", None),
                            t(
                                k,
                                "cs_harder",
                                "codes.scan.try_harder",
                                Some("cs_harder_info"),
                            ),
                        ],
                    ),
                    section(
                        Some(&w("cs_g_dups")),
                        vec![t(k, "cs_dup_warn", "codes.scan.dup_warn", None)],
                    ),
                ],
            )
        }
        RESULTS => page(
            RESULTS,
            &w("cs_set_results"),
            &w("cs_results_line"),
            vec![
                section(
                    Some(&w("cs_g_links")),
                    vec![
                        t(k, "cs_strip", "codes.links.strip_tracking", None),
                        action(
                            &w("cs_lookalike"),
                            Some(&w("cs_lookalike_info")),
                            "cs_always_on",
                            Some(&w("cs_always_on")),
                            false,
                        ),
                        t(k, "cs_ask_browser", "codes.links.ask_browser", None),
                    ],
                ),
                section(
                    Some(&w("cs_g_products")),
                    vec![
                        action(
                            &w("cs_lookups"),
                            Some(&w("cs_lookups_info")),
                            "cs_lookups_page",
                            Some(&crate::fill(
                                "cs_n_of_6_on",
                                &[&codescanner::settings::lookups_on(&k.settings)],
                            )),
                            false,
                        ),
                        t(k, "cs_pictures", "codes.lookup.pictures", None),
                        opens(&w("cs_set_sites"), "search", SITES),
                    ],
                ),
                section(
                    Some(&w("cs_g_other_apps")),
                    vec![choice(
                        &w("cs_ha_tags"),
                        Some(&w("cs_ha_tags_info")),
                        "codes.ha.mode",
                        texts(&[("ask", "cs_ask_first"), ("send", "cs_send_now")]),
                        chosen(k, "codes.ha.mode"),
                    )],
                ),
            ],
        ),
        MAKING => page(
            MAKING,
            &w("cs_set_making"),
            &w("cs_making_line"),
            vec![
                section(
                    Some(&w("cs_g_start_with")),
                    vec![
                        action(
                            &w("cs_fg"),
                            None,
                            "cs_fg",
                            Some(&k.text("codes.make.fg")),
                            false,
                        ),
                        action(
                            &w("cs_bg"),
                            None,
                            "cs_bg",
                            Some(&k.text("codes.make.bg")),
                            false,
                        ),
                        choice(
                            &w("cs_dots"),
                            None,
                            "codes.make.dots",
                            dots(),
                            chosen(k, "codes.make.dots"),
                        ),
                        choice(
                            &w("cs_corners"),
                            None,
                            "codes.make.corners",
                            corners(),
                            chosen(k, "codes.make.corners"),
                        ),
                        choice(
                            &w("cs_ecc"),
                            None,
                            "codes.make.ecc",
                            eccs(),
                            chosen(k, "codes.make.ecc"),
                        ),
                        choice(
                            &w("cs_margin"),
                            None,
                            "codes.make.margin",
                            (0..=10).map(|n| (Value::Int(n), n.to_string())).collect(),
                            chosen(k, "codes.make.margin"),
                        ),
                    ],
                ),
                section(
                    Some(&w("cs_g_saving")),
                    vec![
                        choice(
                            &w("cs_file_kind"),
                            None,
                            "codes.save.kind",
                            texts(&[
                                ("png", "cs_png"),
                                ("jpeg", "cs_jpeg"),
                                ("svg", "cs_svg"),
                                ("pdf", "cs_pdf"),
                            ]),
                            chosen(k, "codes.save.kind"),
                        ),
                        choice(
                            &w("cs_size"),
                            None,
                            "codes.save.size",
                            [512, 1024, 2048, 4096]
                                .iter()
                                .map(|n| (Value::Int(*n), crate::fill("cs_px", &[&n.to_string()])))
                                .collect(),
                            chosen(k, "codes.save.size"),
                        ),
                    ],
                ),
                section(
                    Some(&w("cs_g_yours")),
                    vec![
                        opens(&w("cs_set_styles"), "palette", STYLES),
                        action(&w("cs_my_card"), None, "cs_my_card", None, false),
                    ],
                ),
                section(
                    Some(&w("cs_g_labels")),
                    vec![
                        choice(
                            &w("cs_paper"),
                            None,
                            "codes.labels.paper",
                            texts(&[("a4", "cs_a4"), ("letter", "cs_letter")]),
                            chosen(k, "codes.labels.paper"),
                        ),
                        choice(
                            &w("cs_labels"),
                            None,
                            "codes.labels.preset",
                            plenty_codes::labels::PRESETS
                                .iter()
                                .map(|p| (Value::Text(p.key.into()), p.name.to_string()))
                                .collect(),
                            chosen(k, "codes.labels.preset"),
                        ),
                    ],
                ),
            ],
        ),
        NFC => {
            let mut rows = Vec::new();
            if !has_nfc {
                rows.push(note(&w("cs_no_nfc")));
            } else {
                if !nfc_on {
                    rows.push(action(
                        &w("cs_nfc_off"),
                        Some(&w("cs_nfc_off_info")),
                        "cs_nfc_fix",
                        Some(&w("cs_fix_it")),
                        false,
                    ));
                }
                rows.push(t(k, "cs_read_open", "codes.nfc.read_open", None));
                rows.push(t(k, "cs_open_on_tap", "codes.nfc.open_on_tap", None));
                rows.push(action(
                    &w("cs_ask_lock"),
                    None,
                    "cs_always_on",
                    Some(&w("cs_always_on")),
                    false,
                ));
            }
            page(
                NFC,
                &w("cs_set_nfc"),
                &w("cs_nfc_line"),
                vec![section(None, rows)],
            )
        }
        SITES => {
            let mut rows: Vec<Row> = k
                .sites()
                .into_iter()
                .map(|(_, s)| action(&s.name, Some(&s.template), "cs_site", None, false))
                .collect();
            rows.push(action(&w("cs_add_site"), None, "cs_add_site", None, false));
            rows.push(action(
                &w("cs_sites_reset"),
                None,
                "cs_sites_reset",
                None,
                false,
            ));
            page(
                SITES,
                &w("cs_set_sites"),
                &w("cs_sites_line"),
                vec![section(None, rows)],
            )
        }
        STYLES => {
            let mut rows: Vec<Row> = k
                .styles()
                .into_iter()
                .map(|(_, s)| action(&s.name, None, "cs_style", None, false))
                .collect();
            if rows.is_empty() {
                rows.push(note(&w("cs_no_styles")));
            }
            page(
                STYLES,
                &w("cs_set_styles"),
                &w("cs_styles_line"),
                vec![section(None, rows)],
            )
        }
        LOOKUPS => {
            let mut rows: Vec<Row> = codescanner::lookups::ALL
                .iter()
                .map(|s| {
                    toggle(
                        s.name(),
                        Some(&crate::fill("cs_sends_number", &[s.what()])),
                        s.key(),
                        k.on(s.key()),
                        None,
                    )
                })
                .collect();
            rows.push(note(&w("cs_online_note")));
            page(
                LOOKUPS,
                &w("cs_lookups"),
                &w("cs_lookups_line"),
                vec![section(None, rows)],
            )
        }
        _ => return None,
    })
}

/// Dots.
pub fn dots() -> Vec<(Value, String)> {
    texts(&[
        ("square", "cs_square"),
        ("rounded", "cs_rounded"),
        ("round", "cs_round"),
        ("diamond", "cs_diamond"),
        ("bars", "cs_bars"),
    ])
}

/// Corners.
pub fn corners() -> Vec<(Value, String)> {
    texts(&[
        ("square", "cs_square"),
        ("rounded", "cs_rounded"),
        ("round", "cs_round"),
        ("leaf", "cs_leaf"),
    ])
}

/// Error correction.
pub fn eccs() -> Vec<(Value, String)> {
    texts(&[
        ("low", "cs_ecc_low"),
        ("medium", "cs_ecc_medium"),
        ("quartile", "cs_ecc_quartile"),
        ("high", "cs_ecc_high"),
    ])
}

/// The rows Codes adds to Privacy and security: the private folder and Going online (each lookup off to start
/// with, its own switch; family answer 27).
pub fn privacy_rows(k: &Kept, lock_on: bool) -> Vec<Row> {
    let mut rows = vec![if lock_on {
        t(k, "cs_private", "codes.private.on", Some("cs_private_info"))
    } else {
        action(
            &w("cs_private"),
            Some(&w("cs_private_info")),
            "cs_private_needs_lock",
            Some(&w("cs_needs_lock")),
            false,
        )
    }];
    for s in codescanner::lookups::ALL {
        rows.push(toggle(
            s.name(),
            Some(&crate::fill("cs_sends_number", &[s.what()])),
            s.key(),
            k.on(s.key()),
            None,
        ));
    }
    rows.push(t(
        k,
        "cs_unshorten",
        "codes.online.unshorten",
        Some("cs_unshorten_info"),
    ));
    rows.push(note(&w("cs_online_note")));
    // Wi-Fi passwords through Plenty Connect, sealed with a password typed once on each phone (Declan, 17 Dec)
    let line = match crate::wifikey::status(k) {
        crate::wifikey::Status::NotJoined => "cs_wifi_sync_join",
        crate::wifikey::Status::NotSet => "cs_wifi_sync_off",
        crate::wifikey::Status::TypeHere => "cs_wifi_sync_type",
        crate::wifikey::Status::On => "cs_wifi_sync_on",
    };
    rows.push(action(
        &w("cs_wifi_sync"),
        Some(&w(line)),
        "cs_wifi_sync",
        None,
        false,
    ));
    rows
}

/// A choice or switch made on one of Codes' pages, kept in its settings. False when it isn't Codes' own.
pub fn set(k: &mut Kept, key: &str, v: &Value) -> bool {
    if let Some(f) = Format::from_key(key) {
        let mut on = formats_on(k);
        let want = matches!(v, Value::Bool(true));
        on.retain(|x| *x != f);
        if want {
            on.push(f);
        }
        let list: Vec<Json> = ALL
            .iter()
            .filter(|x| on.contains(x))
            .map(|x| Json::String(x.key().into()))
            .collect();
        k.settings
            .insert("codes.scan.formats".into(), Json::Array(list));
        return true;
    }
    if !codescanner::settings::defaults()
        .iter()
        .any(|(d, _)| *d == key)
    {
        return false;
    }
    let json = match v {
        Value::Bool(b) => Json::Bool(*b),
        Value::Int(i) => Json::from(*i),
        Value::Text(t) => Json::String(t.clone()),
    };
    k.settings.insert(key.into(), json);
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn own_pages_build_and_switches_keep() {
        let dir = tempfile::tempdir().unwrap();
        let mut k = Kept::open(dir.path()).unwrap();
        for id in [SCANNING, RESULTS, MAKING, NFC, SITES, STYLES, LOOKUPS] {
            assert!(own_page(id, &k, true, false).is_some(), "{id}");
        }
        assert!(own_page("plenty_about", &k, true, true).is_none());
        assert!(set(&mut k, "codes.scan.beep", &Value::Bool(false)));
        assert!(!k.on("codes.scan.beep"));
        let qr = ALL[0];
        assert!(set(&mut k, qr.key(), &Value::Bool(false)));
        assert!(!formats_on(&k).contains(&qr));
        assert!(set(&mut k, qr.key(), &Value::Bool(true)));
        assert_eq!(formats_on(&k).len(), ALL.len());
        assert!(!set(&mut k, "plenty_bold", &Value::Bool(true)));
        assert_eq!(privacy_rows(&k, false).len(), 10);
    }
}
