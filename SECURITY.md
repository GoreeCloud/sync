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

## Threats to work through first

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

## Lessons from other products
LocalSend had a [flaw that let others on the network pose as a trusted device](https://github.com/localsend/localsend/security/advisories/GHSA-424h-5f6m-x63f), up to version 1.16.1, and a [flaw with page code in file names](https://github.com/localsend/localsend/security/advisories/GHSA-34v6-52hh-x4r4). Both become tests for Sync before the first version.

## Before the first release
A written threat model, a review of the chosen formats, tests with hostile names and damaged data, and a check of known vulnerabilities in every library.

## Report a problem
Use [private vulnerability reporting](https://github.com/GoreeCloud/sync/security/advisories/new). Please do not open a public issue for a security problem.

| Document control | Value |
| --- | --- |
| Status | Planning |
| Internal document revision | rev.1 |
| External document version | 1.0.0 |
| Last edited | 2026-12-26T17:34:50+00:00 |
