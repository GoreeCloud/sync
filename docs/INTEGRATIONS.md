# Integrations

Nothing is connected yet.

## Platform systems

| System | Use in Sync | State |
| --- | --- | --- |
| GoreeCloud UI | All screens, icons, tips and the setup wizard | Applies, planned |
| GoreeCloud Mesh | Read the state of transfers and folders, and start a send that a person allowed | Applies, planned for stage 3 |
| GoreeCloud Identity | Optional sign-in to use my relay, holding place and links. Not needed for nearby sending | Applies, planned for stage 3 |
| Open Sync | Settings, rules and device names of Sync. Never files or private keys | Applies, planned for stage 7 |
| Wardveil | Reports of unusual changes, and vulnerability checks of what runs | Applies, planned for stages 3 and 5 |
| GoreeShield | Consent, hidden details in files, and rules for what may leave a device | Applies, planned for stage 2 |

Each one is tested separately. None of them may be needed for nearby sending.

## Other GoreeCloud products

| Product | Connection |
| --- | --- |
| Files, Gallery | Send through Android's share menu first, then directly |
| Drive | May use Sync's transport. Drive stays the only owner of what is in Drive |
| Dispatch | Hands links and files to another device |
| Notify | A message when something waits for a decision |
| UCLI | The `sync` commands |
| GoreeCloud Containers | Runs the server parts, if it is qualified for them |
| GoreeCloud AI | Optional rules in plain words. OpenRouter is the other choice |
| Support | Bug reports, feature requests and help |

## Interfaces
Command line, a local API with keys that are limited to certain actions, webhooks, and a stateless MCP server that reads by default. A program never gets the private key of a device.

## Outside

| Outside | Connection | State |
| --- | --- | --- |
| Android share menu, Linux file managers, Windows share menu | Send to Sync | Planned |
| Quick Share | Receive from and send to devices without Sync, starting on Linux | Planned for stage 6 |
| LocalSend | Optional compatibility, clearly marked as less protected | To be decided |
| Syncthing | Take over folder names, devices and ignore rules. Not both programs on one folder | To be decided |

| Document control | Value |
| --- | --- |
| Status | Planning |
| Internal document revision | rev.1 |
| External document version | 1.0.0 |
| Last edited | 2026-12-26T17:34:50+00:00 |
