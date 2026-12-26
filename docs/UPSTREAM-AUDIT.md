# Upstream audit

First look on December 26, 2026, from GitHub and public pages. No code was downloaded, run or copied. The full audit is a task of stage 0.

| Project | License as shown by GitHub | Possible use | First answer |
| --- | --- | --- | --- |
| [iroh](https://github.com/n0-computer/iroh) | Apache-2.0, also offered under MIT | Connections and relay | First candidate, from version 1.6.0 on. Read below |
| [iroh-blobs](https://github.com/n0-computer/iroh-blobs) | Apache-2.0 | Checked transfer of large files | Comparison only. Version 0.104.1 of November 4, 2026, and its own page says that it is not of production quality yet |
| [LocalSend](https://github.com/localsend/localsend) | Apache-2.0 | Protocol for compatibility | Study only for now |
| [Syncthing](https://github.com/syncthing/syncthing) | MPL-2.0 | Ideas for conflicts and versions, import of settings | Study. It is also the comparison for a folder engine of our own |
| [croc](https://github.com/schollz/croc) | MIT | Ideas for sending by code | Study |
| [PairDrop](https://github.com/schlagmichdoch/PairDrop) | GPL-3.0 | Ideas for the web page | No code, because of the license |
| [magic-wormhole.rs](https://github.com/magic-wormhole/magic-wormhole.rs) | EUPL-1.2 | Ideas for short codes | No code before a license check |
| [open-quickshare](https://github.com/ignotusbucius/open-quickshare) | GPL-3.0 | Quick Share on Linux | No code, because of the license |
| [OpenDrop](https://github.com/Joss943/opendrop) | Not checked for this copy. The [original](https://github.com/seemoo-lab/opendrop) is GPL-3.0 | AirDrop | Not planned |

## iroh, read on December 26, 2026
The newest version is [1.7.0](https://github.com/n0-computer/iroh/releases/tag/v1.7.0) of December 10, 2026. It needs Rust 1.91 or newer.

**Its security notices.** The project has published ten for iroh and its relay, and one for its connection part, noq.

| Notice | Severity | What could happen | Fixed in |
| --- | --- | --- | --- |
| [GHSA-6c8f-xpqm-ff3v](https://github.com/n0-computer/iroh/security/advisories/GHSA-6c8f-xpqm-ff3v) | High | The proof of a device was not tied to one relay | 1.6.0 |
| [GHSA-58v7-prvq-5462](https://github.com/n0-computer/noq/security/advisories/GHSA-58v7-prvq-5462) | High | Two first packets could crash a waiting device | noq 1.6.0 |
| [GHSA-rqw2-29g8-jwxw](https://github.com/n0-computer/iroh/security/advisories/GHSA-rqw2-29g8-jwxw) | High | A flood of small messages could fill the memory of the relay and of devices | 1.4.2 |
| [GHSA-2gf7-pq49-93p2](https://github.com/n0-computer/iroh/security/advisories/GHSA-2gf7-pq49-93p2) | High | A client that does not read could hold memory of the relay | 1.4.2 |
| [GHSA-7cq4-mhxw-xw78](https://github.com/n0-computer/iroh/security/advisories/GHSA-7cq4-mhxw-xw78) | High | A made-up message could block what a device receives through the relay | 1.1.0 |
| Six more | Medium or low | Interruptions, a crash, and proxy login details in the debug log | 1.1.0, 1.4.2 and 1.5 |

**What follows from it:**
1. Version 1.6.0 is the lowest that may be used. The engine proof uses 1.7.0.
2. **The usual check does not see everything.** noq is a changed copy of quinn under another name. The Rust advisory database lists quinn's flaws under quinn's name, so a scan of our project can miss them. Our build therefore also reads the notices of iroh, noq and quinn themselves.
3. Four of the five high ones touch the relay or the connection to it. Our relay stays closed to strangers, and it is updated within days of a high notice.
4. Many fixes came in a short time. That shows care, and also that the library is young. The part `transport` stays exchangeable.

## Libraries for held items and links

| Library | For it | Against it |
| --- | --- | --- |
| [libsodium](https://github.com/jedisct1/libsodium) | [Audited in 2017](https://www.privateinternetaccess.com/blog/libsodium-audit-results/) without a critical finding. C interface for Codi, and a version for the browser. Encrypts large files in parts, and has quantum protection with X-Wing. [License ISC](https://github.com/jedisct1/libsodium/blob/master/LICENSE). Version 1.0.23 is of December 21, 2026 | The audit covers 1.0.12 and 1.0.13. `secretstream` came [one version later](https://github.com/jedisct1/libsodium/blob/master/ChangeLog), so it was not part of it. The same is true for X-Wing, which came with 1.0.22 in April 2026 |
| [rust-hpke](https://github.com/rozbb/rust-hpke) | Follows the standard RFC 9180, with quantum protection as a choice | Its page says that nobody has made a paid audit. No plan for files in parts. Rust only |
| [hpke-rs](https://github.com/cryspen/hpke-rs) | Follows the same standard | [A critical flaw](https://rustsec.org/advisories/RUSTSEC-2026-0071) and two more were published in February 2026, fixed in 0.6.0 |

**Choice: libsodium.** It is the only one of the three with an outside audit, and the only one with a ready way to encrypt large files in parts. Because `secretstream` and X-Wing were not in that audit, our tests change, cut and exchange parts and locks on purpose. X-Wing keeps the older X25519 inside, so a flaw in the new part alone does not open an item. The lowest allowed version is 1.0.22, which also holds the security fix of 1.0.21. The format carries a version number, so that parts can be exchanged later.

## Questions for the full audit
1. Can Codi use iroh through a C interface on Android and Linux, and what does it cost in size and battery? **Answered by the engine proof of stage 1.** The project has [a C interface](https://github.com/n0-computer/iroh-c-ffi), changed on December 24, 2026, and [official packages for Kotlin and Swift](https://github.com/n0-computer/iroh-ffi) in version 2.0.0 with iroh 1.7.0.
2. Does iroh work with only my own relay, and with none at all? **Yes according to its [documentation](https://docs.iroh.computer/add-a-relay.md) and source.** Both are settings. The standard setting uses the relays of the maker, so ours has to switch that off. Tested in stage 1.
3. Which library carries the encryption of held items and links, and who has reviewed it? **libsodium.** See the comparison below.
4. Is a folder engine of our own justified next to Syncthing? **Decided in stage 5,** when the same tests are run against both.
5. What do the licenses of the Quick Share projects allow? **Checked on GitHub on December 26, 2026:** [google/nearby](https://github.com/google/nearby) is Apache-2.0 and [NearDrop](https://github.com/grishka/NearDrop) is Unlicense, so both may be used. [rquickshare](https://github.com/Martichou/rquickshare) and open-quickshare are GPL-3.0, so we take no code from them.
6. Which known vulnerabilities are open in each chosen version? **For iroh 1.7.0, none is listed in its own notices on December 26, 2026.** A full scan of everything it brings along is made with the first build.

| Document control | Value |
| --- | --- |
| Status | Planning |
| Internal document revision | rev.2 |
| External document version | 1.0.0 |
| Last edited | 2026-12-26T18:10:00+00:00 |
