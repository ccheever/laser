# Game core Content on compiler 3214567e49

## Independent audit of aa4e82d684

The reviewer ran the integration branch with Content at e91e8a5136.
The independent verdict for command_value.rs was complete at rung 2.
The reviewer found no incorrect unmutated result. The duplicate Store
meter blocked the integration build, and the review ended before its
separate scratch runs finished the Cargo suites.

**F1** is addressed in 72de2976c9 and 5b06e8014e. The standalone
join calls the lead's with_meter on the World types and requires one
GsPresentWork. The helper also rejects incompatible layouts. The
group verifies the shared wire writer and all three snapshot 007
base files. It has no separate base copies.

**F2** is addressed in 9bc2428102 and 5b06e8014e. The 52 edge
vectors now cover all seven mutations on the exact reviewer inputs
or, for duplicate tags, a minimal conflicting pair. The check compares
every byte of the public diagnostic, including the path of a bad enum
child. See AUDIT-RESPONSE.md for the success and refusal cases.

Work continued on partial src/content.rs in cc72dea0c8. On load,
gc_content_seeds filters supplied values and compacts a borrowed row
array in K. The retained root numbers address the original host
values. Reverse order preserves the last insertion for a duplicate
key. The Rust host projects the typed data and retains its Rc roots.
The new K restore case uses the stock resolutions for alternating
initial and queued digests.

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

The check started in a clean local clone of 754620623b, including
integration through aa4e82d684, with fresh Cargo and compiler caches.
It used compiler 3214567e49, Rust reference fa6a2bcc0b and rustc
1.100.1 on Linux x86-64. No macOS host was available.

* The group joined 102 production and provider files, ten shared
  modules, the lead's wire projection and three History declarations.
  Lean approved 2,894 of 5,183 sites on native64 and wasm32, leaving
  2,289 residual checks per target. The build with RUST_TREE unset
  reproduced the source and 237,915-byte Wasm byte for byte.
* All eight million generated comparisons matched Rust. The
  command comparison accepted 456,930 and refused 543,070 inputs.
  The endpoint matrix agreed on 6,272 cases with 1,036 acceptances.
  Additional checks covered 45,056 refusal messages, 90,112 typed
  fragments including short output retries, 16,384 decimal writes
  and 100,000 queue operations.
* The 519 stock vectors matched both committed bytes and the adapted
  oracle. All 578 main cases, five direct import cases, seven isolated
  bounds checks and three History cases passed optimized native,
  ASan/UBSan and Pilot. All 231 targeted mutations and eight separate
  guard removals were detected. Wasm ran 108 ordinary, 68 delivery
  and 41 argument, resource and registration calls. The release Rust adapter type
  checked for Wasm. Its bake probe matched three requests, and its
  release game matched all three presentation scopes.
* Core passed 887 tests with 19 ignored. Scene passed 127 with two
  ignored. All 27 selected Scene Text tests passed. Each assigned
  test called K, with 19 in Content, 27 in initializers, four in bake
  and five in rows. Cargo reached 60 bindings including two History entries
  and the Game Data hash. The separate harness also reached numeric
  classification, Ordinary execution and its registered authoring
  description. The traces include 52 distinct Cargo test names
  that reached gc_content_seeds.
  The four original Rust test files matched the pinned sources. The
  check detected a whole-adapter bypass, all 63 individual skips
  and all 63 wrong answers substituted after successful K calls.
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
* Seed 31 initially left three changes undetected. A second swap
  and a partial diagnostic node now refuse two of them. The repeat
  caught 35 of 36 edits on the three affected files. The fast stage
  rejected 30. Two of the 35 changed exclusive range syntax and
  were refused by the parser. The other survivor changes a guard
  on return from a child. The earlier successful push guarantees
  the popped index is in range. See mutation-survivors.tsv. The
  sweep exited 1 for that equivalent survivor, with no timeouts.
* The offline repository gate passed 22 budget tests, issue formatting
  and LLP validation. The lead's group ledger validated 166 paths.
  All nine Content rows matched their kinds, newlines, rungs and status.

## Aggregate check

At aa4e82d684 the lead's separate provider comparison stopped at
`shared/records.lsrk differs from its provider`. Game Data has appended
records. The Content fragment uses the fields present in both copies.
NOTES.md requests synchronization by the lead. No shared file was
edited here.

## Benchmark

Nine paired samples of 20,000 content hashes gave medians of 5.672 ms
in Rust and 5.204 ms in K. Each checksum was 9530260944857441600.
The combined benchmark peaked at 10,752 KiB RSS. The measurement
covers hashing only on a shared machine with other builds running.
See repro/benchmark-10.txt.

## Process history

Earlier failures and recoveries remain in research.md, BLOCKERS.md
and AUDIT-RESPONSE.md. The direct --owner import of the published
executable dependency still fails. The working private entry uses
the lead's source projection. The ordinary sibling imports pass.

An early npm run in a previous pass triggered an automatic npm version
GET to registry.npmjs.org/npm, contrary to the lane's network restriction.
Subsequent npm checks used offline mode with the notifier disabled.
No compiler edits, installs or pushes were made.
