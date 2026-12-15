# Game core content audit

## Seven checks

1. On 2f0700f0 and rustc 1.100.1 (20ddd0171 2026-11-25), native64 and wasm32 passed Lean and release builds with 1,996 of 3,596 sites approved on each. No Content entry in SILENT-FINDINGS and no f32 literal arithmetic in the group.
2. On Linux x86-64, a fresh git archive of 59be214a2 passed ./check.sh with new target and cache directories and an unchanged checkout hash. No macOS host was available.
3. With RUST_TREE unset, ./check.sh build reproduced the same K and Wasm bytes. The 170-file aggregate passed ../check.sh build on both targets with 5,987 of 10,880 sites approved.
4. Unmodified core tests passed 887 with 19 ignored, and dependent exact-game-scene passed 127 with 2 ignored. Another 27 selected Scene Text tests passed. The trace saw 49 different Cargo bindings, one additional binding in the harness and K calls in 54 of 55 assigned cases. All eight skip controls failed as intended.
5. The nine rows total 3,711 Rust newlines. Each has rung 3 evidence for its named subset. Two sources are complete, three sources and one test are partial and three tests are replayed. The receipt takes both tool versions from the run.
6. All 418 recorded rows, five million generated comparisons, 16,384 decimal checks and 176 Wasm calls agreed. Four isolated bounds cases passed and five guard removals failed.
7. The final replay passed 449/449 and refused 115 targeted mutations. Six files sampled by kmutate yielded 43 refusals, one equivalent survivor and zero timeouts. See mutation-survivors.tsv and oracle/sample-audit.tsv.

## Coverage by highest evidence

| Rung | Files | Rust newlines |
|---|---:|---:|
| 0 | 0 | 0 |
| 1 | 0 | 0 |
| 2 | 0 | 0 |
| 3 | 9 | 3,711 |
| 4 | 0 | 0 |

| Status | Files | Rust newlines |
|---|---:|---:|
| Complete source | 2 | 260 |
| Partial source | 3 | 1,641 |
| Replayed tests | 3 | 1,281 |
| Partial test | 1 | 529 |

These are file totals. They include Rust-owned portions. README.md
identifies the runtime operations and separate K specializations.
All 55 assigned cases passed. Content reached K in 18/19, initializers
27/27, bake 4/4 and rows 5/5. See evidence.json for each first call,
the full set of observed bindings and the generated comparison counts.
The combined ledger accepts the group counts and preserves its own
assignment convention of 3,720 lines.

## Reproduction and corrections

The first archive check at e62335d63 stopped with
`AssertionError: {95}` after one length-guard deletion went undetected.
The added overflow input now catches that deletion in isolation.
After a successful run at b5cd771d0, further sampled regressions and
a dependent suite were added. The full run at 59be214a2 includes both
in one invocation from a new archive. The first output line names
the scratch directory with evidence.json. The offline repository gate
passed 22 budget tests, issue checks and the LLP reference check.
The local ledger verifies all nine paths, newline counts and receipt
hashes, and compares the assigned tests with the original Rust files.

The closed Blob specialization now refuses byte values over 255.
A slot, byte count, index or offset exceeding its projected range is
checked before conversion. The regression tests cover distinct marker
values, malformed plans and sources, refusal order and pending reuse.
For earlier failures and each sampled miss see research.md.

## Remaining blockers

* In src/authoring.rs the game still supplies open Listing reflection,
  derived metadata and construction of typed Description objects.
  This affects 294/659 lines (44.6%).
* In src/content.rs open game callbacks, retained typed roots, deferred
  world publication, debug fault effects and host Fragment delivery
  affect 455/670 lines (67.9%). The closed session has separate K tests.
* In src/look_rows.rs reader closures, user codecs and retained
  Rc<dyn Any> lifetimes affect 53/312 lines (17.0%).
* In tests/content.rs the game with no content opens a typed checkpoint
  without entering a Content binding. History has a K pin and root
  implementation. The adapter still calls the Rust checkpoint owner.
  This affects 8/529 lines (1.5%). See repro/checkpoint.py.

BLOCKERS.md lists the mixed source ranges and the probes. The fractions
measure affected source ranges, including the work K already owns.

## Benchmark and process history

Nine checksum-matched samples of 20,000 content hashes gave median
Rust 5.90 ms and K 7.48 ms. Combined process peak RSS was 10,752 KiB.
See oracle/benchmark-audit.txt. This measures hashing on a shared host.

The first npm check in an earlier pass triggered an automatic npm
version GET to registry.npmjs.org/npm, contrary to the lane's network
restriction. Subsequent npm runs used offline mode with the notifier
disabled. No compiler edits, installs or pushes were made.
