//! History and Make (handover §5.6, §5.7): History's chips, folder chips and the private folder, day groups, search,
//! filter and sort, selecting (Move to a folder, Share, Move to the bin with Undo); Make's tiles; the ⋮ menus.

use codescanner::history::{self, Chip, Filter, Sort};
use codescanner::kinds::Tile as KindTile;
use codescanner_logic::{act, fill, w};

use crate::{icon, model, strings, AppPhone, CodesWindow, LineData, MakeRow, MakeTile, Ui};

/// History's filter, sort and selection.
#[derive(Default)]
pub struct History {
    /// The filter.
    pub filter: Filter,
    /// The sort.
    pub sort: Sort,
    /// Selecting.
    pub selecting: bool,
    /// The codes chosen.
    pub selected: Vec<String>,
}

/// History's list.
pub fn show_history(win: &CodesWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let all = st.k.codes();
    let mut f = st.hist.filter.clone();
    f.private_open = st.private_open && f.folder.as_deref() == Some("private");
    let zone = codescanner_logic::phone::tz(phone);
    let now = phone.now();
    let mut last_day = String::new();
    let rows: Vec<LineData> = history::view(&all, &f, st.hist.sort)
        .into_iter()
        .map(|(id, c)| {
            let day = codescanner::words::day_group(c.last_seen, now, &zone);
            let first = day != last_day;
            last_day = day.clone();
            let time = jiff::Timestamp::from_millisecond(c.last_seen)
                .map(|t| t.to_zoned(zone.clone()).strftime("%-I:%M %P").to_string())
                .unwrap_or_default();
            let made = if c.origin == "made" {
                format!(" · {}", w("cs_made"))
            } else {
                String::new()
            };
            LineData {
                id: id.as_str().into(),
                title: c.title.as_str().into(),
                line: format!(
                    "{}{made}",
                    codescanner::kinds::format_and_kind(&c.format, &c.content)
                )
                .into(),
                when: time.into(),
                icon: icon(codescanner::kinds::icon(&c.content)),
                day: day.into(),
                first_of_day: first,
                star: c.favourite,
                chosen: st.hist.selected.contains(id),
                qty: Default::default(),
            }
        })
        .collect();
    win.set_rows(model(rows));
    let counts = history::folder_counts(&all);
    let mut chips: Vec<String> =
        st.k.folders()
            .into_iter()
            .filter(|(_, fo)| !fo.private)
            .map(|(id, fo)| format!("{} · {}", fo.name, counts.get(&id).copied().unwrap_or(0)))
            .collect();
    if st.k.on("codes.private.on") && history::private_count(&all) > 0 {
        chips.push(w("cs_private_chip"));
    }
    win.set_folder_chips(strings(chips));
    win.set_selecting(st.hist.selecting);
    win.set_sel_count(fill("cs_n_selected", &[&st.hist.selected.len().to_string()]).into());
}

/// Make's tiles, three to a row.
pub fn show_make(win: &CodesWindow) {
    let mut rows = Vec::new();
    for (header, tiles) in codescanner::kinds::make_tab() {
        let made: Vec<MakeTile> = tiles
            .into_iter()
            .map(|(t, name)| {
                let (key, ic) = match t {
                    KindTile::Qr(k) => (format!("qr:{k}"), codescanner::kinds::icon(k)),
                    KindTile::Format(f) => (format!("format:{}", f.key()), "make-code"),
                    KindTile::Tool(k) => (format!("tool:{k}"), k),
                };
                MakeTile {
                    key: key.into(),
                    title: name.into(),
                    icon: icon(ic),
                }
            })
            .collect();
        for (i, chunk) in made.chunks(3).enumerate() {
            let mut tiles = chunk.to_vec();
            while tiles.len() < 3 {
                tiles.push(MakeTile {
                    key: "".into(),
                    title: "".into(),
                    icon: Default::default(),
                });
            }
            rows.push(MakeRow {
                header: if i == 0 { header.into() } else { "".into() },
                tiles: model(tiles),
            });
        }
    }
    win.set_make_rows(model(rows));
}

