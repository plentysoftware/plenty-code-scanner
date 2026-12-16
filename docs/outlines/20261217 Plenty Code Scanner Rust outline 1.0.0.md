20261217 · Plenty Code Scanner Rust outline · 1.0.0

# Plenty Code Scanner 0.1.0 in Rust: the outline

**For:** Declan, and the next helper. **From:** the Code Scanner helper, 16–17 December 2026, after reading the design handover 1.0.0 (all of it) and its 34 pictures, the family review answers (14 Dec), the new apps and privacy answers 1.2.0 (16 Dec), the rebuild playbook 1.0.0, and Little Joey (newest app on Plenty Core) and Plenty Camera's Scan for shape. **Builds:** Plenty Code Scanner 0.1.0 (beta), a new app, Rust on Plenty Core from the start. Every answer already given is reused; only §12 holds anything new.

## 1. What changes from the handover (Declan's answers)

| Handover said | Now | Why |
|---|---|---|
| §15.7 screenshots while a code is full screen | **Allowed on Show full screen and My card only.** Everywhere else Hide from screenshots (on) holds | Answer C1 (16 Dec) |
| §15.3 Wi-Fi passwords sync like any code | **Sealed** (end to end, Plenty Core's sealing) when a Wi-Fi code syncs through Plenty Connect: the server keeps the network name, never the password. **Sharing** a Wi-Fi code to someone (QR, picture or text) still includes the password, after a short note "This includes the Wi-Fi password" | Answer C2 |
| §2 NFC through a new shell part; live scanning with rxing | Yes (already agreed 14 Dec). The shell's `nfc` part (Little Joey's stickers) grows to read and write any NDEF; live frames come from the shell's camera (`camera::Frame`, as Camera's Scan) and are read by `plenty-codes` | Handover §2, answer 1 |
| §7.10 Going online | Every lookup **off** until switched on, each its own switch, protected (an import can turn one off, never on) | Family answer 27; handover |
| §12.5 Plenty Protect and Camera hand codes over | Camera's Scan hands codes to Codes through the family door ("scan for me"). Plenty Protect's own tools are dropped | Answer 12 (P2) |
| §5.4, §7.3 Open in Restock and Show Restock | **Hidden in 0.1.0**: Restock is out of scope for now (answer S1), so its door doesn't exist yet. The code and the row are built, behind a check that the door resolves (it never does yet) | Answer S1, handover §12.3 |
| §15.2 Folder sharing | **0.2.0**. Folders are private in 0.1.0 | Handover recommendation, Declan's queue |
| Scam text and call checks | Talk's job. Codes keeps **its own** offline check for scanned links | Answer 12 |
| §12.2 Web page | Plenty Connect's web page shows only what's shared with family or publicly. Codes shares nothing in 0.1.0, so its row shows the data is there (counts, storage, Download) and nothing else | Answer 2 (revised) |
| Privacy pieces | Only those that fit: App lock, Hide from screenshots (on), the private folder, Going online, What leaves this phone. The link cleaner fits (scanned links), so it's on | Answer 11 (P1) |

## 2. Takeover

None: a new app. App ID `org.plentysoftware.codescanner` (debug `.debug`), app key `codescanner`, collection `codes`, version 0.1.0, `VERSION_CODE` 1 (APK codes 11, 12, 13 per processor), the family's release key, GPL-3.0, Android 8.0 or newer.

## 3. The repo

`plentysoftware/plenty-code-scanner`, branch `rust`, the Little Joey shape:

