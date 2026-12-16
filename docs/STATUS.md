# Plenty Code Scanner: status

_Branch `rust`. Version 0.1.0 (beta), VERSION_CODE 1, a new app in Rust on Plenty Core. Under 40 lines._

## Where it's at (17 December 2026, part A in progress)

- **Done:** the outline (`docs/outlines/`); the engine `crates/codescanner` with 23 tests, green on GitHub (records, History, batch, count lists, the Wi-Fi rule, lookups, search sites, settings, JSON/CSV, words); Plenty Core's pieces on `codes-core` (plenty-codes: content, gs1, make, draw, link, ndef, labels, reader; shell: any NFC tag, `handoff`, `screen::allow_while`, NFC and Wi-Fi settings pages; the `code-scan` icon); `android/` (manifest, widgets, tile, four shortcuts, `proguard-rules.pro`) and `release.yml` (signed APKs, GitHub release, plenty-fdroid told).
- **Green on GitHub (17 Dec):** app `rust` 8575b7c (Build), Core `codes-core` 852d773 (Check, scan-back tests included).
- **Not yet:** `crates/logic` and `crates/app` (every screen), so Build runs only the engine's stage; Plenty Connect (`codes`, `ha-tags`).

## Next (part A, in order)

1. `crates/logic` (Little Joey's shape: `Phone` trait, the store's `codes` collection, saving with Undo and the bin, sync with `wifi::for_sync`/`received`, Settings pages as data in the family order, lookups and the 30-day phone-only cache, label sheets through `plenty_pdf::sheet` with `plenty_codes::labels`).
2. `crates/app` (`ui/codes.slint` on plenty-ui; the app's 13 own icons from `docs/designs/Icons/` in `crates/app/ui/icons`); every screen in handover §10; Show full screen and My card call `screen::allow_while(true)`; camera frames through `camera::Frame` into `plenty_codes::reader::frame` with `Agree`; then add the app, clippy-for-Android and APK steps to build.yml (copy Little Joey's).
3. Plenty Connect on `codes-connect` (Rust `server/`, draft PR): `codes` collection, `ha-tags` feature.
4. Merge Core's newest `main` into `codes-core` before finishing.

## Decisions made for Declan

- 17 Dec: Restock's "Open in Restock" and Show Restock are built hidden (no Restock door yet; answer S1).
- 17 Dec: Core work goes into the existing `plenty-codes` crate as modules, not new crates (no clashing names).
- 17 Dec: Wi-Fi passwords (C2): Core has no silent key shared by one person's devices yet (Bookmarks' `plenty_crypto::container` needs a password typed once per phone), so a synced Wi-Fi code goes without its password (the phone keeps it); with a key it's sealed (`wifi::for_sync`). Asked of the Plenty Core chat.
- 17 Dec: the look-alike check and Codes' tracking list live in `plenty_codes::link`; the list moves to `plenty_links::clean` (Bookmarks' branch) once both are on main.
- 17 Dec: pixels for PNG/JPEG and the scan-back check come from our SVG through resvg (already in every app through Slint), not a second drawing.
- 17 Dec: a bare 10-digit number reads as an ISBN only with "ISBN", hyphens or an X (it's more often a phone number).
- 17 Dec: contacts and events go to Android's insert screens (Plenty Contacts and Calendar answer them when installed).
- 17 Dec: only `code-scan` joins Core's icons now (Camera needs it); the other 13 stay in the app (handover §12.1 item 9).
- 17 Dec: PDFs draw plain codes as vector squares (`Mark::Squares`); designed codes go in as a sharp picture until `plenty-pdf` takes colours.

## Held

Nothing.

## Open questions

None new. To confirm later: a Home Assistant tag with "Send straight away" on a phone not on Plenty Connect shows the "go through Plenty Connect" card (nothing sent).
