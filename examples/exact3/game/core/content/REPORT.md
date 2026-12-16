# Game core Content on compiler 3214567e49

## Published providers through 6af607bf61

No source advanced to complete. Content uses all ten published interfaces
for the behaviors below. The unbound types and operations needed by each
partial source are listed in NOTES.md under “For the lead”.

| Source | Commit | Work moved to K |
|---|---|---|
| content.rs | 75daf2b38d | Check the open source budget. Load one supplied lifecycle Blob, apply a queued edit and restore its checkpoint. |
| authoring.rs | 73decf87b4 | Intern projected nodes, declare assets, export the description, register its derived shape and bind checked tools. |
| look_rows.rs | aefd05b27c | Decode the selected positional Style record through a checked listing and compare a fresh encoding before exposing the value. |
| look_read.rs | 7b962da5ef | Retain the admitted bake scope for lookup and use the registered decoder for named Style values. |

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

The source check ran in the lane with a fresh compiler cache and
detached Cargo adapter. The later merge changed no game/core file.
It used compiler 3214567e49, Rust reference fa6a2bcc0b and rustc
1.100.1 on Linux x86-64. No macOS host was available.

* Lean approved 5,025 of 9,217 sites on each of native64 and wasm32,
  leaving 4,192 residual checks on each. Rebuilding with RUST_TREE
  unset reproduced the joined source, generated Rust bindings and
  433,609-byte Wasm module byte for byte.
* The ten million generated cases include a million lifecycle saves. Rust and K
  agreed on 250,228 successful restores and 749,772 refusals. The
  malformed save projection reports a single rejection status. Missing
  pending content reports E0492. The million Style cases exercise both
  the scalar codec and the newly bound canonical record decoder. The
  command comparison accepted 456,930 and refused 543,070 inputs.
  The endpoint matrix agreed on 6,272 cases with 1,036 acceptances.
  Additional checks covered 45,056 refusal messages, 90,112 typed
  fragments including short output retries, 16,384 decimal writes
  and 100,000 queue operations.
* The 534 stock vectors matched both committed bytes and the adapted
  oracle. All 600 main cases, 19 direct import cases, seven isolated
  bounds checks and three History cases passed optimized native,
  ASan/UBSan and Pilot. All 257 targeted mutations and eight separate
  guard removals were detected. Wasm ran 108 ordinary, 68 delivery
  and 41 argument, resource and registration calls. The release Rust adapter type
  checked for Wasm. Its bake probe matched three requests, and its
  release game matched all three presentation scopes.
* Core passed 887 tests with 19 ignored. Scene passed 127 with two
  ignored. All 27 selected Scene Text tests passed. Each assigned
  test called K, with 19 in Content, 27 in initializers, four in bake
  and five in rows. Cargo reached 64 bindings. The closed harness
  covered the other eight, including the derived description shape,
  the saved Blob lifecycle and the bound Style decoder. The original
  tests reached source budget validation in 53 cases, node interning
  in 130, builder export in 126, checked tool expansion in 118, bake
  validation in three and the new bake scope read in one.
  The four original Rust test files matched the pinned sources. The
  check detected a whole-adapter bypass, all 72 individual skips
  and all 72 wrong answers substituted after successful K calls.
  Four additional Cargo runs detected skipped setup, load, digest
  and History calls in the original tests.
* The separate owner matched eleven histories in the native host,
  all three K test arms and Wasm. Its seeded model ran 100,000 steps.
  Each of ten skipped calls and ten substituted answers broke the
  observation. The separate Wasm driver was 41,175 bytes.
* repro/substitute.sh detected ten corruptions after successful K
  calls. Four ran against original Cargo tests. The others altered
  the Ordinary trace or registration, a resource name, look error text
  or a Style store or value.
* Seed 43 sampled six faults in each of the five edited production K
  files. The sweep exited 1 with 26 refused, four equivalent survivors
  and no timeouts. One mutation writes ignored node fields, one drops
  a lookup of the only sealed name, one elides a lookup of the sole
  listed type and one changes a redundant check on a successful
  decode. See mutation-survivors.tsv and oracle/sample-12-inputs.tsv.
  The replay verifier checked the compiler pin and all input hashes.
* The offline repository gate passed 22 budget tests, issue formatting
  and LLP validation. The lead's group ledger validated 166 paths.
  All nine Content rows matched their kinds, newlines, rungs and status.

## Aggregate check

The lead's provider comparison now passes, including records and lerp.
The independent base check compared every vendored file with snapshot
007. All Laser changes by this lane stay in the Content group.

## Benchmark

Nine paired samples of 20,000 content hashes gave medians of 6.905 ms
in Rust and 9.005 ms in K. Each checksum was 9530260944857441600.
The combined benchmark peaked at 10,752 KiB RSS. The measurement
covers hashing only on a shared machine with other builds running.
See repro/benchmark-12.txt.

## Process history

The budget test first put a digest in the key column. I corrected the
fixture. The first Style test found an undersized graph bank. I raised
the scratch reservation from 48 to 160 words and verified the decoder
against stock. I stopped the preliminary mutation sample after changing
the tests, then ran all five files again. The initial import run preceded
the empty-slot and unordered-directory assertions. The independent
build repeated all direct imports with the final tests. The main replay
and final mutation run also include them.

Earlier failures and recoveries remain in research.md, BLOCKERS.md
and AUDIT-RESPONSE.md. The direct --owner import of the published
executable dependency still fails. The working private entry uses
the lead's source projection. The ordinary sibling imports pass.

An early npm run in a previous pass triggered an automatic npm version
GET to registry.npmjs.org/npm, contrary to the lane's network restriction.
Subsequent npm checks used offline mode with the notifier disabled.
No compiler edits, installs or pushes were made.
