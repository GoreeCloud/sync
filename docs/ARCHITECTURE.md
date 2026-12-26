# Architecture

> Planned. Nothing here is built. Choices marked as candidates are decided by the library audit and the engine proof.

## Parts

| Part | Job |
| --- | --- |
| `engine` | Splits, checks, sends, resumes and finishes transfers. Holds no screens |
| `trust` | Device keys, pairing, people, and what each device may do |
| `discovery` | Finds devices by several methods at once and explains a failure |
| `transport` | One adapter for each way: direct, relay, Wi-Fi without a router, and later Quick Share |
| `folders` | The index, changes, conflicts, versions and rules of synced folders |
| `hold` | Server part that keeps encrypted items until a device asks for them |
| `relay` | Server part that passes encrypted traffic when no direct way works |
| `link` | Server part and web page for people without the app |
| Apps | Android, Linux, Windows, then macOS, iPhone and iPad |
| `cli` and API | The same functions for the command line, automation and other GoreeCloud products |

The server parts are optional. Nearby sending and folders between devices that can reach each other work without any server.

## Technology

| Layer | Choice | State |
| --- | --- | --- |
| Our own code | Codi, beneath the interface, if the engine proof shows that it can drive the connection library. If not, Rust fills the gap, and the missing part is recorded for Codi | Decided, tested in stage 1 |
| Earlier Rust foundation | Its file list, journal, checksum and safe-writing parts are compared with a new start | To be reviewed |
| Connections | [iroh](https://github.com/n0-computer/iroh), Apache-2.0 or MIT. QUIC with TLS 1.3, device keys as addresses, direct connections with a relay as the fallback | Candidate |
| Checked transfer of large files | iroh-blobs with BLAKE3, or our own list of parts over iroh | Candidate, compared in the audit |
| Android | Kotlin and Jetpack Compose | Decided |
| Linux | Qt Quick with Qt 6 | Decided |
| Windows | Qt Quick, native | Candidate |
| Link page | SvelteKit or React, as an installable web app | Candidate |
| Data on a device | SQLite | Candidate |
| Data on the server | PostgreSQL for records, files for encrypted items | Candidate |

**Outside engine and Codi:** iroh is transport and cryptography, so it may stay in its own language. This answer is checked again in the audit. We write no cryptography of our own.

## How a transfer works
1. The sender makes a list of the files with sizes, dates and checksums. The receiver treats names as untrusted text.
2. Both devices prove who they are with their keys. An unknown device can only ask.
3. The receiver accepts, or a rule that the person made accepts for a trusted device.
4. Parts are sent over the best way. The way can change without starting again.
5. The receiver writes to a temporary place, saves to disk and checks every file.
6. A file gets its final name only after the check, and never replaces another one without a decision.
7. A journal records each step, so that a restart continues from the last checked part.

## How a device is found
The local network, Bluetooth, remembered addresses and the private network are tried at the same time. A QR code or a typed address always works as the last way. A found name proves nothing. Only the key does.

## How holding works
The sender encrypts the item for the keys of the receiving device before it leaves. The server sees the size, the time and which device it is for, but not the names or contents. The item is deleted after it arrived or after its time ran out. The format is chosen from qualified standards in the security review.

## How folders work
- Each device keeps an index of files with a history of who changed what. Two changes that did not know of each other are a conflict, and both are kept.
- A deletion is recorded, goes to Trash on the other devices, and never spreads from a missing disk or a folder that suddenly became empty.
- **Mass changes wait.** The first limit is 100 files or 20 percent of a folder, whichever comes first. The number is tested and can be changed.
- A folder that Syncthing, Drive or another program already syncs is recognized where possible, and Sync warns before it starts there.

## Records

| Record | Holds |
| --- | --- |
| Device | Name, key, person, what it may do, last seen |
| Transfer | Direction, way, state, files, checksums, and the last checked part |
| Folder | Devices, direction, rules, limits and state |
| File entry | Path, size, date, checksum, history and deletion mark |
| Conflict | Both versions, their devices and the decision |
| Held item | Receiving device, size, expiry and the encrypted data |
| Link | Encrypted data, expiry, number of downloads left and a way to withdraw it |

Settings, folders, rules and device names can be exported and imported. Keys are never part of an ordinary export.

## Limits of the platforms

| Platform | Limit | What Sync does |
| --- | --- | --- |
| Android 17 | Apps built for it need [a permission for the local network](https://developer.android.com/privacy-and-security/local-network-permission) | Asks before the first search and explains a refusal |
| Android | Long work needs a visible notification or a permitted time | Uses the services that Android offers and says when it had to stop |
| iPhone and iPad | No continuous work in the background | Sends and receives while open, and folders catch up when possible |
| iPhone to Android without a network | Direct Wi-Fi between the two is [reported as blocked by different pairing rules](https://github.com/permissionlesstech/bitchat/issues/907) | The Android phone offers its own Wi-Fi network, or the link page is used |

## Speed goals

| Measurement | Goal | Now |
| --- | --- | --- |
| Finding a device on the same network | Within 3 seconds in 95 of 100 tries | Not measured |
| Large file on local Wi-Fi | At least 80 percent of a plain network test on the same devices | Not measured |
| Folder with 100,000 files | A changed file is noticed within 10 seconds without reading all files again | Not measured |
| Battery on a phone with idle folders | Under 2 percent a day | Not measured |

| Document control | Value |
| --- | --- |
| Status | Planning |
| Internal document revision | rev.1 |
| External document version | 1.0.0 |
| Last edited | 2026-12-26T17:34:50+00:00 |
