# Upstream audit

First look on December 26, 2026, from GitHub and public pages. No code was downloaded, run or copied. The full audit is a task of stage 0.

| Project | License as shown by GitHub | Possible use | First answer |
| --- | --- | --- | --- |
| [iroh](https://github.com/n0-computer/iroh) | Apache-2.0, also offered under MIT | Connections and relay | First candidate. 1.0 came out on June 15, 2026. The 1.1.0 release of August is reported to contain security fixes, so the newest version is checked first |
| [iroh-blobs](https://github.com/n0-computer/iroh-blobs) | Apache-2.0 | Checked transfer of large files | Candidate. Reported to be below version 1.0 |
| [LocalSend](https://github.com/localsend/localsend) | Apache-2.0 | Protocol for compatibility | Study only for now |
| [Syncthing](https://github.com/syncthing/syncthing) | MPL-2.0 | Ideas for conflicts and versions, import of settings | Study. It is also the comparison for a folder engine of our own |
| [croc](https://github.com/schollz/croc) | MIT | Ideas for sending by code | Study |
| [PairDrop](https://github.com/schlagmichdoch/PairDrop) | GPL-3.0 | Ideas for the web page | No code, because of the license |
| [magic-wormhole.rs](https://github.com/magic-wormhole/magic-wormhole.rs) | EUPL-1.2 | Ideas for short codes | No code before a license check |
| [open-quickshare](https://github.com/ignotusbucius/open-quickshare) | Not checked | Quick Share on Linux | License first |
| [OpenDrop](https://github.com/Joss943/opendrop) | Not checked | AirDrop | Not planned |

## Questions for the full audit
1. Can Codi use iroh through a C interface on Android and Linux, and what does it cost in size and battery?
2. Does iroh work with only my own relay, and with none at all?
3. Which library carries the encryption of held items and links, and who has reviewed it?
4. Is a folder engine of our own justified next to Syncthing? The tests of stage 5 are run against both.
5. What do the licenses of the Quick Share projects allow?
6. Which known vulnerabilities are open in each chosen version?

| Document control | Value |
| --- | --- |
| Status | Planning |
| Internal document revision | rev.1 |
| External document version | 1.0.0 |
| Last edited | 2026-12-26T17:34:50+00:00 |
