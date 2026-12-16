"""The Screens check's made-up person for Plenty Code Scanner (made-up data only): a few codes in History (a link, a
made-up Wi-Fi network, a product barcode, some text and one they made), one in a made-up folder. Printed as the seed
that crates/logic/examples/screens_seed.rs writes the way the app keeps it (tools/screens_seed.sh puts it on the
emulator)."""
import json, time
now = int(time.time() * 1000)
h, d = 3_600_000, 86_400_000
n = [0]
def code(fmt, text, content, title, ago, origin="scanned", source="camera", times=1, **kw):
    n[0] += 1
    data = dict(kind="code", origin=origin, source=source, format=fmt, text=text, content=content, title=title,
                firstSeen=now - ago, lastSeen=now - ago, times=times, **kw)
    return {"collection": "codes", "id": f"seed{n[0]}", "data": data}
records = [
    {"collection": "codes", "id": "seedfolder1", "data": dict(kind="folder", name="Shopping", colour="", order=0)},
    code("QR_CODE", "https://f-droid.org/", "link", "f-droid.org", 2 * h, times=2),
    code("QR_CODE", "WIFI:T:WPA;S:Example Cafe;P:made-up-pass;;", "wifi", "Example Cafe", 5 * h),
    code("EAN_13", "9300000000001", "product", "9300000000001", 1 * d, folder="seedfolder1", favourite=True),
    code("QR_CODE", "Table 12, see you at 7", "text", "Table 12, see you at 7", 3 * d),
    code("QR_CODE", "https://www.openstreetmap.org/", "link", "openstreetmap.org", 6 * d, origin="made", source="made"),
]
state = {"welcomed": False, "shared": {
    "plenty_theme_mode": 3, "plenty_screenshots_asked": True, "plenty_secure_screen": False}}
print(json.dumps({"files": {"codes-app.json": state}, "records": records}))
