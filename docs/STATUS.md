# Plenty Code Scanner: status

## 0.22.0 released (19 Dec 2026)

- **Released:** https://github.com/plentysoftware/plenty-code-scanner/releases/tag/v0.22.0 (pre-release, beta), from `main` 290010b, Release run 50434528898.
- **Signing:** all three APKs (arm64, armv7, x86_64) checked with `apksigner verify --print-certs`: SHA-256 `1a5e1a45d5a311f2806e65d273ced968aea737f7d70c9c5c8eb4bfe62a45d83b`, the family key.
- **F-Droid:** plenty-fdroid repo.yml 50436263675 green; https://apps.plentysoftware.org/repo/index-v1.json lists 0.22.0.
- **Website:** plentysoftware.org deploy.yml 50438771366 green; plentysoftware.org/apps/code-scanner/ shows 0.22.0.
- **Old releases:** none deleted: 0.1.0 kept as the one fallback. Tags kept.

_Branch `rust`. Version 0.22.0 (beta), VERSION_CODE 2, a new app in Rust on Plenty Core 0.32.0._

## 0.22.0 ready (18 Dec 2026, the alignment round): on Plenty Core 0.32.0, not released (the main session releases)
- **On Plenty Core 0.33.0 (19 Dec):** submodule at v0.33.0 (b75dbcd). Join through Core's one flow (links opened from outside too); Help and Send feedback pages; the privacy round; Core's ChoiceDialog (menus one tap); a code beside History's list on wide screens. Household check added: **green at 1af949c (50374318112)**. One debug key. Runs: **all green at d44cf48** (Build 50406785807, Screens 50406785854, Household 50406785623). Ready to release; the push to `main` waits for Declan (the permission check refused it, 19 Dec).
- **Paused (18 Dec, heat):** b44099f: Build 50245182988 green; Screens 50245183011 was running. Pushed with this pause: Design's icon in the middle drawn (Plenty Core's icons as `Art::Icon`; the app passed no art before), so new runs start on it. Next: watch the new runs to green.
- **Version** 0.22.0, VERSION_CODE 2 (APKs 21, 22, 23). Submodule at Core `origin/main` 43bf3ad (0.32.0's content;
  from 0.31.1, so 0.31.2's screens fixes come too). Release note `.github/release-note.md` for Declan's users.
- **Core 0.32.0 moves:** `Tapped::Move` answered in `more::moved` (Save to a folder, Share, Send to a device nearby
  with `lan::send` and its QR code, From a file, Scan another device's code with `lan::receive`, What's stored with
  codes, folders, count lists and the bin); the round uses `Engine::ready_to_push` and `sync_restoring` (a restore
  wrapper opens a sealed Wi-Fi password with the person's key on the way in, as a sync does); `rekey.rs` gone; Slint
  from `tools/slint.sh`; licence GPL-3.0-only (already); Screens job 150 min.
- **Phone findings fixed** (click-through 1.2.0 §3): **Check a barcode** answers as you type on its own line under
  the box (check digit right, wrong or needed, and where it was registered; the answer was the box's label, hidden
  behind the number); **Batch make** shows one source's fields at a time and has a third source, a CSV file's column
  (pick a file, its columns, "first row is a heading"); **every menu acts on one tap** (Scan's, History's, a code's,
  a folder's, Move to, Search: no Use); a form's choices are one row each that opens them; **Design** has its colour
  mode (one colour, a fade, corners), the fade's second colour, a see-through background, an icon in the middle
  (drawn by Plenty Core's `Art::Icon`; error correction goes to High), a frame and the margin (the preview's "Scans
  well" is the contrast check); Show the raw text and the original text show in full in a dialog; Scan without the
  camera says a picture or a copied code can still be scanned.
- **Alignment findings** (part 3 §5): first open's link already says "Read the privacy policy"; Go back to the
  starting sites now says it's done (the list was already the starting one, so nothing seemed to happen).
- **Left, and why:**
  - Join Plenty Connect's QR scan and "use the Plenty Connect on this phone": Core 0.33.0's Join flow, per the brief.
  - A Household check (part 3 §0.2): written with Core 0.33.0's join flow.
  - The app's name inside is "Codes" (finding 4): the home-screen name from the design, as Find and Refuel use theirs;
    Welcome and the launcher's app list show the full name, as in every family app. Kept.
  - Make's first screen is long (finding 6) and Share/Show full screen only after saving (finding 8): the design's;
    kept for Declan's own look on the phone.
  - Saved styles' preview pictures and dragging search sites into order: need Settings rows with pictures and drag in
    `plenty-ui` (Core items, already in Core's list); Open in Restock stays hidden (S1).

### Feature parity (0.22.0)
Code Scanner is new (no Kotlin app): parity is the outline (inbox `4-Apps/Code-Scanner/`), the README, the F-Droid
description and what was decided since.
- [x] Scan: one at a time, Keep scanning, Count; torch, zoom, switch camera; a picture, the clipboard, a PDF page, NFC
- [x] What it is in plain words (links with the secure-link and look-alike checks, Wi-Fi, contacts, events, GS1, books)
- [x] Lookups only if you want them (six sites, off to start), product pictures switch
- [x] History: by day, search, filter, sort, folders, favourites, a private folder, count lists, CSV out
- [x] Make: QR kinds, barcodes, other 2D codes; My card
- [x] Design: colours, **fades and corner colours (0.22.0)**, dots and corners, **an icon in the middle, a frame, see-through, margin (0.22.0)**, a caption, contrast check, PNG/JPEG/SVG/PDF, full screen, saved styles
- [ ] Design: a photo of your own in the middle: Plenty Core's draw takes it (`Art::Png`), but the picture would have to sync with the code's record (Plenty Connect files) and the photo picker crop it square; suggested for 0.22.x with Declan's look at the icons first.
- [x] **Batch make from a list, numbers or a CSV column (0.22.0)**, label sheets (21, 24, 65, 14, 8, 1 or your own)
- [x] **Check a barcode (0.22.0, answered as you type)**
- [x] NFC: read, write, Home Assistant tags (through Plenty Connect)
- [x] Widgets, the tile, shortcuts; the beep
- [x] Plenty Connect, Sync with your other phone, Wi-Fi passwords sealed with your key
- [x] Your data: backups, CSV/JSON in and out; **Transfer between devices and What's stored (0.22.0)**
- [x] Make it yours, Privacy and security (App lock, Hide from screenshots), Send feedback, About
- [ ] Saved styles' previews and dragging search sites: Core items (see Left).


## Alignment round (18 Dec, on `rust`, goes out with 0.22.0)

- First open's link says "Read the privacy policy", the family's fixed words (was "Read the privacy promise"). d7d5e53: Build 50073438101, Screens 50073438010 green.

## Release 0.1.0 (17 Dec)
- **0.1.0 (beta) released from `rust` to `main` at Declan's word, without the phone click-check** (Declan checks after release; list under Decisions). **Released:** `main` 5b61826 (fast-forwarded from GitHub's Initial commit), tag `v0.1.0`, Release 50053371585 green (https://github.com/plentysoftware/plenty-code-scanner/releases/tag/v0.1.0); on that commit on `rust` Build 50046508469 and Screens 50046508630 green. The three APKs (version codes 11, 12, 13) carry the family fingerprint 1a5e1a45…45d83b (apksigner). F-Droid and the website are updated separately. Release note: `.github/release-note.md` (Plenty Core 0.31.1; says it isn't checked on a real phone yet and that the Wi-Fi password lock needs a second phone). The Home Assistant "old server" words now name Plenty Connect 0.34.0 (where `ha-tags` shipped; they said 0.33.0).

## Part B, the Pixel 9a check (17 Dec; debug builds, no camera, no pickers)
- **On Plenty Core 0.31.1 (17 Dec):** the `plenty-core` submodule is at the released `v0.31.1` (488bed2; a text box opens the keyboard only on a tap), not this app's own Core branch; 0.30.0's changes are in (Help's Plenty Software row answered with `Tapped::Open`, privacy and export at their defaults, Slint's private keyboard patch after the download); the Screens check uses the submodule's own `tools/screens.py` (it carries on after a form's Save) instead of the `screens-tool` branch's. Gradle gets 4 GB on GitHub on the command line (with `-p android` it never read the repo's `gradle.properties`, so packaging ran on the 512 MB default and sometimes ran out). The bin in backups is Plenty Core's `plenty_store::binfile` (`bin.json`); a backup made before still brings its bin back (tests). The Wi-Fi password lock is Plenty Core's `plenty_crypto::container::Lock` (the same format: locks already kept still open, test added). `rust` 2b198d6: Build 50003484532 and Screens 50003484542 green (90 pictures on the phone).

- **Fixed (Build green at 74253e8, re-checked on the phone):** (1) typing in any Make form closed the keyboard after one letter (the whole row list was replaced on every edit; rows are now changed in place); (2) the keyboard came up over the first screen on every open (`stateAlwaysHidden`, as Notes); (3) text shared in from other apps did nothing on Android (`handed_text` was never filled; now Share and `am start` with a SEND of plain text open the result); (4) Write an NFC tag showed "This tag can't take a message" before Write was tapped; (5) short lists and forms stretched their first item (History's "Today" heading, empty History, Folders, Make's text boxes 400 px tall, page screens); (6) Settings › Recycle bin showed `%1$d days`; (7) Check a barcode's answer lagged one keystroke; (8) Show full screen's name sat under the status bar.
- **Screens check (17 Dec):** `.github/workflows/screens.yml` runs Plenty Core's `tools/screens.py` on pushes to `rust` and `main` on six screens (phone, large text, small phone, tablet, sideways, dark), results on `ci-results` as `screens-rust*`. Before the first start, `tools/screens_seed.sh` puts a made-up person in `files/rust` (records from `tools/screens_seed_data.py`, written into the store by `crates/logic/examples/screens_seed.rs`; the state file with screenshots allowed and True black), reads every file back and fails on a mismatch. The tool is Core's `screens-tool` branch (taps under the bottom bar, first-open fixes) until it reaches this app's core. Seed: five made-up codes in History (a link, a made-up café's Wi-Fi, a product barcode, some text, one made) and a made-up folder. `rust` 2b97735, Screens 49929707887 green on all six (54 pictures each; Build 49929707668 green on a re-run after a GitHub packaging hiccup). Nothing to fix in the pictures. **For the next pass:** Settings › Results › Product lookups opens Privacy and security (the lookups are at its foot); back from there skips Results, so the check stops after it and the pages after Results aren't pictured yet. History isn't pictured (the check walks Settings); the emulator has no camera, so Scan shows "Allow the camera".
- **Screens fixes (17 Dec, second pass):** Settings › Results › Product lookups opens its own page (each site's switch, the same as Privacy and security › Going online) and Back comes back to Results; a search site's form is titled with the site (or Add a site); Back from a form asks Save your changes? only when something differs from how it opened; My card opened from Settings › Making codes goes back to Settings (it went to Scan); a new screen takes Back's focus. `rust` 0343f41: Screens 49967437718 walks all of Settings (92 pictures on the phone, through Make it yours); Build 49967437691 green on a re-run (GitHub Java heap failure while packaging), Screens green on all six (large text re-run after the emulator image failed to download).
- **Checked on the phone:** first open (and Start fresh); Scan tab with the camera denied (explains, "Allow the camera", Scan a picture and More stay); History (chips All/Scanned/Made/Favourites, search, Select, Move to the bin with Undo, Folders with a new folder); results from shared text with made-up payloads: link (tracking taken off + Show the original, look-alike name + Show me why), Wi-Fi (not joined), contact, event, email, SMS, phone, place, text; Make: Link, Text, Wi-Fi, Contact, Event, Email, Text message, Phone, Place, EAN-13 forms with live preview, Design (colour dialog, dots, corners, error correction); Show full screen; My card; Batch make; Check a barcode; Write an NFC tag up to "Hold a tag" (Write tapped, no tag, Back cancelled); Settings pages (Scanning, Results, Making codes, NFC, Privacy and security, Recycle bin with Bring it back); App lock setup (PIN pad opened, nothing entered, Cancel); the bin; Undo; widgets (2), tile and 4 shortcuts are registered.
- **Test hook (test build only):** a SEND of plain text with `android.intent.extra.TEXT` opens its result as a scanned code; its `android.intent.extra.SUBJECT` names the code kind to pretend (`EAN_13`, `UPC_A`, `QR_CODE`...) so product and book results can be seen without the camera. Only the test build reads it (its package name ends `.debug`); the release build never does (the debug APKs are built as Rust release code, so `debug_assertions` could not be the switch).
- **Not checked, and why:** live camera scanning, Keep scanning, Count, the torch and zoom (strict privacy: no live camera; left for Declan); Scan a picture / PDF page, Bring in a backup, Export, Save and Share to files (they open Android's pickers or the share sheet); Scan from the clipboard (it would read Declan's clipboard); Join Wi-Fi, Add to contacts, Add to calendar, Open in maps, Call (they open other apps); reading and writing a real NFC tag (no tag); App lock with a PIN, pattern or fingerprint (no PIN entered); the widgets and tile on the home screen (not added); lookups (all six stay off).
- **Not fixed (for Plenty Core):** a text box in a dialog needs a tap before it takes the keyboard (family-wide). (The colour swatches' "Colour %1$s 1" is fixed: see Leftovers.)
- **Left as is (small):** the Make list's "Help with scanning" row opens the project page in whichever app handles the link (it opened the GitHub app). (The share stack, Batch make's one-line box, the camera-denied torch and the book's "Registered in." are fixed: see Leftovers.)
- **Slip:** one extra Back while the keyboard was already hidden took the app to the home screen (relaunched); Help with scanning opened the GitHub app (Home pressed). Nothing was typed or tapped in either.
- **Screenshots:** the app hides itself from screenshots by default (FLAG_SECURE, Settings › Privacy and security); it was switched off in the debug app only, then the app was uninstalled.

## Where it's at (17 December 2026, part A)

- **Done:** outline; engine `crates/codescanner` (23 tests); Core pieces on `codes-core` (852d773, Core main 0.28.0 already merged in); `crates/logic` (store, scans with Undo and the bin, folders, count lists, My card, search sites, Plenty Connect's round with the Wi-Fi rule, Other ways to sync, Settings pages, backups, JSON/CSV, label-sheet PDFs; tests); `crates/app` (Scan with the camera, Keep scanning, Count; results by kind; Scan a picture/PDF/clipboard; History with chips, folders, private folder, select, filter, sort; Make's 21 forms with live preview and read-back; Design; My card; Batch make + label sheet; Check a barcode; Write an NFC tag; Show full screen; Settings; widgets, tile, shortcuts); `android/` (now with the shell's camera part); build.yml makes three debug APKs.
- **Plenty Connect:** `codes-connect`, draft PR plentysoftware/plenty-connect#8 (b7a6df8, all four checks green): `codes` collection, `ha-tags` (`POST /api/v1/ha/tag`, also `/api/ha/tag`; admin "Allow tag scans"), web page row (data and Download only). **Released in Plenty Connect 0.34.0 (17 Dec, merged through Connect's PR #11).**
- **Green on GitHub (17 Dec):** app `rust` c29e857 (Build: engine and logic tests, licences, the app's tests, clippy for Android, three debug APKs); Core `codes-core` 852d773 (Check); Plenty Connect `codes-connect` b7a6df8 (PR #8, all checks). **Plenty Software row (17 Dec):** Settings › Help's Plenty Software row opens plentysoftware.org (it only logged "not here yet"); `rust` 61dcef6, Build 49861737516 green. Core's `housekeeping-core` makes it work without the case (`Tapped::Open`); add `Tapped::Open(url) => phone.open_link(&url)` when this app takes that Core.
- **Backups carry the bin (17 Dec):** a backup now holds the bin's codes too (it said so but read only `Store::list`, which leaves them out); bringing one back puts them back in the bin. Export as JSON still leaves the bin out, as before. Test `the_bin_goes_in_the_backup_and_comes_back_to_the_bin`. `rust` f66d7ed + cbd9122, Build 49874430724 green.

- **Leftovers (17 Dec, laptop, not yet on the Pixel):** `rust` c2cf016 + 74f84b4 (an Android clippy fix), Build 49921039216 green; Core `codes-core` cdc3c2c (`files::beep`, the swatch words), Check 49919630608 green. (1) **Home Assistant tags from the app:** a Home Assistant tag's result (scanned, or on an NFC tag held to the phone) has **Send to Home Assistant** when the phone is joined to Plenty Connect ("Sent through Plenty Connect as <name>"); it posts `POST /api/v1/ha/tag` (`ha-tags`, plenty-connect PR #8) off the screen's thread and says how it went (a 404 says the server needs Plenty Connect 0.33.0; the server's own words otherwise, such as "Tag scans ... are off"). **Send straight away:** "Sent to Home Assistant" with Undo, and the tag goes 5 seconds later unless Undo is tapped ("Not sent"). Not joined: a card "Home Assistant tags go through Plenty Connect · Join a Plenty Connect server whose admin allows them. Nothing was sent." and nothing is sent. (2) **Shared text:** one code stays one code, lines and all (a contact or Wi-Fi code over several lines, a shopping list); two or more lines that are codes on their own (links, `tel:`, tags...) are listed as several codes in a picture are ("Shared with Codes", Keep all), its other lines left out, at most 50 (`codescanner::history::shared_codes`, tested). (3) **Beep:** Settings › Scanning › "Beep when a code is read" (on to start, as the handover's table says) now beeps: Core's new `plenty_shell::files::beep` (`ToneGenerator`, notification volume, so silent stays silent); the shell had only a sound picker. (4) **Colour swatches** read "Colour 3": fixed in `plenty-ui`'s glue on `codes-core`, so every app gets it when it takes that Core. (5) A book's prefix says "What it is · A book (ISBN)", and Check a barcode drops the empty country. (6) Batch make's list box takes several lines. (7) A share replaces the page the last share opened (Back goes to where the app was). (8) Scan without the camera shows only the explanation (no torch, zoom or "Point at a barcode"). (9) **Not done (not small):** Saved styles' preview pictures and dragging search sites need pictures and drag in `plenty-ui`'s Settings rows (Core work); arranging sites stays by removing and adding.

## Next

1. Declan's own check on the Pixel: live camera frames and rxing speed, Keep scanning, Count, NFC on a real tag, App lock with a PIN, Join Wi-Fi, Add to contacts and calendar, widgets on the home screen.
2. Not built yet (for 0.1.1 or Plenty Core): Saved styles' preview; drag to arrange search sites (both need `plenty-ui` Settings rows with pictures and drag); Open in Restock stays hidden (S1). On the Pixel: the leftovers above (a Home Assistant tag, joined and not; a share of two links; Batch make's list; the beep).

## Decisions made for Declan

- **Records made before joining Plenty Connect take this phone's ids (17 Dec):** on joining, before the first push, what's on the server comes down first, then every record this phone made before joining moves to its new id: codes, folders, styles and count lists (hex ids) become `<device prefix><old id>`, and My card (`<own id>.mycard`) becomes the person's; references between records follow (anywhere in a record, whole values or keys), and so do the count list being scanned into and the widget's code. It runs once per server (the prefix it ran for is kept in the ledger) and only for records the server has never had (rev 0), so anything already sent keeps its id. A copy a paired phone sent across (Sync with another device) goes onto the record that phone already sent under its own prefix, this phone's fields on top, not beside it. Written in the app's logic (`crates/logic/src/rekey.rs`, the same file in every new app) rather than in Plenty Core for now: each app pins Core on its own branch, so a Core helper would have meant seven Core branches and pins moved before any app could use it; Core's STATUS says it moves into Plenty Core next. Test: `sync::tests::records_made_before_joining_*`.
- 17 Dec: Restock's "Open in Restock" and Show Restock are built hidden (no Restock door yet; answer S1).
- 17 Dec: Core work goes into the existing `plenty-codes` crate as modules, not new crates (no clashing names).
- 17 Dec: Wi-Fi passwords (C2): Core has no silent key shared by one person's devices yet (Bookmarks' `plenty_crypto::container` needs a password typed once per phone), so a synced Wi-Fi code goes without its password (the phone keeps it); with a key it's sealed (`wifi::for_sync`). Asked of the Plenty Core chat.
- 17 Dec: the look-alike check and Codes' tracking list live in `plenty_codes::link`; the list moves to `plenty_links::clean` (Bookmarks' branch) once both are on main.
- 17 Dec: pixels for PNG/JPEG and the scan-back check come from our SVG through resvg (already in every app through Slint), not a second drawing.
- 17 Dec: a bare 10-digit number reads as an ISBN only with "ISBN", hyphens or an X (it's more often a phone number).
- 17 Dec: contacts and events go to Android's insert screens (Plenty Contacts and Calendar answer them when installed).
- 17 Dec: only `code-scan` joins Core's icons now (Camera needs it); the other 13 stay in the app (handover §12.1 item 9).
- 17 Dec: PDFs draw plain codes as vector squares (`Mark::Squares`); designed codes go in as a sharp picture until `plenty-pdf` takes colours.

- 17 Dec: Wi-Fi passwords (C2), checked: Music's sign-ins and News' feed logins are "sealed" by travelling only between the person's own paired phones (Other ways to sync, end to end) and sit under the Keystore on each phone; Core has no per-person key for the Plenty Connect route. So Codes does the same: paired phones get the whole Wi-Fi code; through Plenty Connect the code goes without its password (each phone keeps its own). Question below.
- 17 Dec: Save and Share use Android's share sheet (Save to Files is in it) rather than a folder picker in 0.1.0; the file kind and size come from Settings › Making codes.
- 17 Dec: History's select starts from ⋮ › Select (tap to choose), so holding never also taps.
- 17 Dec: Plenty Connect's tag call fires Home Assistant's own `tag_scanned` event (so existing tag automations work); the handover's `plenty_tag_scanned` can be added if wanted.
- 17 Dec, Declan ("all yes"): **Wi-Fi passwords sync through Plenty Connect sealed with a password typed once on each phone** (as Bookmarks' locked folders). Built on `rust` 9902317: Settings › Privacy and security › **Wi-Fi passwords on Plenty Connect** (joined only). The first phone sets the password (6 or more characters, PBKDF2 600,000 rounds); a lock (salt, rounds, a check, never the key) goes beside the codes as the person's private `<person>.wifilock` record, the key is kept under this phone's Keystore (`plenty_codes_wifi`), and every Wi-Fi code is sent again with its password sealed (AES-256-GCM, `codescanner::wifi::for_sync`). Each other phone types the same password once; codes that came sealed (kept sealed until then) open. The lock is Plenty Core's `container::Lock` format, written in `codescanner::wifi` because this app's Core (`codes-core`) predates `container`; take Core's when Codes moves to Core 0.30.x. Until the password is set, a Wi-Fi password stays on the phone (and goes to paired phones), as before. Phone check to do: set on one phone, type on a second (needs a second Android device).
- 17 Dec, Declan: **Home Assistant gets its own `tag_scanned` event.** Confirmed in Plenty Connect's `codes-connect` (PR #8, b7a6df8, `server/src/ha.rs` `app_tag`): `POST /api/events/tag_scanned` with `tag_id`, the person and the phone, so existing tag automations work. No change needed.
- 17 Dec, Declan: **every app's backup carries the bin.** Codes' already did (records marked deleted); now each keeps the day it was deleted (`deletedAt`), so its 30 days run on, and what has waited 30 days stays out.
- 17 Dec, Declan: Screens pictures keep showing the app already set up for first open; the privacy round's design calls are accepted as in Plenty Core's STATUS.

- 17 Dec: **released without the phone click-check at Declan's word; he checks after release.** Click-test list left to do: live camera scanning (one code, Keep scanning, Count, torch, zoom, the other camera) and rxing's speed; Scan a picture, a PDF page and the clipboard; reading and writing a real NFC tag; App lock with a PIN, pattern and fingerprint; Join Wi-Fi, Add to contacts, Add to calendar, Open in maps, Call; Save, Share and Export through Android's pickers; the widgets and tile on the home screen; a lookup switched on; a Home Assistant tag, joined and not (Send straight away and Undo); a share of two links; Batch make's list; the beep; the Wi-Fi password lock set on one phone and typed on a second (needs a second Android device).

## Held

Nothing.

## Open questions

None open: Declan answered both on 17 Dec ("all yes"; see Decisions).
