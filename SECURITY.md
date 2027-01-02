# Security and privacy

> Planned. Nothing here is implemented or tested yet.

## Rules
1. **A name is not proof.** Devices are known by their keys. A changed key stops everything until the person decides.
2. **Pairing is checked by people.** Both screens show the same short code, or one scans the other.
3. **Nobody can send by surprise.** Strangers see nothing by default. An unknown device can only ask, and only a few times.
4. **Everything is encrypted between the devices,** also on the local network and through the relay.
5. **The server cannot read** what it holds, passes on or offers as a link.
6. **Names, paths and links in a transfer are untrusted.** They never leave the chosen folder, never run, and are never shown as page code.
7. **No file is replaced or deleted in silence.**
8. **No cryptography of our own.**
9. **A lost device can be removed** from every other device, and held items for it are deleted.

## Privacy
- No ads, trackers, paid features or required account.
- A device does not announce its owner's name to strangers. What it announces changes regularly where the platform allows it.
- The server keeps no file names. Technical records are short, and deleted after 7 days.
- Location and other hidden details in photos can be removed before sending, and the person sees what remains.
- Usage statistics are off and start only after someone agrees.
- Logs never contain file names, contents, keys, links or full addresses.

## Threats and first answers

| Threat | First answer |
| --- | --- |
| Someone on the same network pretends to be a trusted device | The key is checked before anything about the file is sent |
| A file name tries to write outside the folder | Paths are rebuilt from checked parts, and hostile names are part of the tests |
| A file name carries page code to the link page | Names are shown as text only, with strict page rules |
| The server is taken over | It holds only encrypted data. **Limit:** a changed link page could steal a key from the browser. The apps open links without that page, and the page says this plainly |
| A link is forwarded or found | Short life, limited downloads, a password if wanted, and it can be withdrawn |
| A stolen device deletes or encrypts folders everywhere | Mass changes wait, versions are kept, and the device can be removed |
| Someone fills the disk or floods with requests | Limits for size, number and rate, and strangers cannot write to the disk |
| The relay or holding place is misused by strangers | Only enrolled devices may use them |
| A flaw in a library is known, but our scan does not show it | The build also reads the notices of iroh, noq and quinn themselves, and refuses iroh below 1.6.0. See the [upstream audit](docs/UPSTREAM-AUDIT.md) |
| The relay is flooded or stopped | Limits for memory and connections, no access for strangers, and sending nearby never needs it |
| A device is switched off in the middle of a transfer | What arrived is checked and used again. A leftover lock never blocks it. This failed in the [earlier code](docs/ARCHITECTURE.md) and is a test of stage 1 |

## The test for each threat
A part is not finished before its tests pass. The owner of each answer is the part that has to carry it, and security engineering checks it.

| Threat | Part | Test | Stage |
| --- | --- | --- | --- |
| False device with a known name | `trust` | A second device with the same name and another key asks for a file and sends one. It gets nothing, not even a file name | 1 |
| Someone listens in or changes data on the way | `transport` | Traffic is recorded and changed on the network and at the relay. No name or content can be read, and changed data is refused | 1 |
| An old message is sent again | `trust` | A recorded pairing and a recorded transfer are repeated. Both are refused | 1 |
| Switched off in the middle | `engine` | The program is killed at every step of a part, also between saving and noting. It always goes on, and the checksum matches | 1 |
| Path that leaves the folder | `engine` | A list of hostile names, links and names that differ only in capitals. Nothing is written outside, and good names in every language still work | 1 |
| Full disk and floods | `engine`, `trust` | An offer larger than the free space, 10,000 offers, and 100,000 tiny files. Limits hold, and the device stays usable | 2 |
| A stranger sees who I am | `discovery` | The announcements are recorded for a day. They hold no name, and cannot be linked where the platform allows it | 2 |
| Relay or holding place used by strangers | `relay`, `hold` | A device that is not enrolled tries to connect, store and read. All of it is refused | 3 |
| Relay flooded or stopped | `relay` | Many connections and clients that never read. Memory stays under its limit, and nearby sending goes on | 3 |
| Server taken over | `hold`, `link` | Everything on the server is copied and searched. No name, content or key is in it. Changed and exchanged items are noticed | 3 and 4 |
| Link forwarded or found | `link` | Used twice, after its end, with a wrong password many times, and after it was withdrawn | 4 |
| Page code in a file name | `link` | Hostile names are opened on the page under its strict rules. No code runs | 4 |
| Stolen device deletes or encrypts folders | `folders`, `trust` | A paired device deletes and changes everything. The change waits, the old versions are there, and the removed device gets nothing more | 5 |
| Known flaw in a library that the scan misses | Build | The build is tried with iroh 1.5.0 and stops. The notices of iroh, noq, quinn and libsodium are read every day | 1 |

**What stays open even then:** a person who confirms wrong numbers pairs with the wrong device. A device that is unlocked and stolen can read what is on it until it is removed. A server that was taken over can hold back items, and it sees sizes and times. The link page has the limit named above.

## Encryption of held items and links
**Chosen on December 26, 2026: [libsodium](https://doc.libsodium.org), first with version 1.0.23,** for the apps, the server and the link page. Nothing of our own is invented.

1. Each item gets its own random key. Its contents are encrypted in parts with `secretstream`, which notices missing, exchanged and cut-off parts.
2. That key is locked for each receiving device with X-Wing, which joins the usual X25519 with ML-KEM768. It protects even if one of the two is broken, also against future quantum computers. Each device has a separate key pair for this.
3. A lock does not say who made it. The sender therefore signs the item with its device key, and the receiver checks that before anything is shown.
4. For a link, the key is in the part of the address behind `#`, which browsers do not send to the server. A password is turned into a second key with Argon2id.

The exact layout, the file names inside it and how keys are replaced are written down and tested before stage 3. Why this library was chosen is in the [upstream audit](docs/UPSTREAM-AUDIT.md).

## Lessons from other products
LocalSend had a [flaw that let others on the network pose as a trusted device](https://github.com/localsend/localsend/security/advisories/GHSA-424h-5f6m-x63f), up to version 1.16.1, and a [flaw with page code in file names](https://github.com/localsend/localsend/security/advisories/GHSA-34v6-52hh-x4r4). Both become tests for Sync before the first version.

## Before the first release
A review of the written format, tests with hostile names and damaged data, and a check of known vulnerabilities in every library.

## Report a problem
Security problems in Sync go to **GoreeCloud Support**, like those of every GoreeCloud product. Please don't open a public issue.

1. Open the [private form](https://github.com/GoreeCloud/support/security/advisories/new). Only GoreeCloud can read what you write there. You need a GitHub account.
2. Write "Sync", and the version or the commit.
3. Say what happens and how to make it happen again. Leave out passwords, keys and personal data, yours and those of other people.

Support has no server of its own yet. Until it has, this form on GitHub takes its place.

| Document control | Value |
| --- | --- |
| Status | Planning |
| Internal document revision | rev.3 |
| External document version | 1.0.0 |
| Last edited | 2027-01-02T02:43:24+00:00 |
