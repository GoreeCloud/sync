# Testing and release

> No tests exist yet.

## Tests that must fail safely
The test for each single threat is in [security](../SECURITY.md). Every test uses made-up files and is run on Android and Linux. Later platforms repeat them.

| Area | Forced failures |
| --- | --- |
| Transfer | App stopped, power lost, network changed, no space left, file changed while sending, damaged part |
| Finding | Each method turned off in turn, VPN on, guest network, firewall, refused permission |
| Trust | Copied name, changed key, repeated old message, removed device, wrong code |
| Names | Paths that leave the folder, forbidden characters, very long names, equal names in upper and lower case, page code |
| Holding and links | Server restarted, item expired, link used twice, changed data, wrong password |
| Folders | Two changes at once, clock wrong by a day, disk missing, folder emptied, 10,000 deletions, restart in the middle |
| People | Screen reader, keyboard only, double-size text, less movement, light and dark |

**Random tests** for folders change files on several simulated devices in any order. Afterwards all devices agree, and every version that ever existed is in its place, in Trash or in a conflict.

## Before a version is called Stable
1. The gates of stages 1 to 5 in the [roadmap](ROADMAP.md) passed for that exact version.
2. It was used for 30 days with copies of real folders, and nothing was lost.
3. Setup wizard, tips, own animations, one to five Android widgets, four icon versions and all artwork are in place and approved.
4. All six platform systems work, or have a recorded reason why they do not apply.
5. Security, privacy, accessibility and vulnerability checks passed.
6. Updating, going back one version and removing the app were tested, and no files were touched.
7. The Codi rule is met, or Codi is not a Candidate yet.

A build is not a release, and a test in an emulator is not a test on a phone.

| Document control | Value |
| --- | --- |
| Status | Planning |
| Internal document revision | rev.2 |
| External document version | 1.0.0 |
| Last edited | 2026-12-26T18:10:00+00:00 |
