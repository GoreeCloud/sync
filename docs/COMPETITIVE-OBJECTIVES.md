# Competitive objectives

Checked on December 26, 2026 from public pages. Reports by users are single reports, not measurements. None of these products was tested for this record.

## What exists

| Product | Strong at | Weak at |
| --- | --- | --- |
| AirDrop | Works at once between Apple devices | Apple only, apart from Quick Share on newer Android phones |
| Quick Share | Built into Android. Works with AirDrop on [more than 70 models](https://www.techtimes.com/articles/332375/20261209/google-brings-airdrop-via-quick-share-more-70-android-devices.htm) | Made for devices close by, and does not keep folders the same |
| LocalSend | Open source, on every common system | Same network only, and devices are not always found |
| Syncthing | Open folder sync without a central server | [No official Android app since December 2024](https://www.relaaay.com/blog/syncthing-android-2026). Not made for a quick send |
| wormhole.app | A link that anybody can open | [Files above 5 GB need the sender's page to stay open](https://wormhole.app/faq). No app, and not fully open source |

I wrote "wormhole.io" in my first request. This record reads it as wormhole.app. Magic Wormhole is a different, open-source project.

## Problems that Sync has to solve

| Problem | Evidence | Sync is better when |
| --- | --- | --- |
| Devices are not found | [LocalSend 527](https://github.com/localsend/localsend/issues/527), also after an update in 2026 | One failed method never hides a device, and the reason is shown |
| Others can pose as a trusted device | [LocalSend advisory](https://github.com/localsend/localsend/security/advisories/GHSA-424h-5f6m-x63f), fixed in 1.17.0 | The prepared attack fails |
| No sending without a shared network | [LocalSend 189](https://github.com/localsend/localsend/issues/189), 64 reactions, and [2523](https://github.com/localsend/localsend/issues/2523), 53 | Two Android phones manage it without a router |
| No receiving while the app is closed | [LocalSend 2153](https://github.com/localsend/localsend/issues/2153), 37 | A trusted device can send to a phone in a pocket |
| An interrupted transfer starts again | [LocalSend 1191](https://github.com/localsend/localsend/issues/1191), 14 | It continues from the last checked part |
| Ignore rules are hard | [Syncthing 2491](https://github.com/syncthing/syncthing/issues/2491), 150 | The effect is visible before it counts |
| Two folders on one computer | [Syncthing 4721](https://github.com/syncthing/syncthing/issues/4721), 101 | It works like two devices |
| Not every device needs every file | [Syncthing 9083](https://github.com/syncthing/syncthing/issues/9083), 77 | Files can stay away without counting as deleted |
| Conflicts are hidden | [Syncthing 8114](https://github.com/syncthing/syncthing/issues/8114), 52 | Every conflict is counted and shown side by side |
| Large links depend on an open page | [wormhole.app](https://wormhole.app/faq) | The sender can switch off |

The numbers are reactions on GitHub on that day.

## AirDrop: no promise
AirDrop uses a wireless link of Apple's own. [Windows has no driver for it](https://github.com/Joss943/opendrop), and Linux needs certain Wi-Fi cards. iPhones get the link page first and an app later. On Android phones that support it, Quick Share already covers AirDrop.

## What would make Sync worth using
One app replaces three on my own devices, nobody has to think about the way, and no file is lost. That is measured by the gates in the [roadmap](ROADMAP.md), not by the number of features.

| Document control | Value |
| --- | --- |
| Status | Planning |
| Internal document revision | rev.1 |
| External document version | 1.0.0 |
| Last edited | 2026-12-26T17:34:50+00:00 |
