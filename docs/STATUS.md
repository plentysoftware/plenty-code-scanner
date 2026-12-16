# Plenty Code Scanner: status

_Branch `rust`. Version 0.1.0 (beta), VERSION_CODE 1, a new app in Rust on Plenty Core. Under 40 lines._

## Where it's at (17 December 2026, part A)

- **Done:** outline; engine `crates/codescanner` (23 tests); Core pieces on `codes-core` (852d773, Core main 0.28.0 already merged in); `crates/logic` (store, scans with Undo and the bin, folders, count lists, My card, search sites, Plenty Connect's round with the Wi-Fi rule, Other ways to sync, Settings pages, backups, JSON/CSV, label-sheet PDFs; tests); `crates/app` (Scan with the camera, Keep scanning, Count; results by kind; Scan a picture/PDF/clipboard; History with chips, folders, private folder, select, filter, sort; Make's 21 forms with live preview and read-back; Design; My card; Batch make + label sheet; Check a barcode; Write an NFC tag; Show full screen; Settings; widgets, tile, shortcuts); `android/` (now with the shell's camera part); build.yml makes three debug APKs.
- **Plenty Connect:** `codes-connect`, draft PR plentysoftware/plenty-connect#8 (b7a6df8, all four checks green): `codes` collection, `ha-tags` (`POST /api/v1/ha/tag`, also `/api/ha/tag`; admin "Allow tag scans"), web page row (data and Download only).
- **Green on GitHub (17 Dec):** app `rust` c29e857 (Build: engine and logic tests, licences, the app's tests, clippy for Android, three debug APKs); Core `codes-core` 852d773 (Check); Plenty Connect `codes-connect` b7a6df8 (PR #8, all checks). **Plenty Software row (17 Dec):** Settings › Help's Plenty Software row opens plentysoftware.org (it only logged "not here yet"); `rust` 61dcef6, Build 49861737516 green. Core's `housekeeping-core` makes it work without the case (`Tapped::Open`); add `Tapped::Open(url) => phone.open_link(&url)` when this app takes that Core.

## Next

1. Part B on the Pixel: every screen (camera frames and rxing speed, NFC on a tag), screenshots, docs.
2. Not built yet (small, for part B or 0.1.1): Home Assistant tag sending from the app (server side is ready: `ha-tags`); text shared in from other apps (pictures and PDFs are read); Saved styles' preview; drag to arrange search sites; Open in Restock stays hidden (S1).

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

## Held

Nothing.

## Open questions

- **C2 follow-up:** to sync Wi-Fi passwords through Plenty Connect too, Core needs a key shared by one person's devices. Suggested: a password typed once per phone, as Bookmarks' locked folders do (`plenty_crypto::container`); until then the password stays on the phone (and goes to paired phones). Yes?
- **Home Assistant event:** keep `tag_scanned` (works with existing automations), or also fire `plenty_tag_scanned`? Suggested: keep `tag_scanned`. To confirm later: a Home Assistant tag with "Send straight away" on a phone not on Plenty Connect shows the "go through Plenty Connect" card (nothing sent).
