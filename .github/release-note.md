**The first Plenty Code Scanner (0.1.0, beta): scan and make barcodes, QR codes and NFC tags.**

This first beta has been through GitHub's checks and an early run on a phone, but the release itself hasn't been checked on a real phone yet: that comes next, and fixes follow in 0.1.x. Live camera scanning, reading and writing a real NFC tag, and the widgets on the home screen are the parts most worth a look.

- **Scan** one code, keep scanning, or count, with torch and zoom; or read a picture, a PDF page, the clipboard or an NFC tag. Text shared in from another app is read too.
- **Says what each code is,** in plain words, with the right next step. Links never open by themselves: each is checked on the phone for look-alike names and other tricks, with tracking bits taken off, and its real address shown first.
- **Lookups only if you want them:** Open Food Facts, Open Beauty Facts, Open Pet Food Facts, Open Products Facts, Open Library and MusicBrainz, each its own switch, all off to start. Only the barcode number is sent.
- **History** by day, with folders, favourites and a private folder.
- **Make** 21 kinds of code, **design** them (colours, dots, a picture in the middle, a frame), and share them as PNG, JPEG, SVG or PDF. Every code is read back to be sure it scans.
- **My card,** **Batch make** with **label sheets,** **Check a barcode,** and **Write an NFC tag.**
- **Home Assistant tags** go to your Home Assistant through your own Plenty Connect server (Plenty Connect 0.34.0 or newer, with tag scans allowed by its admin).
- Favourite code and Scan widgets, a Scan a code tile, and four shortcuts.
- **Your data:** a backup a day, carrying the recycle bin too, so a restored backup brings back what was binned in the last 30 days.
- Syncs through your own Plenty Connect server (0.34.0 or newer), or straight to your other phone. Wi-Fi passwords go to your own paired phones; through Plenty Connect they go only once you set a Wi-Fi password lock (Settings › Privacy and security › Wi-Fi passwords on Plenty Connect), typed once on each phone, so the server only ever keeps them sealed. Until then a Wi-Fi code goes without its password.

Not checked yet: the Wi-Fi password lock between two phones (it needs a second phone). Not in this first release: preview pictures for saved styles, moving search sites by dragging (remove and add them instead), and Open in Restock.

App 0.1.0 · Plenty Core 0.31.1.
