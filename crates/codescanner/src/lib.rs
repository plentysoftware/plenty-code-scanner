//! Plenty Code Scanner's engine (design handover 1.0.0, §8 and §9): plain Rust with no screens, tested on a
//! computer. What a code holds, GS1 numbers, making and drawing codes, link checks, NDEF and label sheets are Plenty
//! Core's (`plenty-codes`), shared with Camera and the family; what's here is Code Scanner's own.
//!
//! - [`model`]: the six record kinds and how a change merges.
//! - [`kinds`]: the short names for each kind of content, and the Make tab's tiles.
//! - [`history`]: the same code twice, day groups, filter, sort, search, Keep scanning's wait.
//! - [`batch`]: batch making from a list, numbers or a CSV column.
//! - [`count`]: count lists.
//! - [`wifi`]: Wi-Fi passwords when syncing (sealed, answer C2) and sharing (the note).
//! - [`lookups`]: the six product lookups, off until switched on.
//! - [`sites`]: search sites.
//! - [`settings`]: every `codes.` key, phone-only and protected keys.
//! - [`export`]: JSON and CSV both ways.
//! - [`words`]: dates and the lines results show.
//!
//! Outside input never panics. Nothing personal is logged.

#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing
    )
)]

pub mod batch;
pub mod count;
pub mod export;
pub mod history;
pub mod kinds;
pub mod lookups;
pub mod model;
pub mod settings;
pub mod sites;
pub mod wifi;
pub mod words;

/// The app's key (backups, exports, the family door).
pub const APP: &str = "codescanner";
/// The Plenty Connect collection.
pub const COLLECTION: &str = "codes";
