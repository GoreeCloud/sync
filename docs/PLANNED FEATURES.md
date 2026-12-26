# Planned features

Everything here is planned. Nothing is built. Stages are in the [roadmap](ROADMAP.md).

## Signature features

| Feature | What it does | Accepted when | Stage |
| --- | --- | --- | --- |
| One send | A person chooses who, and Sync shows the way it will use before it starts | The way shown is the way used, and a change of way is shown while it happens | 2 and 3 |
| Send and leave | The sender can close the app, and the receiver can be off | The file arrives later without either person doing anything | 3 |
| Keep in step | One tap turns a finished transfer into a folder that stays the same on both devices | Nothing is sent twice, and both people agreed first | 5 |
| Why can't I see it? | Finds the reason why a device is missing, such as VPN, firewall, guest Wi-Fi or a permission, and offers the fix | Each forced cause is named correctly on Android and Linux | 2 |
| No silent loss | Conflicts appear side by side, and mass deletions wait for a decision | No test loses a version without showing it first | 5 |

## Advanced

| Feature | Accepted when | Stage |
| --- | --- | --- |
| Pause and resume after a restart, a lost signal or a change of network | Finished parts are not sent again | 1 |
| Several ways to find a device at once: local network, Bluetooth, QR code, remembered address and typed address | Turning off any one of them still leaves the device reachable | 2 |
| Direct Wi-Fi without a shared network | Two Android phones exchange a file with no router | 2 |
| Receiving in the background on Android | A trusted device can send while the app is closed | 2 |
| Skip files that are already there, and keep both or replace | The choice is asked once for a whole transfer | 2 |
| Private and VPN networks such as NetBird and Tailscale | A device is found by its name or address there | 3 |
| Links with a limit on downloads and time, and a password if wanted | A used or expired link shows nothing about the file | 4 |
| Send only, receive only, or both, for each folder | A receiving folder never changes the sender | 5 |
| Choosing which folders and files a device keeps | Files that are not kept here are never treated as deleted | 5 |
| Ignore rules with a live preview, shared between devices if wanted | The preview matches exactly what is left out | 5 |
| Earlier versions and Trash, 30 days by default | Restoring works after a restart | 5 |
| Names that another system does not allow, and names that differ only in upper and lower case | The person sees them, and nothing is overwritten | 5 |
| Two folders on the same computer | The same tests pass as for two devices | 5 |
| Speed and data limits by time and network | Nothing is sent over mobile data unless it is allowed | 3 |
| Command line, local API, webhooks, and MCP that reads by default | A program can do only what its key allows | 3 to 5 |

## Intelligent, on the device

| Feature | Accepted when | Stage |
| --- | --- | --- |
| The way is chosen from what was fast and reliable before | It can be seen, turned off and cleared | 3 |
| People and devices that are likely wanted come first | The order never hides anybody | 2 |
| Hidden details such as location can be removed before sending | The file is checked after the removal | 2 |
| Warning about an unusual number of changes or deletions | Prepared cases are held, ordinary work is not | 5 |

## AI, off until someone connects a server

| Feature | Accepted when | Stage |
| --- | --- | --- |
| Describe an ignore rule or a sync rule in plain words | The rule is shown with its preview before it counts | 5 |
| Explain a conflict between two text files | It says what is sent before the first use, and never decides by itself | 5 |

The AI settings accept a self-hosted GoreeCloud AI server or an OpenRouter key. Nothing essential needs AI.

## In every GoreeCloud app
Grouped and searchable settings, a support center with help, FAQ and troubleshooting, bug reports, feature requests and feedback, verified links, the version, build, channel, date and revision, an About page with license and acknowledgments, a changelog, updates and known issues. Usage statistics belong to this app alone, are off, and start only after someone agrees.

## Left out on purpose
- Ads, tracking, paid features and a required account.
- A promise of AirDrop. See [competitive objectives](COMPETITIVE-OBJECTIVES.md).
- Continuous folder sync on iPhone and iPad, because iOS limits work in the background.
- Public relays or servers of other companies as a default.

| Document control | Value |
| --- | --- |
| Status | Planning |
| Internal document revision | rev.1 |
| External document version | 1.0.0 |
| Last edited | 2026-12-26T17:34:50+00:00 |
