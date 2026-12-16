20261214 · Plenty Code Scanner design handover · 1.0.0

# Plenty Code Scanner: design handover

**For:** Claude Code, building Plenty Code Scanner in Rust on Plenty Core. **From:** the Plenty Code Scanner design chat, 14 December 2026, after reading the Plenty Software Standard 3.2.0, the app layout sheet 2.2.0 (PDF and HTML), the new-app starter 3.2.0, Atharok's Barcode Scanner (ideas only), the Open Food Facts, MusicBrainz and GS1 Australia documentation, and the `rxing` crate's documentation. **Replaces:** nothing (first handover).

## Contents

1. Read this first
2. Decisions Declan made
3. The app: what stays the same
4. Today's app against the Standard (new app: skipped)
5. The screens
6. New in this release
7. Settings
8. Rules the engine must keep
9. Data
10. Inventory
11. Crates (and the shell)
12. For Plenty Core, Plenty Connect and other apps
13. Order of work
14. Checks
15. Still open
16. Pictures and where the files go

---

## 1. Read this first

- **The job:** build Plenty Code Scanner (home name **Codes**), a new app: an all-in-one scanner and maker for barcodes, QR codes and NFC tags. It reads every common code from the camera, a picture, a screenshot, a share, the clipboard, a PDF page and NFC tags; says what each code is; looks products up (only when the person switches a lookup on); keeps a History; makes and designs codes; saves, prints and shows them; and syncs through Plenty Connect.
- **Rust on Plenty Core**, version 0.1.0 (beta). Non-Rust parts only in Plenty Core's shell, and only those in §11.
- **What not to change without asking:** the name, home name, app ID, colours, icon, the three tabs, the Settings order, every word on the screens in §5, and the rule that nothing leaves the phone unless the person switched it on.
- **Ideas from** Atharok's Barcode Scanner (GPL-3.0). No code is copied from it, or from ZXing Android, Binary Eye or anyone else.
- **Where to ask:** anything not settled here goes in `docs/STATUS.md` under Open questions, and back to a design chat for anything a person sees.

## 2. Decisions Declan made

| Decision | Why |
|---|---|
| Name **Plenty Code Scanner**, home name **Codes**, repo `plenty-code-scanner`, app ID `org.plentysoftware.codescanner`, collection `codes` (14 December 2026) | "Scanner" alone would mix up with Files' Scan tab and Camera's Scan mode |
| Icon 1, **Viewfinder**: a small QR in scanner corners with the scan line in the accent (14 December 2026) | Reads as "scan" at a glance |
| App colour **violet #5E35B1**, accent **aqua #4DD0E1** (14 December 2026; lime turned down) | Brighter than Calendar and Notes; no other app uses aqua |
| Bottom bar **Scan / History / Make** (14 December 2026) | Three jobs: read, keep, make |
| **Both bars stay on the Scan tab** over the camera (14 December 2026) | Tabs stay one tap away |
| **Live scanning in Rust**: CameraX frames go to `rxing` in Rust, the same reader as pictures. zxing-android-embedded only if rxing proves too slow on the Pixel 9a (14 December 2026) | Rust wherever possible; one reader for everything |
| **NFC tags** read and written, through a new shell part (14 December 2026) | Fits an all-in-one scanner; Android's NFC classes are Java only |
| **Every product lookup off to start with**; each service its own switch (14 December 2026) | Nothing leaves the phone unless the person chooses |
| **Restock:** a "Show Restock" switch, on by default, shown only when Restock is on the phone. Products get a full-width **Open in Restock** button, with the normal result still shown. Restock opens the product if it's in the pantry, otherwise searches for it ready to add to the pantry. Restock is not a tab (14 December 2026) | Declan's words |
| Product result action row: **Copy · Search · To Do · Edit a copy** (14 December 2026) | Restock has its own button |
| The code maker has **every colour, colour fades, more dot and corner shapes, frames and captions, your own photo or logo in the middle**, saved styles; each made code can be viewed, saved, shared and printed as **PNG, JPEG, SVG and PDF**, and the PDF viewed first (14 December 2026) | Declan's words |
| All 11 extras: batch making, full-screen show, My card, Check a barcode, GS1 Digital Link, scan from anywhere (share, screenshot, clipboard, PDF page, several codes in one picture), your own search sites, a private folder, scanning options, NFC tags, Home Assistant tags (14 December 2026) | All-in-one |
| Plenty Protect and Camera's Scan mode hand codes to Codes through the family door: one scanner in the family (14 December 2026) | Uniformity |
| Plain Australian English, Android only, no Claude credit anywhere | The Standard |

## 3. The app: what stays the same

| | |
|---|---|
| Full name | Plenty Code Scanner |
| Home name | Codes |
| Short name (Settings header, own section label) | Codes |
| App ID | `org.plentysoftware.codescanner` (debug: `.debug`) |
| Repo | `plentysoftware/plenty-code-scanner` (Declan creates it: §15) |
| Signing | The family's one release key |
| App colour | #5E35B1 (white text 8.0:1). Chosen tab's pill #7B57C9 |
| Accent | #4DD0E1 (on true black 11.4:1; dark text #141414 on it 10.0:1). In the Light theme Plenty Core darkens it for text, as §5.3 says |
| Icon | `Plenty Code Scanner.svg`; themed one-colour icon `Plenty Code Scanner themed.svg` |
| Bars | Bottom bar Scan / History / Make. No Settings tab. A made code's own screen has an action bar |
| Theme | True black by default; Light and Dark in Make it yours |
| Version | 0.1.0, `VERSION_CODE` 1; APK codes 11 (armv7), 12 (x86_64), 13 (arm64), as Standard §15 says |
| Licence | GPL-3.0 |
| Android | 8.0 or newer |

**The F-Droid listing, README and website** say: "Scan and make barcodes, QR codes and NFC tags. Everything stays on your phone unless you choose a lookup." Group: Tools.

## 4. Today's app against the Standard

New app: skipped.

## 5. The screens

Every screen follows the layout sheet. Pictures are named `20261214 Plenty Code Scanner <screen>.png` (§16). Words below are exact.

### 5.1 First open (`First open`)
Icon; **Plenty Code Scanner**; "Your scans and the codes you make stay on this phone. Product lookups are off until you turn them on, and only ever send the barcode number. No ads, no tracking, no account."; **Start fresh** (main); **Bring in a backup**; **Join Plenty Connect** (one-colour Plenty Connect logo); **Read the privacy policy**. "Use Plenty Connect?" replaces it when the phone has joined, listing: Scanned codes · Made codes and styles · Folders · Count lists · My card · Settings. No steps follow: everything has a default. Camera permission is asked the first time the Scan tab opens: "Allow the camera · Codes needs it to see codes. Pictures never leave your phone."