/// The chips All · Scanned · Made · Favourites.
pub fn chip(win: &CodesWindow, st: &mut Ui, phone: &dyn AppPhone, i: i32) {
    st.hist.filter.chip = match i {
        1 => Chip::Scanned,
        2 => Chip::Made,
        3 => Chip::Favourites,
        _ => Chip::All,
    };
    win.set_h_chip(i);
    show_history(win, st, phone);
}

/// A folder chip (again: all folders); the Private chip asks for App lock first.
pub fn folder_chip(win: &CodesWindow, st: &mut Ui, phone: &dyn AppPhone, i: i32) {
    let folders: Vec<String> =
        st.k.folders()
            .into_iter()
            .filter(|(_, f)| !f.private)
            .map(|(id, _)| id)
            .collect();
    let pick = if win.get_folder_chip() == i {
        None
    } else {
        Some(i)
    };
    win.set_folder_chip(pick.unwrap_or(-1));
    st.hist.filter.folder = match pick {
        None => None,
        Some(n) => match folders.get(n.max(0) as usize) {
            Some(id) => Some(id.clone()),
            None => {
                if !st.private_open {
                    let lock = st.lock();
                    if lock.on {
                        st.asking = "private".into();
                        crate::open_lock(win, plenty_ui::lock::Purpose::Open, &lock);
                    }
                }
                Some("private".into())
            }
        },
    };
    show_history(win, st, phone);
}

/// A tap on a code: its result, or chosen while selecting.
pub fn row_tapped(win: &CodesWindow, st: &mut Ui, phone: &dyn AppPhone, id: &str) {
    if id.is_empty() {
        return;
    }
    if st.hist.selecting {
        if let Some(p) = st.hist.selected.iter().position(|x| x == id) {
            st.hist.selected.remove(p);
        } else {
            st.hist.selected.push(id.into());
        }
        show_history(win, st, phone);
        return;
    }
    // beside the list on a tablet or sideways; its own page upright on a phone
    if win.get_list_wide() && win.get_screen() == 0 {
        st.pages.clear();
        st.beside = true;
    }
    crate::result::open(win, st, phone, crate::result::Pg::Code(id.into()));
}

/// The ⋮ menu of the tab showing.
pub fn menu(win: &CodesWindow, st: &mut Ui, _phone: &dyn AppPhone) {
    if win.get_tab() == 0 {
        let opts = vec![
            w("cs_scan_picture"),
            w("cs_from_clipboard"),
            w("cs_scan_pdf"),
            w("cs_switch_camera"),
            w("cs_scan_help"),
        ];
        crate::choose(win, st, "scan_menu", &w("cs_more"), opts, 0);
    } else {
        let opts = vec![
            w("cs_select"),
            w("cs_filter"),
            w("cs_sort"),
            w("cs_folders"),
            w("cs_count_lists"),
            w("cs_export_history"),
        ];
        crate::choose(win, st, "history_menu", &w("cs_more"), opts, 0);
    }
}

/// Moves the chosen codes to a folder (a choice of folders, or a new one).
pub fn move_to_folder(win: &CodesWindow, st: &mut Ui, _phone: &dyn AppPhone) {
    let mut names: Vec<String> = vec![w("cs_no_folder")];
    names.extend(st.k.folders().into_iter().map(|(_, f)| f.name));
    names.push(w("cs_new_folder"));
    crate::choose(win, st, "move_to", &w("cs_move"), names, 0);
}

/// Shares the chosen codes as words, one a line.
pub fn share_selected(win: &CodesWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let text: Vec<String> = st
        .hist
        .selected
        .iter()
        .filter_map(|id| st.k.code(id))
        .map(|c| c.text)
        .collect();
    phone.share_text(&w("app_home_name"), &text.join("\n"));
    let _ = win;
}