- `crates/codescanner`: **the engine**, plain Rust, no screens (§5).
- `crates/logic`: the app logic through a `Phone` trait, testable on a computer: the store, History, saving with Undo and the bin, sync, Settings pages as data.
- `crates/app`: the screens (Slint through `plenty-ui`) and the shell hooks; its own workspace (Slint's screen-reader branch), as every family app.
- `android/`: the Gradle project, the manifest (`org.plentysoftware.shell.PlentyActivity`), the two widgets, the tile, four shortcuts, `proguard-rules.pro`.
- `plenty-core` as a submodule (branch `codes-core` until Core is released).
- `.github/workflows/build.yml` and `release.yml` (signed APKs per processor, GitHub release, published to the Plenty Apps F-Droid repo like the rest of the family).

## 4. Plenty Core pieces (`codes-core`, from main 0.28.0)

Most of what Codes needs is already in Core: reading codes (`plenty-codes`, rxing), the camera's live grey frames, torch, zoom and focus (`plenty-shell::camera`), pickers (`files::Pick::Image`, PDF), PDF pages to pictures and printing, NFC stickers (Little Joey), `plenty-pdf`'s sheets and grids, the QR squares in `plenty-ui`. New, in the existing `plenty-codes` crate (no new crate, no clashing names):

1. `plenty_codes::content`: what a code holds, tried in the handover's order (Home Assistant tag, Wi-Fi, vCard 2.1/3.0/4.0, MeCard, VEVENT, mailto/MATMSG, SMSTO/sms, tel, geo, GS1 Digital Link, URL, GS1 element string, ISBN, GTIN, text), and making each payload back (Wi-Fi escapes, vCard 3.0 for My card). Unknown fields kept.
2. `plenty_codes::gs1`: check digits for every GTIN length, UPC-E to UPC-A, ISBN-10 ↔ 13, the prefix table ("Registered in", books, coupons, in-shop), Application Identifiers (FNC1, `]d2`, `]C1`, `]Q3`, brackets), dates with the DD 00 rule, Digital Link.
3. `plenty_codes::make`: what each of the 12 made formats takes (checked as typed, plain words), the check digit added, and the code's squares or bars through rxing's writers (now a real dependency, not only for tests).
4. `plenty_codes::draw`: a design (colours, fade, corner colours, dots, corners, centre icon or picture with clear space, frame, caption, margin) drawn as our own SVG and as pixels (tiny-skia, BSD-3), with the scan-back check (drawn at 512 px, read back) and the 3:1 contrast check.
5. `plenty_codes::link`: the offline link check: the real site name (public suffix list, `psl` crate), punycode, mixed scripts, look-alike letters, number addresses, user-info, long subdomain chains, plain http, app links, known short-link services; tracking parts taken off with the original kept.
6. `plenty_codes::ndef`: NDEF records both ways (URI with its prefixes, Text, Smart Poster, `text/vcard`, Wi-Fi `application/vnd.wfa.wsc`, Android Application Record).
7. `plenty_codes::labels`: label-sheet presets (21, 24, 65, 14, 8, 1 per sheet, Make your own), places in mm, Start at label, cutting lines; drawn through `plenty-pdf`'s sheets.
8. Shell `nfc` grows: read any tag's NDEF (type, size, used, can be written) and write any NDEF message, format an empty tag, lock after the one question. Shell `screen`: full brightness and keep-on while showing a code, and the per-screen screenshot exception (C1). Clipboard read when asked. Wi-Fi suggestion (Android 11+) or Wi-Fi settings.
9. `plenty-ui`: `FullScreenShow`, the found-codes picture view (numbered boxes), the viewfinder over the camera; icons (code-scan, keep-scanning, count, nfc, label-sheet, batch-make, check-barcode, my-card, show-full-screen, scan-picture, make-code, design-code, link-check); shared words (`plenty_core_…`).

The look-alike check belongs with the link cleaner in `plenty-links` (Bookmarks' branch, not on main yet). Until it lands, `plenty_codes::link` carries the tracking list itself; when both are on main, Codes' tracking list moves to `plenty_links::clean` (one list for the family).

## 5. The engine (`crates/codescanner`), with tests

- `model`: the six record kinds (`code`, `folder`, `style`, `count`, `mycard`, `searchsite`), fields as §9, unknown fields kept, `null` clears, ids with the device prefix (`<personId>.mycard`).
- `kinds`: the 15 read and 12 made formats, their names, the short kind names ("Product", "Link", "Wi-Fi"…), the Make tab's 21 tiles.
- `history`: the same code twice (`times`, `lastSeen`, to the top), day groups ("Today", "Yesterday", "Monday 14 December"), filter, sort, search, Keep scanning's wait, two-frame agreement.
- `batch`: three sources (list, numbers with padding, CSV column), 5,000 at most, every code checked, failures listed in plain words.
- `count`: + and − never below 0, rows at 0 dropped at Finish, Count CSV.
- `wifi`: the sealing rule (C2): the password goes in the sealed part when syncing; sharing adds the note.
- `lookups`: the six services, which fits which code, the request (only the number), the family User-Agent, reading each answer, the 30-day phone-only cache, MusicBrainz's one a second.
- `sites`: the six starting search sites, `{code}` and https checks.
- `settings`: every `codes.` key with its default, phone-only (P) keys, protected keys.
- `export`: JSON (`{"app":"codescanner","format":1,…}`), History CSV with the formula guard, CSV import with the column picked, Count CSV; imports never crash.
- `words`: dates and the result lines in plain Australian English.

## 6. The screens (handover §5, in build order)

1. First open (Core `FirstOpen`, whole-colour logo), Use Plenty Connect?.
2. **Scan**: Single, Keep scanning, Count; Torch, zoom, picture, clipboard, PDF page, switch camera; camera permission the first time.
3. **Results**: product (no lookups, found, not found), book, music, link, link warnings and Show me why, Wi-Fi, medicine/GS1 and Digital Link, contact, event, email, text message, phone, place, text, NFC tag, Home Assistant tag.
4. Scan a picture (one, several, none).
5. **History**: chips, folder chips, private folder, day groups, selecting, filter, sort, empty; Folders, Count lists.
6. **Make**: 21 forms (one pinned Save, "Save your changes?"), Design a code, a made code with its action bar, Save and Share (PNG, JPEG, SVG, PDF), the PDF viewer, Show full screen.
7. Batch make, Label sheet, Check a barcode (`NumberKeypad`), Write an NFC tag, My card and its form.
8. Settings in the family order (Codes: Scanning · Results · Making codes · NFC), ending Help, Send feedback, About, Plenty Software; Search sites; Saved styles.
9. Widgets (Favourite code, Scan), the tile "Scan a code", shortcuts `scan`, `scan_picture`, `make_qr`, `my_card`; intents in (share a picture, PDF or text; open a CSV; NFC only when switched on; the family door's "scan for me").

Bottom bar Scan · History · Make, following Back. Both bars stay over the camera.

## 7. Plenty Connect (`codes-connect`, Rust `server/`, draft PR, tests on GitHub)

`codes` in the fixed collection list (private by default, files by hash for centre pictures, counted in each person's storage); the `ha-tags` feature (`POST /api/ha/tag`, only when an admin ticks "Allow tag scans", plain-words refusal otherwise); the web page's Codes row (data's there, Download). Old apps keep working.

## 8. Order of work

Part A (laptop): this outline → the engine and its tests → Core pieces → the app (screens, Settings, widgets, tile, shortcuts, `android/`, workflows) → Plenty Connect. Push after each, Build green on GitHub. Part B (the Pixel): every screen, rxing's speed (10 frames a second on a 1D code at 1080p cropped), NFC on a tag if Declan has one, screenshots, docs. The main session releases Core, Plenty Connect and the app.

## 9. Checks

Unit tests for every parser both ways, every check digit length, prefixes, link checks against a vector list, make → draw → read back for every format, batch numbering, label places in mm, CSV guard, bad imports. On GitHub: fmt, clippy, tests, licences (`cargo deny`), the app's tests and three debug APKs.

## 10. Laptop rules

`cargo` with `-j 4` only, after `free -g`, in `timeout`; only the engine's own tests locally; no Gradle, no app or Core builds, no test servers on the laptop. Every push gets GitHub's Build.

## 11. Decisions made for Declan (also in STATUS)

- Restock's button built but hidden (no door yet).
- New Core work goes into the existing `plenty-codes` crate, as modules, not new crates.
- `psl` for the public suffix list (MIT/Apache-2.0), checked by `cargo deny`.
- tiny-skia for drawing pixels (BSD-3-Clause), our own SVG writer.

## 12. Truly new questions

None that stop the build. One to confirm later: a Home Assistant tag read with "Send straight away" when the phone isn't on Plenty Connect shows the "go through Plenty Connect" card instead (nothing is sent).