### 5.2 Scan tab (`Scan`)
- Top bar: title **Scan**; icons Torch, Scan a picture, ⋮, cog. Chips: **Single · Keep scanning · Count** (remembered).
- The camera fills the space between the bars. Viewfinder corners in white, the scan line in the accent. A found code gets an accent box drawn round where it is.
- Under the viewfinder: "Point at a barcode or QR code" and zoom buttons 1× · 2× · 4× (the chosen one filled in the accent). Pinch zooms; tap focuses.
- ⋮: Scan a picture · Scan from the clipboard · Scan a PDF page · Switch camera · Help with scanning.
- **Single:** a found code beeps and buzzes (as set) and opens its result (§5.4).
- When NFC is on and "Read tags while Codes is open" is on, a tag tapped to the phone opens its result from any tab.
- Over the lock screen: no (Codes never shows over the lock screen; the tile asks Android to unlock first).

### 5.3 Keep scanning (`Scan keep scanning`) and Count (`Scan count`)
- **Keep scanning:** the camera stays up. A card above the bottom bar shows "12 scanned", "Beeps on each new code", the last three (kind icon, title, format, "just now" / "8 s ago"), and **Done** (main). The same code is not added twice within the wait set in Settings (1 second by default); a code already in History is added again and marked "Scanned 3 times". Done opens History with the new ones chosen as a selection.
- **Count:** a short camera strip at the top ("Scan to add one"), the list's name ("Pantry stocktake", renamable by tapping), "23 items · 5 kinds", and one row per code: title, format, − and + (44 by 44 at least, labelled "One less Rolled oats" / "One more …"), the number. **Finish and save** keeps the count list (kind `count`) and offers Export as CSV. A count list can be reopened and carried on.

### 5.4 Results
A result is a sub-screen: back · a short name for the kind ("Product", "Link", "Wi-Fi", "Medicine", "NFC tag", "Contact", "Event", "Book", "Music", "Text") · Favourite · Share · ⋮. ⋮ holds: Edit a copy · Move to a folder · Keep on this phone only · Move to the private folder · Write to an NFC tag · Show the raw text · Move to the bin.

Every result starts with a card: the code's picture (drawn again from the text, not a photo), the title, the format and kind, what the offline reading found (country, check digit), and when it was scanned.

**A product (`Result product`):** action row **Copy · Search · To Do · Edit a copy**; then **Open in Restock** (full width, accent, shopping-cart icon) with the line "In your pantry · opens it in Restock" or "Not in your pantry · search in Restock"; then, when a lookup is on and found it, a card labelled "From Open Food Facts" (or the service): picture (when "Show product pictures" is on), name, brand and size, Nutri-Score and NOVA as labelled tags, a "Per 100 g" table, Ingredients, Allergens, and "Added by people on Open Food Facts and may be out of date. Fix it on Open Food Facts". With no lookup on: a card "No lookups are on · Turn one on in Privacy and security › Going online". Not found: "Not on Open Food Facts yet · Add it on Open Food Facts". Then a "Yours" card: Folder · Tags · Add a note.

**A book:** the same layout from Open Library (title, author, publisher, year, pages, cover when pictures are on). **Music:** from MusicBrainz (album, artist, year, tracks count, label).

**A link (`Result link`):** "Goes to" with the real site name in large type (worked out with the public suffix list) and the full link under it; "Checks": Secure link (https) · Plain letters, not a look-alike name · "2 tracking parts taken off · Show the original"; "Checked on this phone. Nothing was sent anywhere."; Copy · Add to Notes (outlined); **Open in the browser** (main). Links are never opened by themselves.

**A link warning (`Result link warning`):** a warning card (watch level) above "Goes to", worst first: "Look-alike name · The “rn” in this name looks like “m”. It could be pretending to be bluegumbank.com.au." · "1 more: not a secure link (http)" · **Show me why**. The suspicious letters are marked in the name. Copy · Open anyway (outlined); **Don't open it** (main, goes back). Other warning titles: "Short link · Codes can't see where it goes until it opens." (with **Find out where it goes** when that Going online switch is on), "A number, not a name · This link goes to an address with no website name.", "Not a secure link · Anyone on the same network could see or change this page.", "Opens an app · This link opens another app on your phone, not a website."

**Wi-Fi (`Result Wi-Fi`):** Network: Name · Security · Password (hidden, Show, Copy). "On Android 11 and newer, Android asks you to confirm the network. On older phones the password is copied and Wi-Fi settings open." Copy password · Make a copy (outlined); **Connect to this network** (main).

**A medicine or GS1 code (`Result medicine`):** "From the code": Product number · Use by (with "In 3 years" or "Passed 4 days ago" in the "over" colour and a ⚠) · Batch · Serial · Made in. Action row Copy · Search · To Do (adds "Check: <title>" due a week before the use-by date) · Edit a copy. A card: "Codes shows what the code says. It doesn't give medical advice: check the packet, or ask a pharmacist." Then Folder · Add a note. GS1 Digital Link QR codes show the same way, with "Open the brand's page" under ⋮.