/// Moves codes to the bin, with Undo.
pub fn to_bin(win: &CodesWindow, st: &mut Ui, phone: &dyn AppPhone, ids: Vec<String>) {
    let n = act::to_bin(&mut st.k, phone, &ids);
    st.undo = ids;
    st.hist.selecting = false;
    crate::say(win, &fill("cs_n_to_bin", &[&n.to_string()]), true);
    show_history(win, st, phone);
}

/// A choice from History's or Scan's menus. True when it was one of these.
pub fn chose(win: &CodesWindow, st: &mut Ui, phone: &dyn AppPhone, what: &str, i: usize) -> bool {
    match what {
        "scan_menu" => match i {
            0 => crate::scan::pick_picture(phone, false),
            1 => crate::scan::from_clipboard(win, st, phone),
            2 => crate::scan::pick_picture(phone, true),
            3 => {
                let front = st.k.text("codes.scan.camera") != "front";
                st.k.settings.insert(
                    "codes.scan.camera".into(),
                    serde_json::Value::String(if front { "front" } else { "back" }.into()),
                );
                let _ = st.k.save();
                crate::scan::close(win, st, phone);
                crate::scan::show(win, st, phone);
            }
            _ => phone.open_link(codescanner_logic::HELP),
        },
        "history_menu" => match i {
            0 => {
                st.hist.selecting = true;
                st.hist.selected.clear();
                show_history(win, st, phone);
            }
            1 => {
                let opts = vec![
                    w("cs_all"),
                    w("cs_k_product"),
                    w("cs_k_link"),
                    w("cs_k_wifi"),
                    w("cs_k_text"),
                    w("cs_has_note"),
                ];
                crate::choose(win, st, "filter", &w("cs_filter"), opts, 0);
            }
            2 => {
                let opts = vec![
                    w("cs_newest"),
                    w("cs_oldest"),
                    w("cs_by_name"),
                    w("cs_most_scanned"),
                ];
                crate::choose(win, st, "sort", &w("cs_sort"), opts, 0);
            }
            3 => crate::result::open(win, st, phone, crate::result::Pg::Folders),
            4 => crate::result::open(win, st, phone, crate::result::Pg::Counts),
            _ => {
                let csv = codescanner_logic::data::history_csv(&st.k, phone).into_bytes();
                let _ = phone.share_files(&[("codes-history.csv".into(), "text/csv".into(), csv)]);
            }
        },
        "filter" => {
            st.hist.filter.has_note = i == 5;
            st.hist.filter.content = match i {
                1 => Some("product".into()),
                2 => Some("link".into()),
                3 => Some("wifi".into()),
                4 => Some("text".into()),
                _ => None,
            };
            show_history(win, st, phone);
        }
        "sort" => {
            st.hist.sort = match i {
                1 => Sort::Oldest,
                2 => Sort::Name,
                3 => Sort::MostScanned,
                _ => Sort::Newest,
            };
            show_history(win, st, phone);
        }
        "move_to" => {
            let folders = st.k.folders();
            if i == folders.len() + 1 {
                crate::type_line(
                    win,
                    st,
                    "new_folder_move",
                    &w("cs_new_folder"),
                    &w("cs_name"),
                    "",
                );
                return true;
            }
            let fid = if i == 0 {
                String::new()
            } else {
                folders
                    .get(i - 1)
                    .map(|(id, _)| id.clone())
                    .unwrap_or_default()
            };
            put_in_folder(win, st, phone, &fid);
        }
        _ => return false,
    }
    true
}

/// Puts the chosen codes in a folder ("" for none).
pub fn put_in_folder(win: &CodesWindow, st: &mut Ui, phone: &dyn AppPhone, fid: &str) {
    let ids = std::mem::take(&mut st.hist.selected);
    for id in &ids {
        act::change_code(&mut st.k, phone, id, |c| c.folder = fid.to_string());
    }
    st.hist.selecting = false;
    crate::say(win, &fill("cs_n_moved", &[&ids.len().to_string()]), false);
    show_history(win, st, phone);
    if win.get_screen() == 7 {
        crate::result::show(win, st, phone);
    }
}
