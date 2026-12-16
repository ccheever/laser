# Snapshot group report

The port is partial. All three Rust test files now reach K in every case.
Seven source files still require Rust. No source row is complete and
there is no crate-wide or shipping readiness claim.

| Highest evidence rung | Files | Physical Rust lines | Status |
|---|---:|---:|---|
| 0 and 1 | 0 | 0 | No rows remain at these rungs |
| 2 | 7 | 2,791 | Partial implementations with differential evidence |
| 3 | 3 | 2,027 | Replayed Rust test files |
| Total | 10 | 4,818 | Assigned files only |

These are whole-file counts. They do not measure lines replaced.

## Rows raised

* tests.rs moved from rung 0 to 3. All 26 cases reach K. Standalone
  member diagnostics, manifest identifiers and labels, and the watch
  recommendation product limit cover the three earlier exits.
* activity_tests.rs moved from rung 0 to 3. All ten cases reach K,
  including the earlier standalone member and manifest refusals.
  The integrated Caltrain publication now writes K TypeScript bytes.
* publication_tests.rs remains at rung 3. Its single case exercises
  name interning and transitive component closure. The embedded
  paragraph test is the 38th case and belongs to a partial source file.

## Changes to partial sources

K now owns the component symbol table and visited flags, referenced
style selection, live time decisions, stable diagnostic order and
adjacent deduplication, affine gradient stop interpolation, greedy
refresh record matching, family selection, preview subtree pruning and
the complete inline refusal message. The new K operations run in the
scratch copy of the real CLI. The separate batch and bake state machines
still take synthetic completions. The manifest and source stand-ins are
local to this group. No files in those groups are counted here.

## Verification

* Compiler 3214567e and Exact3 fa6a2bcc. The pre-edit full comparison
  at 4dea47ef67 showed 33 of 38 cases reaching 14 installed exports.
* Lean approved 390 of 668 sites in 18 implementation modules. The
  remaining 278 checks are active.
* The check compared 1,510 transcript rows and replayed 613 tests
  each on native optimized, native sanitizer, Pilot and wasm32.
  Seeded native comparisons accounted for 16 million cases.
* The 18 mutation samples contain 694 changes. Tests rejected 678.
  All 16 survivors have equivalence arguments and no run timed out.
  The 11 unchanged modules retained their samples. The seven new
  modules used two jobs and the fast predicate check.
* The original nine paired runs of the warmed admission benchmark
  matched on 224,000 admissions per arm. Median elapsed time was
  1.26 ms in K and 11.45 ms in Rust. Rust recorded zero incremental
  heap bytes. The measurement excludes setup and retained caches.
  No time or memory claim is made for the full port.

## Remaining dependency calls

| Partial file | Unavailable K operation | Original Rust lines retained / assigned |
|---|---|---:|
| entry.rs | cli_manifest_widgets | 1,172 / 1,191 |
| activities.rs | cli_manifest_live_activities | 272 / 428 |
| values.rs | ks_background_image_check | 309 / 361 |
| snapshot.rs | cs_parse | 259 / 329 |
| refresh.rs | cli_bake_with_warnings | 225 / 265 |
| paragraphs.rs | cs_expand_checked_for_verification | 127 / 148 |
| inline.rs | cli_boot | 22 / 69 |

The minimal callers in repro/ report the missing provider definitions.
BLOCKERS.md includes the diagnostics, retained-line calculation and
earlier test failures. NOTES.md requests complete source and plan
leases from the lead. The driver and manifest groups still have only
assignment ledgers. Rust also owns the large-loan boundary, parts of
diagnostic rendering, artifact serialization and filesystem effects.
Inputs larger than a u32-indexed tape remain unverified and can exceed
the current adapters' capacity. The schema tools assume validated plans.

## Full comparison and controls

The final unchanged ./check.sh exited 0. Both Cargo commands exited
101 with the same 2,276 CLI passes, 116 failures and two ignored cases.
The failures span compile_cost (1), it (107), llp1248_wave1 (1),
pages (1), ported (2) and vnext (4). Both runs passed 19 exact-agent-mcp
tests. All 38 snapshot cases passed. The trace counted 4,323 calls
across those 38 cases and all 23 installed K exports. Each of the 23
skips and 23 overwritten answers caused failures. All 23 test-only
Rust-answer substitutions restored passing tests despite a corrupt
K answer, so the required-failure gate rejects every bypass.

Two earlier full comparisons failed on different clock advice growth
cases on the adapted side, at 7.1x and 6.4x. Their evidence is retained
at 69874a3e91 and 852b93fbc8. No case was omitted or threshold changed.
The final stock and adapted growth binaries each passed all nine tests
in three alternating pairs. See oracle/growth-23-exports.txt for hashes
and results. No integrated performance conclusion follows from them.
