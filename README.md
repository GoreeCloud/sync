<img src="https://raw.githubusercontent.com/GoreeCloud/brand-assets/main/products/sync/app-icon.svg" width="96" alt="GoreeCloud Sync icon, a smiling phone and laptop with a file hopping between them">

# GoreeCloud Sync

**Choose who. Sync finds the way.**

One native app for sending files and keeping folders the same on several devices. It is planned to do together what AirDrop, Quick Share, LocalSend, Syncthing and Wormhole each do alone: send to a device next to you, to one that is far away, to one that is switched off, or to somebody without the app.

It is free and open source. Nearby sending needs no account, server or internet connection. There are no ads, trackers or paid features, and AI is optional and off.

> **Planning stage.** This repository holds documents only. There is no code, app, build or release yet.

## What will set it apart

| | |
| --- | --- |
| **One send** | You choose who. Sync shows the way it will use before it starts |
| **Send and leave** | The other device may be off. Your own server keeps an encrypted copy until it wakes |
| **Keep in step** | One tap turns a finished transfer into a folder that stays the same on both devices |
| **Why can't I see it?** | Names the reason why a device is missing, and offers the fix |
| **No silent loss** | Conflicts appear side by side, and mass deletions wait for a decision |

## How it will be built

| Part | Technology |
| --- | --- |
| Android | Kotlin and Jetpack Compose with [GoreeCloud UI](https://github.com/GoreeCloud/gc-ui) |
| Linux, then Windows | Qt Quick |
| Engine | [Codi](https://github.com/GoreeCloud/codi) where it can carry the work, otherwise Rust. Decided by a test |
| Connections | QUIC with TLS 1.3. [iroh](https://github.com/n0-computer/iroh) is the first candidate |
| Server parts | Optional and self-hosted: relay, holding place and link page |

macOS, iPhone and iPad come later. AirDrop is not promised, and [this is why](docs/COMPETITIVE-OBJECTIVES.md).

## Find your way around

- [Roadmap](docs/ROADMAP.md)
- [Planned features](docs/PLANNED%20FEATURES.md) and [implemented features](docs/IMPLEMENTED%20FEATURES.md)
- [Architecture](docs/ARCHITECTURE.md)
- [Integrations](docs/INTEGRATIONS.md)
- [Competitive objectives](docs/COMPETITIVE-OBJECTIVES.md)
- [Upstream audit](docs/UPSTREAM-AUDIT.md)
- [Testing and release](docs/TESTING.md)
- [Security and privacy](SECURITY.md)
- [Changelogs](docs/CHANGELOGS.md)

[GoreeCloud Open Sync](https://github.com/GoreeCloud/open-sync) is a different product. It keeps the settings of apps the same, not files.

## Setup

There is nothing to install yet. To check the documents, run `python3 scripts/check_docs.py`.

## License

[Apache-2.0](LICENSE). No outside code is included. The name and icon are not covered by the code license. An earlier repository of the same name held an experimental Rust foundation under AGPL-3.0-or-later. None of it is included here.

| Document control | Value |
| --- | --- |
| Status | Planning |
| Internal document revision | rev.1 |
| External document version | 1.0.0 |
| Last edited | 2026-12-26T17:34:50+00:00 |