**Contact:** name, phone, email, work, address; **Add to contacts** (main; Plenty Contacts through the family door, else Android's), Call · Message · Email as the action row. **Event:** title, when (Australian dates), where; **Add to calendar** (main; Plenty Calendar through the door, else Android's). **Email / text message / phone / place:** the fields, and Write the email · Send the message · Call · Open in Maps (Plenty Maps through the door when it's on the phone). **Text:** the text, Copy (main), Search.

**An NFC tag (`Result NFC tag`):** "NFC tag · Home Assistant" (or the kind of record); "NTAG215 · 46 of 504 bytes used"; "Can be written" or "Locked"; "On the tag": Kind · Tag · Link. A Home Assistant tag adds: "Sent through Plenty Family as Declan. Your admin has allowed Home Assistant tags on the server. Nothing goes to home-assistant.io." Copy · Write to another tag (outlined); **Send to Home Assistant** (main). Without Plenty Connect or the server feature: "Home Assistant tags go through Plenty Connect. Join a server whose admin allows them." An NFC tag holding a link, Wi-Fi, contact or text shows that kind's result, with the tag card on top.

### 5.5 Scan a picture (`Scan a picture`)
After picking a picture, a screenshot, a share or a PDF page: the picture with an accent box and number on each code found; "3 codes found. Pick one, or keep them all."; one row per code (number, title, kind); **Keep all 3** (main). One code goes straight to its result. None: "No codes found in this picture. Try a sharper picture, or crop closer to the code."

### 5.6 History tab (`History`, `History empty`, `History selecting`)
- Top bar: **History**; filter, sort, ⋮, cog; search bar **Search codes**; chips **All · Scanned · Made · Favourites**.
- Folder chips on the plain background under the bar ("Pantry · 14", "Garage · 6", "Work"), then a "Private" chip when the private folder has something (opens behind App lock).
- Cards grouped by day ("Today", "Yesterday", "Monday 14 December"): kind icon, title, "format · kind · time", a filled star for favourites, "Made" for made codes.
- Tap opens; long-press selects: "✕ · 2 selected · Move to a folder · Share · Move to the bin · ⋮ (Select all · Export as CSV · Add to a label sheet · Keep on this phone only)".
- Filter: Kind of content · Format · Folder · Has a note. Sort: Newest · Oldest · Name · Most scanned.
- ⋮: Folders (manage) · Count lists · Export History.
- Empty: "Nothing scanned yet" · "Codes you scan and make show up here." · **Scan a code**. No search, chips or folder chips while empty.

### 5.7 Make tab (`Make`)
Title **Make**; ⋮, cog. Grids of tiles:
- **QR codes:** Link · Text · Wi-Fi · Contact · Event · Email · Text message · Phone · Place.
- **Barcodes:** EAN-13 · EAN-8 · UPC-A · UPC-E · Code 128 · Code 39 · Code 93 · Codabar · ITF.
- **Other 2D codes:** Data Matrix · PDF 417 · Aztec.
- **Tools:** My card · Batch make · Label sheet · Check a barcode · Write an NFC tag · Scan a picture.

### 5.8 Make a code (`Make Wi-Fi form`)
A full-screen form with one **Save** pinned at the bottom. A live preview at the top with "Read back on this phone: it scans." (or a warning when it doesn't). Fields per kind (Wi-Fi: Network name · Password (Show) · Security (WPA2 or WPA3 / WPA / WEP / None) · Hidden network; all kinds: Name in History · Design ›). Barcodes check what's typed as it's typed ("EAN-13 takes 12 or 13 digits"; "Code 39 takes A to Z, 0 to 9 and - . $ / + % and space") and add the check digit. Leaving with changes asks once: "Save your changes?".

### 5.9 Design a code (`Design a code`)
- Preview card with **Scans well (checked on this phone)** or "⚠ Might not scan: try more contrast or a smaller picture in the middle".
- **Saved styles** chips (Plain · your styles · **+ Save this style**).
- **Colours:** One colour · Fade · Corners apart; Code, from · Code, to · Fade direction · Background · See-through background. Colours come from Plenty Core's `ColourPicker` (any colour, plus a hex box).
- **Dots:** Square · Rounded · Round · Diamond · Bars. **Corners:** Square · Rounded · Round · Leaf.
- **In the middle:** Nothing · An icon (from a set: Wi-Fi, link, phone, email, place, contact, shop, home) · **Your photo or logo** (Android's photo picker, cropped square or round, location and other details stripped). Shape · Clear space around it.
- **Frame and words:** Frame (None · Rounded · Label below) · Caption · Caption font (Regular · Bold).
- **Reading:** Error correction (Low · Medium · Quartile · High; goes to High by itself when something sits in the middle, with a note) · Margin.
- One **Save** at the bottom. Barcodes (1D) get the colours, margin, caption and frame only.

### 5.10 A made code (`Made code`)
Sub-screen: back · the code's name · Favourite · Edit · ⋮ (Duplicate · Move to a folder · Write to an NFC tag · Add to a label sheet · Keep on this phone only · Move to the bin). The designed code large; "Scans well"; Kind · the main field (Network, Link…) · Made · Folder · "Scanned by others · Not tracked · Codes never counts who scans your codes". An **action bar**: **Show** (accent pill) · Save · Share · Print · Design.

### 5.11 Save (`Save a code`)
Preview; **Kind of file** as four choice cards: **PNG** "Sharp picture, see-through allowed" · **JPEG** "Smaller picture, for messages" · **SVG** "Any size, for printers and designers" · **PDF** "A page, ready to print". Picture: Size (512, 1024, 2048, 4096 px) · Margin · Caption (Include / Leave out). PDF: Page (A4 · Letter · Label sheet ›) · Code size on the page (5, 8, 10, 15 cm). JPEG: Quality. Where: Folder (Pictures › Codes by default, or any folder) · File name. **View first** (opens the picture or the PDF in a viewer) · **Copy picture** (outlined); **Save** (main). Share uses the same choices, then the share sheet.

### 5.12 Show full screen (`Show full screen`)
No bars (an agreed exception, like Camera's viewfinder). White background whatever the theme; the name at the top; the code as large as fits with its margin; the caption; "Brightness turned up · Tap to close". Brightness goes to full and the screen stays on while it shows, then goes back. Sideways shows wide barcodes larger. Back or a tap closes it.

### 5.13 Batch make (`Batch make`)
Source: **A list · Numbers · A CSV file**. Numbers: Start at · Finish at · Before each · After each · Digits (padding). A list: a long text box, one per line. A CSV file: pick the file, pick the column, the first row's a heading (switch). A card: "Makes 500 codes" · "TUB-0001, TUB-0002 … TUB-0500". Codes: Kind · Text under each · Design. When they're made: Save to History (a folder, new or old; or Don't save) · Then (Make a label sheet · Save as pictures (a zip) · Nothing). **Make 500 codes** (main). Limit 5,000 at a time; a progress dialog "Making codes… 40%".

### 5.14 Label sheet (`Label sheet`)
Preview of the page (labels drawn, "Page 1 of 24 · TUB-0001 to TUB-0021"); Paper (A4 · Letter); Labels (presets by size: 21 per sheet 63.5 × 38.1 mm, 24 per sheet 64 × 33.9 mm, 65 per sheet 38.1 × 21.2 mm, 14 per sheet 99.1 × 38.1 mm, 8 per sheet 99.1 × 67.7 mm, 1 per sheet, Make your own (rows, columns, label size, gaps, margins)); Start at label (with "Skip labels already used on a part sheet"); Cutting lines. One code on every label, or many (from Batch make or a selection in History). **Save as PDF** · **View the PDF** (outlined); **Print** (main).

### 5.15 Check a barcode (`Check a barcode`)
A number box (digits keypad, `NumberKeypad`); as it's typed: the kind it fits, whether the check digit's right ("Check digit's right" / "Check digit's wrong: it should be 5" / "Needs a check digit: 5"), where it was registered ("Australia (prefix 93)"), what that prefix is used for ("A product sold in shops", "A book (ISBN)", "A coupon", "For use inside a shop only"), and the barcode drawn. Search · Copy (outlined); **Make this barcode** (main).

### 5.16 Write an NFC tag (`Write an NFC tag`)
What goes on the tag: From (one of your codes, or type something new: Link · Text · Wi-Fi · Contact · Home Assistant tag · Open an app) · Size ("62 bytes · fits most tags"); **Lock the tag after writing** (off; "Nobody can change it after this, not even you"); a big area: "Hold a tag to the back of the phone" · "Keep it there until the phone buzzes. Writing replaces what's on the tag now."; **Cancel**. Locking asks once: "Lock this tag for good? · Nobody can change it after this, not even you. · **Lock it** (red) · Cancel". After: "Written · 62 of 504 bytes used" or a plain-words problem ("This tag's too small: it holds 137 bytes", "This tag's locked", "Moved too soon. Hold it still and try again").

### 5.17 My card (`My card`)
Your contact as a QR code on white; your name under it. "What's in it": Name · Mobile · Email · Work · Address, each with a switch (switched off fields stay out of the code). Share · Write to NFC tag (outlined); **Show full screen** (main). Edit opens a form (Save pinned). The first time: "Make my card · Fill it in, or start from a contact".

### 5.18 Widgets, tile and shortcuts (`Widgets tile and shortcuts`)
- **Favourite code** widget (resizable): one chosen code with its name; tap shows it full screen. Setup picks the code.
- **Scan** widget (1 × 1): opens the Scan tab.
- **Quick Settings tile** "Scan a code": opens the Scan tab; Android asks to unlock first.
- **Shortcuts** (hold the icon): Scan · Scan a picture · Make a QR code · My card.

### 5.19 Settings (`Settings`, `Settings …`)
§7 lists every row. Pictures: the main page, Plenty Connect, Scanning, Results, Making codes, NFC, Privacy and security.

### 5.20 Other screens drawn in words (no picture)
- **Folders** (History ⋮): a list of folders with counts; + New folder (name; a colour from the family's chart palette); rename, move to the bin. Folders can be private (behind App lock).
- **Count lists** (History ⋮): each list with its date and total; opens it; Export as CSV.
- **Search sites** (Settings › Results): a list, drag to arrange, + Add a site (Name; Address with `{code}` where the code goes, checked to start with https://). Starting list: DuckDuckGo · Google · eBay · Bunnings · Booktopia (books) · Discogs (music). Search on a result opens a ⋮-style menu of them, then the browser.
- **Saved styles** (Settings › Making codes): the styles, each with a small preview; rename, edit, move to the bin.
- **Show me why** (link warning): a full screen explaining each check in plain words, with the parts of the link marked.
- **The private folder:** needs App lock on; opens with fingerprint, face or PIN each time; things in it never show in the widget, the share sheet preview, or search outside it.
- **The PDF viewer** (View first, View the PDF): Plenty Core's PDF page viewer, pages to pictures through `PdfRenderer`, with Save, Share and Print in an action bar.

## 6. New in this release

Everything (new app). Each item in §10 is approved.

## 7. Settings

Keys start with `codes.`. **P** marks phone-only (never synced, never in a Transfer file; kept in backups of this phone only).

### 7.1 The main page

1. Plenty Connect · Other ways to sync
2. Your data · Backups · Recycle bin
3. **Codes:** Scanning · Results · Making codes · NFC
4. Notifications: **hidden** (Codes has none)
5. Permissions
6. Look and feel: Make it yours · Accessibility · Language and region · Format
7. Privacy and security
8. Advanced: **hidden**
9. Help and About: Help · Send feedback · About · Plenty Software

Header card: the icon on a violet tile · **Codes** · "Scanning, making codes and how Codes syncs".

### 7.2 Scanning ("What happens when Codes finds a code")

| Row | Values · default | Key |
|---|---|---|
| **When a code is found** | | |
| Beep | on/off · on | `codes.scan.beep` |
| Buzz | on/off · on | `codes.scan.buzz` |
| Save to History | on/off · on | `codes.scan.save` |
| Copy it by itself | on/off · off | `codes.scan.autocopy` |
| Keep scanning: wait between codes | ½ s, 1 s, 2 s, 3 s · 1 s | `codes.scan.wait` |
| **Camera** | | |
| Codes opens on | Scan, History, Make · Scan | `codes.start_tab` |
| Camera | Back, Front · Back | `codes.scan.camera` **P** |
| Keep the screen on while scanning | on/off · on | `codes.scan.keep_on` |
| Torch starts on | on/off · off | `codes.scan.torch` |
| **Codes to look for** | | |
| Kinds | a tick list of the 15 (QR, Data Matrix, PDF 417, Aztec, MaxiCode (read only), EAN-13, EAN-8, UPC-A, UPC-E, Code 128, Code 39, Code 93, Codabar, ITF, GS1 DataBar (read only)) · all | `codes.scan.formats` |
| Light-on-dark codes | on/off · on | `codes.scan.inverted` |
| Look harder ("Finds worn or tiny codes. Uses a little more battery") | on/off · on | `codes.scan.try_harder` |
| **Duplicates** | | |
| Warn when scanned before | on/off · on | `codes.scan.dup_warn` |

### 7.3 Results ("What Codes shows and offers after a scan")

| Row | Values · default | Key |
|---|---|---|
| **Links** | | |
| Take tracking off links | on/off · on | `codes.links.strip_tracking` |
| Look-alike warnings | **Always on** (ⓘ "Codes always checks links for names pretending to be another website. It's done on this phone.") | — |
| Ask which browser each time | on/off · off | `codes.links.ask_browser` |
| **Products** | | |
| Product lookups ("Switched on in Privacy and security › Going online") | shows "1 of 6 on" · opens Going online | — |
| Show product pictures | on/off · on (only fetched when a lookup's on) | `codes.lookup.pictures` |
| Search sites | a list · 6 sites | `codes.search_sites` (records, §9) |
| **Other Plenty apps** | | |
| Show Restock ("Adds Open in Restock to products"; row shown only when Restock is on the phone) | on/off · on | `codes.restock.show` |
| To Do list for products | any To Do list · Shopping (shown only with To Do on the phone) | `codes.todo.list` |
| Home Assistant tags ("Sent through Plenty Connect") | Ask first, Send straight away · Ask first | `codes.ha.mode` |

### 7.4 Making codes ("How new codes look and save to start with")

| Row | Values · default | Key |
|---|---|---|
| **New codes start with** | | |
| Code colour | colour · #000000 | `codes.make.fg` |
| Background | colour · #FFFFFF | `codes.make.bg` |
| Dots | Square, Rounded, Round, Diamond, Bars · Square | `codes.make.dots` |
| Corners | Square, Rounded, Round, Leaf · Square | `codes.make.corners` |
| Error correction | Low, Medium, Quartile, High · Medium | `codes.make.ecc` |
| Margin | 0 to 10 dots · 4 | `codes.make.margin` |
| **Saving** | | |
| Kind of file | PNG, JPEG, SVG, PDF · PNG | `codes.save.kind` |
| Size | 512, 1024, 2048, 4096 px · 1024 | `codes.save.size` |
| Folder | a folder · Pictures › Codes | `codes.save.folder` **P** |
| **Yours** | | |
| Saved styles | › | (records) |
| My card | › | (record) |
| **Label sheets** | | |
| Paper | A4, Letter · A4 | `codes.labels.paper` |
| Labels | the presets · 21 per sheet | `codes.labels.preset` |

### 7.5 NFC ("Reading and writing tags you tap to the phone")

| Row | Values · default | Key |
|---|---|---|
| Warning card when NFC is off: "NFC is off on this phone · Codes can't read or write tags until it's on. · Fix it" (opens Android's NFC settings). Phones with no NFC: "This phone has no NFC" and the rows hide | | |
| Read tags while Codes is open | on/off · on | `codes.nfc.read_open` |
| Open Codes when a tag with a link is tapped | on/off · off | `codes.nfc.open_on_tap` **P** |
| Ask before locking a tag | **Always on** | — |

### 7.6 Plenty Connect

The Standard's page (§8.3). **What this app sends:** Scanned codes · Made codes and styles · Folders · Count lists · My card · Settings (all on). **Stays on this phone:** "Stays on this phone, never sent: saved product lookups, the camera you chose, the folder codes save to and the NFC choices for this phone." Codes marked "Keep on this phone only" never sync either.

### 7.7 Other ways to sync, Your data, Backups, Recycle bin

The Standard's pages. **Your data › Other apps and files:** Bring in a CSV (pick the column with the codes; adds them to History) · Export History as CSV · Export count lists as CSV · Export as JSON. **Choose what to export** ticks: Scanned codes · Made codes and styles · Folders · Count lists · My card · Search sites · Settings · Plenty Connect details. Backups: shown (Codes keeps people's things).

### 7.8 Permissions

| Row | Reason |
|---|---|
| Camera | "So Codes can see codes. Pictures never leave your phone." |
| NFC (shows Android's NFC switch state; no prompt) | "To read and write tags. Only while Codes is open." |

Never asks for: location, contacts, storage (uses Android's pickers), notifications, the microphone. Then **App permissions** (Android's page).

### 7.9 Make it yours

Widgets: Add the Favourite code widget · Add the Scan widget · Add the Quick Settings tile · Widget style (Match the app / Light / Dark) · "Hold the Codes icon for Scan, Scan a picture, Make a QR code and My card." Then the Standard's rows. Names under the tabs: shown.

### 7.10 Privacy and security

| Row | Values · default | Key |
|---|---|---|
| App lock | Off / PIN / pattern / fingerprint · Off | Plenty Core's |
| Hide from screenshots | on (the Standard's rule; see §15 item 7 for full-screen codes) | Plenty Core's |
| Private folder ("Keeps chosen codes behind App lock") | "Needs App lock" until it's on; then on/off · off | `codes.private.on` |
| **Going online** (each "… · sends the barcode number") | | |
| Open Food Facts (Food) | off | `codes.online.off` |
| Open Beauty Facts (Make-up and skin care) | off | `codes.online.obf` |
| Open Pet Food Facts (Pet food) | off | `codes.online.opff` |
| Open Products Facts (Everything else) | off | `codes.online.opf` |
| Open Library (Books) | off | `codes.online.openlibrary` |
| MusicBrainz (CDs and records) | off | `codes.online.musicbrainz` |
| Find out where short links go ("Asks the short link's website, without opening the page") | off | `codes.online.unshorten` |
| What leaves this phone › · Our promise › | | |

All Going online switches are protected (an import can turn one off, never on).

### 7.11 Help and About

Help (the repo's `#help`), Send feedback, About (Credits: rxing and every crate, Open Food Facts, Open Beauty Facts, Open Pet Food Facts, Open Products Facts (ODbL), Open Library, MusicBrainz, GS1 prefixes; "Ideas from Barcode Scanner by Atharok"), Plenty Software.

## 8. Rules the engine must keep

- **Reading:** `rxing` with the chosen formats; "Look harder" sets try-harder; light-on-dark tries the inverted picture too. Camera frames: the luminance plane only, cropped to the viewfinder plus a margin, at most 15 frames a second, never stored. A code must be read the same in two frames in a row before it counts (stops misreads of 1D codes).
- **Several codes:** pictures use rxing's multi-reader; up to 20 per picture.
- **GTIN check digits** (EAN-8, EAN-13, UPC-A, UPC-E, GTIN-14): the GS1 mod-10 sum. UPC-E expands to UPC-A for lookups. ISBN-10 converts to ISBN-13 (978 prefix) and back.
- **Country of registration:** the GS1 prefix table (first three digits), offline, kept in Plenty Core with its date. Prefixes 978–979 are books, 977 serials, 20–29 in-shop use, 99 coupons, 02/04 restricted. Say "Registered in", never "Made in" (except where a GS1 AI states origin, AI 422).
- **GS1 element strings** (FNC1 / `]d2`, `]C1`, `]Q3`): parse the Application Identifiers table (at least 00, 01, 02, 10, 11, 13, 15, 17, 21, 30, 37, 310n–369n weights and measures, 392n/393n prices, 400, 410–414, 422, 7003, 8200); dates YYMMDD with DD 00 meaning the month's last day, the century per the GS1 rule. **GS1 Digital Link:** any https link whose path holds `/01/<gtin>` (with optional `/10/`, `/21/`, `/22/`, and `?17=` etc.) reads as a product with those details; the link itself opens only from ⋮.
- **Content kinds**, in this order of trying: Home Assistant tag (`https://www.home-assistant.io/tag/<id>`) · Wi-Fi (`WIFI:` with `S`, `T`, `P`, `H`, escapes `\;` `\,` `\:` `\\`) · vCard (2.1, 3.0, 4.0) · MeCard · iCalendar `VEVENT` · `mailto:` / `MATMSG:` · `SMSTO:` / `sms:` · `tel:` · `geo:` · GS1 Digital Link · a URL (any scheme; `intent:` and app schemes show "Opens an app") · GS1 element string · ISBN · product GTIN · text. Unknown fields are kept.
- **Link checks** (offline): the real site name from the public suffix list; flag punycode (`xn--`), mixed scripts in one label, confusable letters ("rn"/"m", "vv"/"w", "0"/"o", "1"/"l", and the Unicode confusables table), IP-address hosts, `http:`, user-info before the host (`user@host`), very long subdomain chains, and known short-link services (a list in Plenty Core, updated with releases). Tracking parts taken off: `utm_*`, `fbclid`, `gclid`, `dclid`, `gbraid`, `wbraid`, `msclkid`, `mc_cid`, `mc_eid`, `igshid`, `si` (on YouTube and Spotify only), `ref_src`, `_hsenc`, `_hsmi`, `yclid`, `twclid` (list in Plenty Core). The original is always kept and shown on request.
- **Find out where it goes:** follows up to 10 redirects with HEAD requests (GET only when HEAD is refused, reading no body), no cookies, the family User-Agent, a 10-second limit; never local or file addresses.
- **Lookups:** one request per scan per switched-on service that fits the code (food/beauty/pet/products by GTIN; Open Library by ISBN; MusicBrainz by barcode, release search), sending only the number, with the User-Agent `PlentyCodeScanner/<version> (https://plentysoftware.org; support@plentysoftware.org)`. MusicBrainz at most one request a second. Results kept on the phone for 30 days (phone-only cache); "Look up again" under ⋮. Offline: the cached result with "Saved 3 days ago".
- **Making:** QR versions 1–40, the error correction chosen (High forced when something's in the middle covering more than 7% of the area; a centre picture never covers more than 20%). 1D codes: the format's character set and length checked as typed; check digits added. Wi-Fi codes escape special characters. vCard 3.0 for My card and contacts.
- **Scan-back check:** every design is drawn at 512 px and read back with plenty-scan; "Scans well" only when it reads the same text. Contrast between code and background below 3:1 shows the warning too.
- **Drawing:** SVG is written by our own writer (exact shapes, no rasters except a centre picture, embedded as PNG); PNG and JPEG from the same drawing with tiny-skia; PDF through Plenty Core's pdf piece with real vector shapes. Sizes in px for pictures, mm for PDF and labels. Colour fades are linear between two colours at the chosen angle; "Corners apart" colours the three finder corners separately.
- **Batch:** at most 5,000 codes a run; numbers padded to the digits chosen; each made code checked; any that fail are listed with the rule they broke ("3 couldn't be made: EAN-13 takes digits only").
- **Count:** + and − never go below 0; reaching 0 asks nothing and keeps the row with 0 until Finish (rows at 0 are dropped then).
- **NFC:** reads NDEF (URI, Text, Smart Poster, MIME `text/vcard`, `application/vnd.wfa.wsc` Wi-Fi, Android Application Record) on NTAG/Ultralight, MIFARE Classic where the phone supports it (read only), and ISO-DEP NDEF. Writes NDEF only; formats an empty NDEF-formatable tag; locking uses Android's make-read-only after the one question. Tag ids are shown only in "Show the raw text".
- **Home Assistant:** "Ask first" shows the result with Send to Home Assistant; "Send straight away" sends on reading, then shows "Sent to Home Assistant" with Undo for 5 seconds (no send happens until then).
- **Duplicates:** the same format and text within History count as the same code: `times` goes up, `lastSeen` changes, and the record moves to the top.
- **Private folder:** opening it needs App lock's check every time; leaving Codes or the screen turning off closes it.
- **Full screen:** the window's brightness to 1.0 and keep-on while shown; back to the person's own when closed.
- **Words:** dates "14 December 2026", "Monday 14 December" in History groups, times from Format. "Scanned 3 times". No raw errors: rxing, network and NFC errors become Plenty Core `Problem`s.

## 9. Data

**What today's app keeps:** nothing (new app).

**The store:** `plenty-store`, one SQLite file. Collection **`codes`**, with a `kind` in each record. Every record keeps fields it doesn't understand; `null` clears; a missing field is left alone. Ids start with the device prefix, except `<personId>.mycard`.

| Kind | Fields |
|---|---|
| `code` | `origin` ("scanned", "made"), `source` ("camera", "picture", "clipboard", "pdf", "share", "nfc", "typed", "batch"), `format` (rxing's name, e.g. `QR_CODE`, `EAN_13`), `text`, `bytes` (base64, only for binary content), `content` ("link", "wifi", "contact", "event", "email", "sms", "phone", "place", "text", "product", "book", "music", "gs1", "ha-tag"), `title`, `note`, `tags` [..], `folder` (id), `favourite`, `private`, `phoneOnly`, `firstSeen`, `lastSeen`, `times`, `design` (made codes: see below), `nfc` ({"type", "size", "used", "writable"} for tags) |
| `folder` | `name`, `colour`, `private`, `order` |
| `style` | `name`, `design` |
| `count` | `name`, `started`, `finished`, `lines` [{`format`, `text`, `title`, `qty`}] |
| `mycard` | `name`, `mobile`, `email`, `work`, `address`, `include` {field: bool}, `design` |
| `searchsite` | `name`, `template` (with `{code}`), `order` |

`design`: `{"fg", "fg2", "colourMode": "one"|"fade"|"corners", "cornerColours": [3], "angle", "bg", "transparent", "dots", "corners", "centre": {"kind": "none"|"icon"|"picture", "icon", "picture" (file hash), "shape", "clear"}, "frame", "caption", "captionFont", "ecc", "margin"}`. Centre pictures are files by hash (resized to 512 px, location and details stripped), synced as files.

**Syncs:** every kind above, each under its What this app sends switch, and the settings copy (minus **P** keys). **Never synced:** records with `phoneOnly`, the lookup cache, P settings, the camera's frames (never kept anywhere).

**Phone-only tables:** `lookups` (`service`, `code`, `json`, `fetched`), pruned after 30 days.

**Sharing:** private in this release (see §15 for folder sharing).

**Settings file rules:** the Standard's. Protected: the Going online switches, Hide from screenshots, Private folder.

**Import and export:**
- JSON export: `{"app": "codescanner", "format": 1, "records": [...]}`; imports check every record, add only what isn't there, keep unknown fields, and say "Added 42 codes, 3 folders and 1 style".
- CSV export (History): `date, time, format, content, title, text, folder, tags, note, times` with Plenty Core's formula guard. CSV import: any CSV; pick the column holding the codes (and optionally the title column); the format is guessed per code (or chosen).
- Count list CSV: `title, format, text, qty`.
- Backups: the Standard's (`plenty-codescanner-YYYY-MM-DD-HHmm.<ext>`), holding everything export holds, centre pictures included.
- Files saved by the app (PNG, JPEG, SVG, PDF, zip of pictures) are the person's; deleting a code never deletes them.

## 10. Inventory (the definition of done)

**Screens:** first open; Use Plenty Connect?; Scan (Single, Keep scanning, Count); Scan a picture (one, several, none); every result kind in §5.4 (product with and without lookups and not found, book, music, link, each link warning, Wi-Fi, medicine/GS1, GS1 Digital Link, contact, event, email, text message, phone, place, text, NFC tag, Home Assistant tag); Show me why; History (with content, empty, selecting, filter, sort, folders, private folder, count lists); Make (every kind's form, all 21 kinds); Design a code; a made code; Save (four kinds) and Share; the PDF viewer; Show full screen; Batch make (three sources); Label sheet (presets and Make your own); Check a barcode; Write an NFC tag (and lock question, results); My card (and its form); every Settings page in §7; Search sites; Saved styles; Folders; the recycle bin.
**Settings:** every row in §7 with its key and default.
**Features:** reading 15 formats (making 12: QR, Data Matrix, PDF 417, Aztec, EAN-13, EAN-8, UPC-A, UPC-E, Code 128, Code 39, Code 93, Codabar, ITF); reading from camera, picture, screenshot (share), clipboard, PDF page, NFC; several codes in a picture; light-on-dark; look harder; beep and buzz; auto-copy; duplicate warnings; six lookups; search sites; Open in Restock; To Do; Contacts, Calendar, Maps, Notes doors; Wi-Fi connect; link checks and tracking removal; find out where short links go; GS1 element strings and Digital Link; check digits and prefix countries; the maker's colours, fades, shapes, centre icon or picture, frames, captions, error correction, margins, saved styles, scan-back check; PNG, JPEG, SVG, PDF; view, save, share, print, copy picture; full-screen show; batch making; label sheets; Check a barcode; NFC read, write, format, lock; Home Assistant tags; My card; favourites, folders, tags, notes, private folder, keep on this phone only; count lists; export and import (JSON, CSV); backups; Plenty Connect sync; Sync with another device; folder sync; Transfer between devices.
**Permissions:** `CAMERA`, `NFC`, `VIBRATE`, `INTERNET`. Features `android.hardware.camera.any` and `android.hardware.nfc` both `required="false"`.
**Notifications:** none.
**Widgets:** Favourite code, Scan. **Tile:** Scan a code. **Shortcuts:** `scan`, `scan_picture`, `make_qr`, `my_card`.
**Intents in:** `SEND` of `image/*` and `application/pdf` (scan it), `SEND` of `text/plain` (make a code from it, or scan if it's a picture link), `VIEW` of `.csv` (bring in), NFC `NDEF_DISCOVERED` only when `open_on_tap` is on (a disabled alias otherwise), the family door's "scan for me" (for Plenty Protect and Camera).
**Formats:** JSON (format 1), CSV (three shapes), PNG, JPEG, SVG, PDF, zip of PNGs, backups.

## 11. Crates (and the shell)

| Job | Crate | Licence | Notes |
|---|---|---|---|
| Reading and writing codes | `rxing` | Apache-2.0 | Pure-Rust port of ZXing; features `image`, `encoders`, `decoders`, `full_barcode_format_support`, `multi_barcode_readers` (no `client_support`: we parse content ourselves). In Plenty Core's `scan` piece |
| Pictures in, JPEG/PNG out | `image`, `kamadak-exif`, `little_exif` | MIT/Apache-2.0, BSD-2-Clause, MIT/Apache-2.0 | Plenty Core's `photo` piece (exists) |
| Drawing designed codes | `tiny-skia` | BSD-3-Clause | Pure Rust; our own SVG writer alongside |
| PDF pages, label sheets | `krilla` (or whatever Plenty Core's `pdf` piece uses) | MIT/Apache-2.0 | Plenty Core's `pdf` piece |
| Links | `url` (with `idna`) | MIT/Apache-2.0 | Real site name from a public suffix list crate (`psl` or `publicsuffix`, MIT/Apache-2.0: pick at build, confirm with `cargo deny`) |
| HTTP | Plenty Core's network piece (`ureq` 3 + `rustls`) | MIT/Apache-2.0 | Lookups and "find out where it goes" |
| JSON, CSV, zip | `serde`, `serde_json`, `csv`, `zip` | MIT/Apache-2.0 | Family choices |
| Dates | `jiff` | MIT/Unlicense | GS1 dates, History groups |
| NDEF, vCard, MeCard, Wi-Fi, iCalendar VEVENT, GS1 AIs | our own small parsers in Plenty Core | GPL-3.0 | No crate needed; Calendar's .ics piece used for VEVENT if it's there first |
| Sound (beep) | AAudio through `ndk` | — | A short tone generated in Rust |

Nothing wraps C. **Shell (Java, in Plenty Core):** the shared camera preview handing frames to Rust (allowed: CameraX); **NFC** (new: foreground dispatch, `Ndef`, `NdefFormatable`, `MifareUltralight`, `IsoDep` reads and writes, make read-only; Declan's yes, 14 December 2026); vibration (if not already there); the clipboard (read when asked, write); Android's photo picker and file pickers, MediaStore saving (allowed); `PdfRenderer` and printing (allowed); brightness and keep-on (allowed); Wi-Fi suggestions (`Settings.ACTION_WIFI_ADD_NETWORKS` on Android 11+, Wi-Fi settings otherwise); starting other apps' screens with data (contacts insert, calendar insert, dial, SMS, email, maps, browser); widgets, the tile and shortcuts (allowed); the family door (allowed).

## 12. For Plenty Core, Plenty Connect and other apps

### 12.1 Plenty Core (new version before the app)

1. **`scan` piece:** decode from camera frames (luminance plane, rotation, crop) and from pictures, with `rxing`; formats, inverted, try-harder, multi-code, two-frame agreement, corner points for drawing boxes; returns format, text, bytes, points. Used by Codes, Camera's Scan mode, Wallet, Warranty, Budget, Plenty Connect joining, Send once.
2. **Shell camera preview → Rust frames** (`CameraView` in `plenty-ui` with the viewfinder, scan line, found-code boxes, zoom, tap to focus, torch). This replaces zxing-android-embedded for live scanning across the family; keep zxing-android-embedded only as a fallback if the Pixel 9a test fails. **Standard §4.3 change.**
3. **`codecontent` piece:** parse and build Wi-Fi, vCard, MeCard, VEVENT, mailto/MATMSG, SMSTO, tel, geo, URLs, GS1 element strings and AIs, GS1 Digital Link, ISBN, GTIN check digits, the GS1 prefix table, Home Assistant tag links, NDEF records. Used by Codes, Contacts/Talk (contact QR), Calendar (event QR), Wallet, Budget.
4. **`codedraw` piece:** matrix to a designed code (dots, corners, colours, fades, corner colours, centre icon or picture with clear space, frame, caption) to SVG, PNG, JPEG and PDF; scan-back check. Grows the existing `QrCode` widget; Wallet and Plenty Connect's join QR can use it.
5. **`linkcheck` piece:** site name, look-alike checks, short-link list, tracking list, "find out where it goes". Used by Codes, Plenty Protect, Talk's scam checks, News, Mail.
6. **`pdf` piece:** label sheet layouts (presets in §5.14, Make your own) and placing many codes on pages.
7. **`plenty-ui`:** `FullScreenShow` (no bars, white, brightness), found-codes picture view (numbered boxes), the action bar's accent pill (exists), a choice-card grid (exists as `BigChoices`).
8. **Shell NFC** (§11) and the Rust NDEF reader and writer; the clipboard; vibration; Wi-Fi suggestion intent.
9. **Icons** (24 × 24, in `Icons/`): code-scan, keep-scanning, count, nfc, label-sheet, batch-make, check-barcode, my-card, show-full-screen, scan-picture, make-code, history, design-code, link-check. Add to Plenty Core's set when a second app needs them (Camera will need code-scan).
10. **Words** (`plenty-ui/words/`): "Scans well", "Keep on this phone only", "Show full screen", "Open in Restock".

### 12.2 Plenty Connect (one update, before Codes)

- Add **`codes`** to the fixed collection list (kinds `code`, `folder`, `style`, `count`, `mycard`, `searchsite`); private by default; files by hash for centre pictures; counts towards each person's storage. Listed in `hello.collections`.
- **`ha-tags` feature:** `POST /api/ha/tag` with `{"tag": "<id>"}` from a joined device; the server fires the Home Assistant event `plenty_tag_scanned` with `tag`, `person` and `device`, only when an admin has ticked "Allow tag scans" on the web page's Home Assistant section; otherwise `403 app-off`-style plain words ("Your admin hasn't allowed Home Assistant tags on this server."). Listed in `hello.features`. Black-box tests both ways.
- **Web page:** Codes in Apps (switch, storage used); Download data includes Codes (JSON and the CSV).
- Old apps keep working exactly as before.

### 12.3 Restock (its own small release, same version for the Restock server as always)

- Accept the family door action `org.plentysoftware.restock.OPEN_BARCODE` with extra `barcode` (GTIN): open the product if it's in the pantry; otherwise open search with the barcode, ready to add to the pantry. Signature-protected. Codes checks the action resolves before showing the button.

### 12.4 To Do

- If To Do doesn't yet accept "add a to-do" through the family door (title, list, due date), add it in To Do's next release. Codes hides its To Do button until the action resolves.

### 12.5 Plenty Protect and Camera

- Their scanning hands off to Codes through the family door ("scan for me", returning the code) when Codes is on the phone; otherwise they use Plenty Core's `scan` piece directly.

### 12.6 Listings and the Standard

- Standard §3 table: a new row (Code Scanner · plenty-code-scanner · codescanner · Codes · #5E35B1 · #4DD0E1 · Scan / History / Make · codes · Yes).
- §4.3: add **NFC** to the shell list; change live scanning to CameraX frames read by `rxing`, with zxing-android-embedded as a fallback only.
- §5.2: add **Codes' Show full screen** to the screens with no bars.
- §21 rule 8: Codes is a new app, Rust from the start.
- apps.plentysoftware.org: Tools group; plentysoftware.org Plenty Apps page; the privacy policy gets Codes' section (the six lookups and short links, each off to start with, each sending only the number or link).

## 13. Order of work

1. Copy this handover to `docs/handovers/`, the pictures to `docs/designs/`; commit.
2. The outline for Declan (§5.3 of the starter), then his go.
3. **Plenty Core:** `scan` + the camera frames (test rxing's speed on the Pixel 9a first: at least 10 frames a second read on a 1D code at 1080p cropped; if not, stop and tell Declan with the numbers), `codecontent`, `codedraw`, `linkcheck`, `pdf` labels, NFC shell + NDEF, the small shell parts, `plenty-ui` pieces, icons, words. Tests and vectors for every parser and check digit. Release; apps already on Plenty Core raise their pin.
4. **Plenty Connect:** `codes` and `ha-tags` in the next update, released first.
5. **The app** from Plenty Core's template: Scan and results, History, Make and Design, Save/Share/Print/Show, Batch and Labels, Check a barcode, NFC, My card, Settings, widgets, tile, shortcuts, import and export, sync.
6. **Restock's** door (its own release with its server, same version) and To Do's door if missing.
7. Checks (§14), release 0.1.0 (beta), README, GitHub page, website, F-Droid, screenshots, the inbox card, STATUS, `Inbox-log.md`.

## 14. Checks

- **Unit:** every parser both ways (Wi-Fi escapes, vCard 2.1/3.0/4.0, MeCard, VEVENT, GS1 AIs including FNC1 and the YYMMDD 00 rule, Digital Link, ISBN-10↔13, UPC-E→A, NDEF records); check digits for every GTIN length; prefix table lookups; link checks against a vector list (look-alikes, punycode, IP hosts, user-info, shorteners, tracking parts); designs round-trip (make → draw → read back) for every format, shape, fade and centre size; batch numbering and padding; label layouts (positions in mm); CSV formula guard; imports reject bad files and never crash.
- **Screens (six):** every screen in §10, including all result kinds and the empty states.
- **Accessibility:** TalkBack reads the result kind, title and each check; the + and − buttons say what they change; the viewfinder announces "Code found: Rolled oats"; charts none; 48dp everywhere; nothing cut off at the largest text.
- **Speed:** a printed EAN-13 at 20 cm reads within one second on the Pixel 9a; a QR on a screen at 30 cm within half a second.
- **Update test:** 0.1.0 is the first release: the update test starts with 0.1.1.
- **Backups both ways:** from the first release on.
- **Household:** two phones on one account sync codes, folders, styles and My card; a work phone kept apart stays its own; `phoneOnly` codes never leave.
- **Phone (Pixel 9a, `.debug`):** camera scanning of each format from a printed test sheet (Claude Code makes it with Label sheet), NFC read and write on an NTAG215 (Declan to supply a tag; skip and note if none), Wi-Fi connect, Open in Restock with a debug Restock, printing to PDF. Put the phone's settings back; Stay awake on.

## 15. Still open (with recommendations)

1. **Declan makes the repo.** Exact command:
   `gh repo create plentysoftware/plenty-code-scanner --public --license gpl-3.0 --description "Scan and make barcodes, QR codes and NFC tags. Private by design: no account, no ads, no tracking."`
2. **Folder sharing through Plenty Connect** (a household Wi-Fi folder, garage labels). Recommend yes, in 0.2.0, using the Standard's sharing (folders as containers, can edit / view only).
3. **Wi-Fi passwords in scanned codes** sync like any code. Recommend keeping that, with "Keep on this phone only" in ⋮ for anyone who wants it off the server.
4. **An NFC tag for testing:** Declan to have one NTAG215 (or similar) on hand; otherwise NFC is checked by unit tests only and noted in the wrap-up.
5. **The Standard changes in §12.6** need writing into the Standard by the Plenty Connect session (Declan said yes to NFC and to Rust live scanning on 14 December 2026).
6. **Version numbers** for Plenty Core and Plenty Connect: Claude Code picks the next ones and says which.
7. **Screenshots while a code is shown full screen** (Show full screen and My card): recommend allowing them there even with Hide from screenshots on, so people can screenshot a code to send. Everywhere else the Standard's rule holds. Confirm with Declan before building; if he says no, the screens follow the Standard like the rest.

## 16. Pictures and where the files go

| Picture | Shows |
|---|---|
| `20261214 Plenty Code Scanner Icon and colours.png` | The icon, themed icon, colours, names |
| `… First open.png` | First open |
| `… Scan.png` | Scan tab, Single |
| `… Scan keep scanning.png` | Keep scanning |
| `… Scan count.png` | Count |
| `… Scan a picture.png` | Several codes in one picture |
| `… Result product.png` | A product, with Open in Restock and Open Food Facts |
| `… Result link.png` | A safe link |
| `… Result link warning.png` | A look-alike link |
| `… Result Wi-Fi.png` | Wi-Fi |
| `… Result medicine.png` | GS1 Data Matrix on a medicine |
| `… Result NFC tag.png` | A Home Assistant NFC tag |
| `… History.png` | History |
| `… History empty.png` | History, empty |
| `… History selecting.png` | Selecting |
| `… Make.png` | Make tab |
| `… Make Wi-Fi form.png` | A form |
| `… Design a code.png` | Design a code |
| `… Made code.png` | A made code with the action bar |
| `… Save a code.png` | Save |
| `… Show full screen.png` | Full-screen show |
| `… Batch make.png` | Batch make |
| `… Label sheet.png` | Label sheet |
| `… Check a barcode.png` | Check a barcode |
| `… Write an NFC tag.png` | Writing a tag |
| `… My card.png` | My card |
| `… Widgets tile and shortcuts.png` | Widgets, tile, shortcuts |
| `… Settings.png` | Settings main page |
| `… Settings Plenty Connect.png` | Plenty Connect page |
| `… Settings Scanning.png` | Scanning |
| `… Settings Results.png` | Results |
| `… Settings Making codes.png` | Making codes |
| `… Settings NFC.png` | NFC |
| `… Settings Privacy and security.png` | Privacy and security |

(`…` is `20261214 Plenty Code Scanner`.) The pictures are drawn at 2× in true black; the person's real colours come from Plenty Core's `Theme`.

**Logo and icons:** `Plenty Code Scanner.svg` and `Plenty Code Scanner.png` (512 × 512), `Plenty Code Scanner themed.svg` and `.png` (one colour), and 14 icons in `Icons/` (24 × 24, 2-wide round lines, `currentColor`).

**Where they go in the inbox:**
- `2-New-Apps/Code-Scanner/README.md`: the app's card (given with this handover).
- `2-New-Apps/Code-Scanner/Handovers/`: this handover.
- `2-New-Apps/Code-Scanner/Designs/`: every picture, the logo files, and `Icons/`.
