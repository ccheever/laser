# Game core Content on compiler 3214567e49

## Shared providers through 31a620780c

No row changed status. Each of the four partial sources has a new
K implementation for a published specialization. All four still have
open typed operations. See NOTES.md under “For the lead” for the
remaining interfaces and BLOCKERS.md for the affected ranges.

| Source | Implemented | Evidence boundary |
|---|---|---|
| content.rs | da4d8f8bc3 runs computed and supplied Blob makers with shared sealed slots and retains them across captures. | Native owner and portable replay |
| authoring.rs | b55b0c121b builds lifecycle Blob and Seen nodes through shared Shape, About, fields and Wire. | Full stock Description export and digest in the harness |
| look_rows.rs | 12d4d85a9b builds sorted Style storage with Held and Data, and writes look diagnostic text and receipts. | Style in the harness, look diagnostics in Cargo |
| look_read.rs | 81332f91ff applies fault filtering, selection of active or outside storage, and duplicate suppression using the shared recorder. | Cargo and the harness |

The earlier audit and its command_value regressions are recorded in
AUDIT-RESPONSE.md and research.md. They remain part of the check.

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
| Replayed tests | 4 | 1,810 |

The assignment counts 3,720 lines including terminal empty lines.
The rung covers only the named behavior in coverage.csv. The complete
source is authoring/command_value.rs. The four partial sources still
contain these mixed ranges, each counted in full.

* **authoring.rs** needs open Listing reflection and derived metadata
  to construct typed descriptions. This affects 289 of 659 lines.
* **content.rs** needs stored game-specific makers, retained typed
  resources and deferred publication. This affects 403 of 670 lines.
* **look_read.rs** needs the game's typed Data and Clone operations,
  mixed recorder lifetime and scope error bridge. This affects 21 of 112 lines.
* **look_rows.rs** needs heterogeneous typed storage and codec lifetimes
  for retained Rc values. This affects 53 of 312 lines.

See BLOCKERS.md for the exact ranges and the four K probes. The line
counts measure affected source. They include decisions K already owns.

## Verification

The check started in a clean local clone of 9de89d5fd3, including
integration through 31a620780c, with fresh Cargo and compiler caches.
It used compiler 3214567e49, Rust reference fa6a2bcc0b and rustc
1.100.1 on Linux x86-64. No macOS host was available.

* The group joined 110 production and provider files, 28 shared
  modules, the lead's Wire and Reads projections and three History declarations.
  Lean approved 4,064 of 7,513 sites on native64 and wasm32, leaving
  3,449 residual checks per target. The build with RUST_TREE unset
  reproduced the source and 320,460-byte Wasm byte for byte.
* Nine million generated inputs matched Rust. Each of the million
  Style cases also checked the canonical encoding after replacement. The
  command comparison accepted 456,930 and refused 543,070 inputs.
  The endpoint matrix agreed on 6,272 cases with 1,036 acceptances.
  Additional checks covered 45,056 refusal messages, 90,112 typed
  fragments including short output retries, 16,384 decimal writes
  and 100,000 queue operations.
* The 529 stock vectors matched both committed bytes and the adapted
  oracle. All 591 main cases, ten direct import cases, seven isolated
  bounds checks and three History cases passed optimized native,
  ASan/UBSan and Pilot. All 243 targeted mutations and eight separate
  guard removals were detected. Wasm ran 108 ordinary, 68 delivery
  and 41 argument, resource and registration calls. The release Rust adapter type
  checked for Wasm. Its bake probe matched three requests, and its
  release game matched all three presentation scopes.
* Core passed 887 tests with 19 ignored. Scene passed 127 with two
  ignored. All 27 selected Scene Text tests passed. Each assigned
  test called K, with 19 in Content, 27 in initializers, four in bake
  and five in rows. Cargo reached 62 bindings including two History entries
  and the Game Data hash. The separate harness also reached numeric
  classification, Ordinary execution and registration, the lifecycle
  resource description, and both Style operations. Nine distinct Cargo
  tests reached each of the recorder and look diagnostic entries.
  The traces include 52 distinct Cargo tests that reached gc_content_seeds.
  The four original Rust test files matched the pinned sources. The
  check detected a whole-adapter bypass, all 68 individual skips
  and all 68 wrong answers substituted after successful K calls.
  Four additional Cargo runs detected skipped setup, load, digest
  and History calls in the original tests.
* The separate owner matched eleven histories in the native host,
  all three K test arms and Wasm. Its seeded model ran 100,000 steps.
  Each of ten skipped calls and ten substituted answers broke the
  observation. The 41,175-byte Wasm driver approved 215 of 339
  sites, leaving 124.
* repro/substitute.sh detected ten corruptions after successful K
  calls. Four ran against original Cargo tests. The others altered
  the Ordinary trace or registration, a resource name, look error text
  or a Style store or value.
* Seed 37 sampled eight edits in each of the five edited production
  files. The first run exposed a missing test for misaligned dependency
  loans. The repeat detected 38 of 40, including that guard. The fast
  stage detected 36. Both sweeps exited 1 with no timeouts. The final
  two survivors alter a local wake flag and which temporary bank
  holds the same triple. Neither can change the published result for
  Look. See mutation-survivors.tsv and the seed-37 input hashes.
* The offline repository gate passed 22 budget tests, issue formatting
  and LLP validation. The lead's group ledger validated 166 paths.
  All nine Content rows matched their kinds, newlines, rungs and status.

## Aggregate check

The lead's separate provider comparison at 31a620780c passes the
previous records mismatch and stops at `shared/lerp.lsrk differs from
its provider`. Content consumes none of the lerp declarations. The
group checked the newest base snapshot, 007, independently. No file
outside this group was changed in the Laser checkout by this lane.

## Benchmark

Nine paired samples of 20,000 content hashes gave medians of 6.201 ms
in Rust and 7.778 ms in K. Each checksum was 9530260944857441600.
The combined benchmark peaked at 10,752 KiB RSS. The measurement
covers hashing only on a shared machine with other builds running.
See repro/benchmark-11.txt.

## Process history

The preliminary clone at d93f22ea6c predated the sweep receipts.
Its Cargo, owner and replay checks passed, then repro/sweep.py stopped
with FileNotFoundError for oracle/sample-11-inputs.tsv. The subsequent
clean checkout includes those receipts and the added malformed loan test.

Earlier failures and recoveries remain in research.md, BLOCKERS.md
and AUDIT-RESPONSE.md. The direct --owner import of the published
executable dependency still fails. The working private entry uses
the lead's source projection. The ordinary sibling imports pass.

An early npm run in a previous pass triggered an automatic npm version
GET to registry.npmjs.org/npm, contrary to the lane's network restriction.
Subsequent npm checks used offline mode with the notifier disabled.
No compiler edits, installs or pushes were made.
