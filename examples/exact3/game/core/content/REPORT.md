# Game core content audit

## Independent review

The five findings and their reproductions are in AUDIT-RESPONSE.md.
The release Wasm bake check caught a stale-description refusal with
an unexpected call to describe (`1752 !== 1`). The fixed adapter and
stock Rust both return 1, 1 and 0 for stale, matching and absent bakes.
The complete Rust adapter also passes the release Wasm type check after
a fix for `E0432` in the description projection. The release bake
probe calls K three times. It checks the arguments and the eight-byte
layout. Execution of a whole release game through the presentation
scopes remains unverified.

Returning the stock Rust bake answer now fails the negative control
with `AssertionError: ('gc_content_describe_request', b'')`. The two
named Cargo success and refusal cases must each reach both K bindings
in order. The record arity and due-tick changes failed three of the
five initial focused tests. Both faults have individual checks in the
regular replay. No Content copy needs a base refresh under R13.

K now selects command tools and formats complete command extent errors,
including nested defaults. Rust still supplies the typed metadata. The
dependent Scene Text tests witness seven specific K bindings, including
the two new functions.

## Validation

* On Linux x86-64 the clean git archive of 4521d43f7 used fresh target
  and cache directories, compiler 9d7587d8 and rustc 1.100.1
  (20ddd0171 2026-11-25). The archive was byte-identical after the run.
  No macOS host was available.
* The 72-file Content join at integration 3b5476346 passed Lean and
  release builds on native64 and wasm32. Each target had 2,182 approved
  sites and 1,748 residual checks. The build without RUST_TREE reproduced
  both the K source and the 260,564-byte Wasm module.
* The 186-file core aggregate passed both targets with
  6,389 of 11,543 sites approved per target.
* All 423 reference rows matched. The replay passed 463/463 with
  agreement between native release, sanitizers and Pilot. All five
  million generated comparisons, 16,384 decimal checks and 176 K Wasm
  calls agreed. Four isolated bounds cases passed.
* The check detected 134 targeted mutations, five isolated guard
  deletions and 12 skipped-call controls. A separate seed 19 sample
  across the six implementation files detected 46 of 48 changes with
  zero timeouts. The two equivalent changes produce a nonzero sample
  status. See mutation-survivors.tsv and oracle/sample-review.tsv.
* The adapted core passed 887 tests with 19 ignored. The dependent
  Scene suite passed 127 with two ignored. All 27 selected Scene Text
  tests passed. Cargo reached 51 distinct Content bindings. The oracle
  harness reached one additional binding.
* The local checks compare the merged source, vectors, pins, line
  totals and the four unmodified test files with the run. All nine
  paths matched GROUPS.tsv with one claim each across the port.
  The offline repository gate passed 22 budget tests, issue checks
  and LLP validation.

## Combined ledger

At 3b5476346, `python3 ../oracle/ledger.py --groups --newlines`
stopped on the first group, before reading Content. Its output was
`AssertionError: ('delivery', '2f0700f0c59dbe568fb89bcc0548a577065dcede')`.
Delivery's receipt needs renewal or lead handling of the pin transition.
The Content receipt matches the active pin. See NOTES.md.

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
| Complete source | 1 | 148 |
| Partial source | 4 | 1,753 |
| Replayed tests | 3 | 1,281 |
| Partial test | 1 | 529 |

These are file totals, including Rust-owned portions. The assignment
counts 3,720 lines by a different convention. Rung 3 covers the named
behavior in coverage.csv. Only authoring/command_value.rs is complete
among the sources. All 55 assigned cases passed. Content reached K in
18/19, initializers 27/27, bake 4/4 and rows 5/5. See evidence.json
for each first call and README.md for the ownership boundary.

## Remaining blockers

* In src/authoring.rs the game still supplies open Listing reflection,
  derived metadata and construction of typed Description objects.
  This affects 292/659 lines (44.3%).
* In src/content.rs open game callbacks, retained typed roots, deferred
  world publication, debug fault effects and host Fragment delivery
  affect 455/670 lines (67.9%).
* In src/look_read.rs the host performs typed decoding and retention,
  dependency recording and scope errors. Including scope integration,
  this affects 36/112 lines (32.1%). The release bake adapter and
  K scopes run separately. Exercising them together in a typed Wasm
  game requires linking the game's buffers with the K module.
* In src/look_rows.rs reader closures, user codecs and retained
  Rc<dyn Any> lifetimes affect 53/312 lines (17.0%).
* In tests/content.rs the game with no content opens a typed checkpoint
  without entering a Content binding. The adapter still calls the Rust
  checkpoint owner. This affects 8/529 lines (1.5%). See repro/checkpoint.py.

BLOCKERS.md lists the mixed source ranges and the probes. The fractions
measure affected source ranges, including the work K already owns.

## Benchmark and process history

Nine paired samples of 20,000 content hashes gave median times of
5.276 ms for Rust and 6.131 ms for K. Each checksum was 9530260944857441600.
The combined benchmark process peaked at 10,752 KiB RSS. This measures
hashing on a shared host. See oracle/benchmark-review.txt.

The first npm check in an earlier pass triggered an automatic npm
version GET to registry.npmjs.org/npm, contrary to the lane's network
restriction. Subsequent npm runs used offline mode with the notifier
disabled. No compiler edits, installs or pushes were made.
