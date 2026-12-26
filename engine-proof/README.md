# Engine proof

A small command line program that answers the questions of stage 1 of the [roadmap](../docs/ROADMAP.md). It is not the app: it has no screens, and its format will change.

| Part | Written in | Job |
| --- | --- | --- |
| [rules](rules/rules.codi) | Codi | Decides: which names are safe, who is known, which part comes next |
| [src/store.rs](src/store.rs) | Rust | Saves a part, then notes it, then confirms it. Goes on after any stop |
| [src/main.rs](src/main.rs) | Rust | Joins the rules to [iroh](https://github.com/n0-computer/iroh) 1.7.0, which carries the connection |

**Why not everything in Codi:** Codi can't call C code yet, so it can't start iroh by itself. The other direction works: Rust holds the connection and asks the rules in Codi.

## Try it

You need Rust 1.91 or newer, and the [Codi](https://github.com/GoreeCloud/codi) compiler.

```sh
CODI=/path/to/codi cargo build --locked
python3 tests/forced_failures.py target/debug/sync-proof /tmp
tests/networks.sh target/debug/sync-proof /tmp /path/to/iroh-relay
```

Both tests use made-up files only. `networks.sh` works in private networks of its own and does not touch yours. On some systems it needs permission for that.

## Not ready for real use
The numbers that both people compare follow the idea of Bluetooth's numeric comparison. They have not been reviewed by an outside expert. One file is sent at a time, and there is no discovery.

| Document control | Value |
| --- | --- |
| Status | Proof |
| Internal document revision | rev.1 |
| External document version | 1.0.0 |
| Last edited | 2026-12-26T18:24:37+00:00 |
