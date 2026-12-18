//! Plenty Code Scanner's app logic, with no screens: what the Slint app (`crates/app`) and the shell's hooks (the
//! widgets, background sync) use.
//!
//! - [`phone::Phone`]: everything the logic asks of the phone (the shell on Android, a fake in tests).
//! - [`keep`]: what's kept, in Plenty Core's store (one collection, `codes`), with the settings file and the app's own
//!   state beside it.
//! - [`act`]: the changes people make: scans, made codes, folders, count lists, My card, Undo and the bin.
//! - [`sync`]: Plenty Connect's round, with the Wi-Fi password rule (answer C2).
//! - [`wifikey`]: Wi-Fi passwords sealed with a password typed once on each phone.
//! - [`devices`]: Other ways to sync (paired phones, end to end).
//! - [`pages`]: Codes' own Settings pages.
//! - [`data`]: backups, exports and imports.
//! - [`sheet`]: label sheets and a code's PDF page.
//! - [`words`]: Codes' words.

#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing
    )
)]

pub mod act;
pub mod data;
pub mod devices;
pub mod keep;
pub mod pages;
pub mod phone;
pub mod sheet;
pub mod sync;
pub mod wifikey;
pub mod words;

/// The app colour (handover §3): violet.
pub const BAR: u32 = 0x5E35B1;
/// The accent: aqua.
pub const ACCENT: u32 = 0x4DD0E1;
/// The app's key (Plenty Connect, backups, the Keystore key).
pub const APP: &str = codescanner::APP;
/// The app's ID.
pub const APP_ID: &str = "org.plentysoftware.codescanner";
/// The collection.
pub const COLLECTION: &str = codescanner::COLLECTION;
/// The version.
pub const VERSION: &str = "0.22.0";

/// Plenty Core's backups, for Transfer between devices' Send to a device nearby (`lan`).
pub use plenty_backup;

/// Help.
pub const HELP: &str = "https://github.com/plentysoftware/plenty-code-scanner#help";

/// A word: Codes' own, else Plenty Core's.
pub fn w(key: &str) -> String {
    if words::has(key) {
        words::w(key)
    } else {
        plenty_ui::words::word(key).to_string()
    }
}

/// A word with its blanks filled (`%1$s`…).
pub fn fill(key: &str, args: &[&str]) -> String {
    let mut s = w(key);
    for (i, a) in args.iter().enumerate() {
        s = s.replace(&format!("%{}$s", i + 1), a);
    }
    s
}
