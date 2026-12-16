# Game core Content on compiler 3214567e49

## Independent audit of 03cc742837

**F1** stopped the review before Cargo could run. The standalone
join now resolves the shared module imports, includes the lead's
Game Data wire writer once, and checks its declarations before
compilation. The build compares the three base sources with the
latest snapshot. Content has no private copy of base.

**F2** identified missing tests. Stock Rust and unmodified K agreed
on the inputs. The stock harvest now includes 36 examples around
infinite floating-point bounds, named and positional one-member
records and sign extension of i32, i16 and i8. The generator also
uses these shapes. Seeded changes 200 through 202 reproduce A3,
A4 and A8. See AUDIT-RESPONSE.md for the success and refusal cases.

Work continued on partial src/content.rs in 3d17abacc9. K builds the
ordered typed arguments and receipt bytes of all eleven refusals
using the shared GdsNotes and GdsFragment. The Rust host lends
the static names, constructs a host Fragment and delivers it.
The adapter check now derives its binding list from installed
calls and exercises the entries individually.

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
  dependency recorder and scope error bridge. This affects 21 of 112 lines.
* **look_rows.rs** needs heterogeneous typed storage and codec lifetimes
  for retained Rc values. This affects 53 of 312 lines.

See BLOCKERS.md for the exact ranges and the four K probes. The line
counts measure affected source. They include decisions K already owns.

## Verification

The check started in a clean local clone of 3d17abacc9, including
integration through aa4e82d684, with fresh Cargo and compiler caches.
It used compiler 3214567e49, Rust reference fa6a2bcc0b and rustc
1.100.1 on Linux x86-64. No macOS host was available.

* The group joined 101 production and provider files, ten shared
  modules, the lead's wire projection and three History declarations.
  Lean approved 2,887 of 5,172 sites on native64 and wasm32, leaving
  2,285 residual checks per target. The build with RUST_TREE unset
  reproduced the source and 237,100-byte Wasm byte for byte.
* All eight million generated comparisons matched Rust. The
  command comparison accepted 456,930 and refused 543,070 inputs.
  The endpoint matrix agreed on 6,272 cases with 1,036 acceptances.
  Additional checks covered 45,056 refusal messages, 90,112 typed
  fragments including short output retries, 16,384 decimal writes
  and 100,000 queue operations.
* The 503 stock vectors matched both committed bytes and the adapted
  oracle. All 560 main cases, five direct import cases, six isolated
  bounds checks and three History cases passed optimized native,
  ASan/UBSan and Pilot. All 220 targeted mutations and seven separate
  guard removals were detected. Wasm ran 108 ordinary, 68 delivery
  and 41 argument, resource and registration calls. The release Rust adapter type
  checked for Wasm. Its bake probe matched three requests, and its
  release game matched all three presentation scopes.
* Core passed 887 tests with 19 ignored. Scene passed 127 with two
  ignored. All 27 selected Scene Text tests passed. Each assigned
  test called K, with 19 in Content, 27 in initializers, four in bake
  and five in rows. Cargo reached 59 bindings including two History entries
  and the Game Data hash. The separate harness also reached numeric
  classification, Ordinary execution and its registered authoring
  description.
  The four original Rust test files matched the pinned sources. The
  check detected a whole-adapter bypass, all 62 individual skips
  and all 62 wrong answers substituted after successful K calls.
  Four additional Cargo runs detected skipped setup, load, digest
  and History calls in the original tests.
* The separate owner matched eleven histories in the native host,
  all three K test arms and Wasm. Its seeded model ran 100,000 steps.
  Bypassing any of the eight methods or either construction call
  broke the observation. The 29,989-byte Wasm driver approved 181
  of 278 sites, leaving 97.
* All five replacement controls in repro/substitute.sh detected
  incorrect answers after successful K calls. The original tests
  failed on an incorrect setup size, a wrong load argument and a
  fixed digest. Changing the first Ordinary argument or the registered
  tick rate changed only its corresponding stock observation.
* Seed 23 initially left three changes undetected. The log showed
  `2 SURVIVED` in command_value.lsrk and `1 SURVIVED` in display.lsrk.
  The new member bounds, member width and exact append tests cover
  those three changes. The repeat on command_value, display and
  fragment refused all 36 edits with zero timeouts. Two were invalid
  range syntax. The compiler refused those before any test ran.
  See mutation-survivors.tsv for equivalent
  changes on earlier runs, including the two unreachable returns
  in roots.lsrk. Earlier samples stay with their original pins.
* The offline repository gate passed 22 budget tests, issue formatting
  and LLP validation. The lead's group ledger validated 166 paths.
  All nine Content rows matched their kinds, newlines, rungs and status.

The independent count check caught an error in the original receipt.
It said `adapter_entries: 12` because the last bake test reused the
inventory variable. I fixed the writer and added assertions against
both control lists and the union of Cargo and harness calls. Reissuing
the receipt from the original logs changed only that count to 62.
The final mutation digest verification ran separately on the same
inputs. Neither change altered the K, adapter, tests or vectors.

## Aggregate check

At aa4e82d684 the lead's separate provider comparison stopped at
`shared/records.lsrk differs from its provider`. Game Data has appended
records. The Content fragment uses the fields present in both copies.
NOTES.md requests synchronization by the lead. No shared file was
edited here.

## Benchmark

Nine paired samples of 20,000 content hashes gave medians of 20.665 ms
in Rust and 25.537 ms in K. Each checksum was 9530260944857441600.
The combined benchmark peaked at 10,752 KiB RSS. The measurement
covers hashing only on a shared machine with other builds running.
See repro/benchmark-9.txt.

## Process history

Earlier failures and recoveries remain in research.md, BLOCKERS.md
and AUDIT-RESPONSE.md. The direct --owner import of the published
executable dependency still fails. The working private entry uses
the lead's source projection. The ordinary sibling imports pass.

An early npm run in a previous pass triggered an automatic npm version
GET to registry.npmjs.org/npm, contrary to the lane's network restriction.
Subsequent npm checks used offline mode with the notifier disabled.
No compiler edits, installs or pushes were made.
