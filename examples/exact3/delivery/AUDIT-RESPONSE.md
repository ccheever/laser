# Delivery audit response, round 3

The reviewer tested the port at the integration revision with Laser
91ed8193. I suspended the three affected source claims in 2b7dd4a7f3.
The new Linux runs use Laser 3214567e, Rust 1.100.1, Exact3 fa6a2bcc
and a git archive of c20ce20ce3 after merging e8e8008207. See
[coverage](coverage.csv), [evidence](evidence.json) and the
[measurement notes](research.md). The response to the previous two
reports remains in this file's history at 492b097c9.

## F1 — a new snapshot stopped the runner

I refreshed base text and its index from snapshot 007 and checked the
other copies against trust and data/crypto. The previous check required
the local folder name to equal the newest publication. The runner now
prints every matching snapshot and requires the actual bytes to match
the newest. The same text matches 005, 006 and 007. In a scratch tree, a simulated
008 passed with the same bytes and failed after adding one newline. Both the full command and
`./check.sh k` run this guard before building any of the 17 modules.
The latter uses the committed inputs with RUST_TREE unset.

## F2 — an adapter could ignore K outside six decisions

The original six reply probes and the stock substitution and symbol
omission checks remain. The extra check operates on a specific caller
even when another caller uses the same K symbol. It runs after the
unmodified tests of delivery and exact-apple-delivery.

1. [sites.py](oracle/adapter/sites.py) enumerates K calls in the
   materialized Rust projection. [consumers.tsv](oracle/adapter/consumers.tsv)
   lists the file, line, K symbol, enclosing function, test and intervention.
   [The binding](oracle/adapter/hits.rs) records the caller after K returns.
   The 151 sites cover 132 symbols in 127 consumers. Ordinary tests must
   reach 142 sites. The remaining nine need the supplemental tests.
2. Run a named test twice in fresh processes. Require a marker at that
   exact site both times, a normal pass and a libtest failure after
   changing just that site's answer. At 148 sites the binding changes a
   scalar. At three it clears output or state. A timeout, crash, missing
   marker or second pass fails the check. The runner then compares hashes
   of the enclosing functions to flag unreviewed changes to other paths.
3. I compiled both reviewer substitutions in scratch. Normally the
   directory flags test and the blob sweep test each passed then failed.
   FA discarded the flag answer and calculated the flags in Rust. Both
   runs passed. FB skipped the blob call while the release call remained.
   Both runs missed the required marker. A dummy call followed by Rust's
   decision gave two passes. The live check rejects all three outcomes
   independently of the source hashes.

This tests dependence on the selected inputs. It cannot exclude a second
implementation on an untested branch. The Rust host still performs file
and provider operations, holds locks, lends buffers and maps errors.

## F3 — prefix keys in installed assets

I added 24 BTreeMap-derived cases in [assets.rs](oracle/assets.rs).
Looking up `app.js` in `[app.js, app.js.map, index.html]` must return
ordinal zero. X5 reversed the comparison of lengths. The new vectors
failed on the mutant with `Error: laser_test_del_assets_35`. The
[fixed mutation list](oracle/mutations.tsv) now requires its rejection.
The native comparison adds a million mixed-length queries including
prefixes, absent keys, empty strings and multibyte names. A supplemental
test also queries both representations of the installed table.

## F4 — the last right child in a heap

[Four BTreeSet cases](oracle/collection.rs) compare the packed sorted
bytes and count, including three digests ending in 1, 2 and 3, and a
batch containing duplicates. With the new cases the X1 mutation from
`j+1<n` to `j+1<n-1` failed with `Error: laser_test_del_collection_0`.
It is a required mutation in the portable suite. The native generator
compares one million multi-batch unions and deletion decisions with a
BTreeSet. The large descending-order checks remain.

## F5 — unresolved calls returned zero digests

I committed the Rust-derived answers first in 38d853e979. The two
unfixed joins failed with `Error: laser_test_del_transfer_27` and
`Error: laser_test_del_trust_26`. Both now include the unchanged
[SHA-256 implementation](vendor/crypto/sha256.lsrk) from data/crypto.
[The replay](oracle/sha.lsrk) compares all 32 digest bytes with
exact-trust across eight combinations of input and split position per
library. It includes the empty input, abc, 64 and 200 bytes, plus
separate invalid inputs and seeded compression faults. The runner checks
each materialized join for unresolved bare calls. The isolated example
triggers `undefined calls` for `missing_initializer` in this check.

The [minimal K source](../feedback/repro/delivery-undefined-call.lsrk)
and [commands](../feedback/repro/delivery-undefined-call.md) reproduce
the compiler problem without delivery. Both 335a4d45 and 3214567e built
it with Lean 2/2 and printed `Ok(1) [0]`. The compiler issue remains open.

## Size limits and ownership

The reviewer also identified two inferred failures at the u32 loan
limit. Installed names too large to pack stay in ordered rows. K drives
a binary search with u64 positions and borrows 16 MiB windows. Retention
uses pages holding up to 134,217,727 digests. K sorts and compacts each
page and decides whether to query the next page. [The adapter tests](oracle/adapter/site_tests.rs)
force three-byte windows and two-digest pages. Portable tests exercise
wide cursors. No multi-gigabyte allocation was attempted. Other typed
packets in partial rows still have u32 limits.

K now builds and searches a typed archive index in a borrowed arena.
Rust still owns the strings, persistent queue payloads and shared host
resources. The seven partial source rows name their remaining work,
including typed serde, const clients and callbacks.

## Mutation records and reproduction

[Per-file records](oracle/mutation-runs.tsv) cover 40 mutations in each
of 17 local files. The 12 unchanged samples remain at 91ed8193. I reran
assets, faults, transfer, collection and directory at 3214567e, including
the shared collection tests. Additional checks cover name length and
window boundaries, refused asset completions, full heap batches, unknown
sites and rollback kinds. Across both pins the logs show 674 refusals,
[six equivalent changes](mutation-survivors.tsv) and no timeout.

Run `./check.sh` as described in the [README](README.md). Each Laser
test command names one file. The runner requires the matching completed
entry in a version 2 report, including for seeded failures. Fresh Rust
vectors must match the committed answers before replay. The full Linux
comparison includes the signed interruption and recovery matrix. Darwin
requires its own rerun and has no Linux syscall injection.
