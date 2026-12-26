# Roadmap

| Stage | What gets built | Gate | Status |
| --- | --- | --- | --- |
| 0. Foundation | Records, icon, drawings with moving previews, threat model and library audit | I approved the icon and the drawings for stages 1 and 2, and every open risk has an owner | Current |
| 1. Engine proof | Pairing, transfer, checking and resuming between Android and Linux, without finished screens | A 10 GB file arrives with a matching checksum after the app was stopped once and the network was changed once | Not started. Needs the approved icon |
| 2. Nearby sending | The Android and Linux apps for nearby devices, with setup, tips, settings, support and the first widget | A device on the same network appears within 3 seconds in 95 of 100 tries, on real devices | Not started |
| 3. Away and asleep | Direct connections over the internet, my own relay, and the encrypted holding place | A test shows that the server cannot open what it holds. A file reaches a device that was off when it was sent | Not started |
| 4. Browser links | The page for people without the app, with QR codes and expiry | Expired, used and changed links are refused. The page is an installable web app | Not started. Needs my yes to a public address |
| 5. Synced folders | Folders kept the same, with versions, conflicts and rules | No file is lost in the crash, conflict, full-disk and mass-deletion tests. Then 30 days with copies of real folders | Not started |
| 6. More devices | Quick Share compatibility, Windows, then macOS, iPhone and iPad | Each one passes on real devices, not only in a build | Not started |
| 7. Stable | Remaining platform systems, accessibility and security review, four icon versions | Every GoreeCloud release rule passes for the exact version | Not started |

**Order of work:** folders come late on purpose, because a mistake there can remove files on every device at once. The engine is proven by sending first.

**No dates.** A stage ends when its gate passes.

**Later, only if useful:** TV and watch, Firefox and Chrome extensions, and LocalSend compatibility.

| Document control | Value |
| --- | --- |
| Status | Planning |
| Internal document revision | rev.1 |
| External document version | 1.0.0 |
| Last edited | 2026-12-26T17:34:50+00:00 |
