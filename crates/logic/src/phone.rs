//! What Codes' logic asks of the phone. On Android the app answers through Plenty Core's shell; in tests a fake
//! answers. Everything has a harmless default.

use std::path::PathBuf;

/// The phone, as Codes' logic sees it.
pub trait Phone {
    /// Now, in ms since 1970.
    fn now(&self) -> i64;
    /// The phone's time zone (an IANA name).
    fn zone(&self) -> String;
    /// A random number for new ids.
    fn seed(&self) -> u64;
    /// Where the app keeps its store, settings and pictures.
    fn data_dir(&self) -> Option<PathBuf>;
    /// Runs a background job soon (`sync` a few seconds after a change).
    fn run_job(&self, _job: &str, _network: bool) {}
    /// Runs a background job every `minutes` (0 stops it).
    fn every(&self, _job: &str, _minutes: i64) {}
    /// Draws the widgets again.
    fn widgets_changed(&self) {}
    /// A line in the phone's log: ids and counts only, never a code's text.
    fn log(&self, _line: &str) {}
    /// Seals bytes under the phone's Keystore (the Wi-Fi passwords' key); `None` when it can't.
    fn seal(&self, _plain: &[u8]) -> Option<Vec<u8>> {
        None
    }
    /// Opens bytes the Keystore sealed.
    fn open_sealed(&self, _sealed: &[u8]) -> Option<Vec<u8>> {
        None
    }
}

/// The phone's time zone, as jiff knows it (UTC when the name isn't known).
pub fn tz(phone: &dyn Phone) -> jiff::tz::TimeZone {
    jiff::tz::TimeZone::get(&phone.zone()).unwrap_or(jiff::tz::TimeZone::UTC)
}

/// The background jobs.
pub mod jobs {
    /// Plenty Connect's sync.
    pub const SYNC: &str = "sync";
}

/// A made-up phone for tests: a fixed clock in Sydney, a folder of its own.
#[cfg(test)]
pub mod fake {
    use std::cell::Cell;
    use std::path::PathBuf;

    /// The fake.
    pub struct Fake {
        /// Now.
        pub now: Cell<i64>,
        /// The folder.
        pub dir: PathBuf,
        /// Ids.
        pub n: Cell<u64>,
    }

    impl Fake {
        /// A fake keeping its things in `dir`, at 10 a.m. on 16 December 2026 in Sydney.
        pub fn new(dir: &std::path::Path) -> Fake {
            Fake {
                now: Cell::new(1_797_375_600_000),
                dir: dir.to_path_buf(),
                n: Cell::new(1),
            }
        }
    }

    impl super::Phone for Fake {
        fn now(&self) -> i64 {
            self.now.get()
        }
        fn zone(&self) -> String {
            "Australia/Sydney".into()
        }
        fn seed(&self) -> u64 {
            let n = self.n.get();
            self.n.set(n + 1);
            n
        }
        fn data_dir(&self) -> Option<PathBuf> {
            Some(self.dir.clone())
        }
        // a "Keystore" that only turns the bytes round
        fn seal(&self, plain: &[u8]) -> Option<Vec<u8>> {
            Some(plain.iter().rev().copied().collect())
        }
        fn open_sealed(&self, sealed: &[u8]) -> Option<Vec<u8>> {
            Some(sealed.iter().rev().copied().collect())
        }
    }
}
