# Game 3D lead results

This is a values integration in a mixed game workspace. The frozen
layout and 13-way assignment cover all 142 Rust files. The lead's six
files account for 820 of 37,373 physical lines. The split follows
WORKAROUNDS R6. Every other file belongs to one of 12 open groups in
GROUPS.tsv, so none of those paths is claimed a second time here.

| Highest rung reached | Files | Rust lines | Scope |
|---|---:|---:|---|
| No evidence in this lane | 136 | 36,553 | 37 sources, 91 tests, eight examples in other groups |
| 1 only | 0 | 0 | |
| 2 only | 0 | 0 | |
| 3, release | 6 | 820 | Four complete source files (782), two replayed test files (38) |
| 4 | 0 | 0 | Reserved for the coordinator |

## Verification

The compiler and Exact3 pins, toolchain, host and command exits are in
evidence.json. All build output is in scratch. No reference source,
shipping code or compiler was edited.

* The 142 paths, file counts, 13 groups, dependency order, single-writer
  rule, six lead rows, 218 vendor checksums and frozen schema passed
  validation. The 91 record tests read all 502 fields on native optimized,
  sanitizer and Pilot builds. The independent multi-file test also passed
  on all three builds and Wasm. A separate build with RUST_TREE set
  to an absent directory produced both libraries and ran the graph.
* Lean verified the library for native64 and wasm32. Each has 150 approved
  sites and 48 residual checks. The three-arm differential passed 30
  batches over 1,189 vector rows. Node executed the 30 Wasm batches.
* The full gate refused all 21 directed edits. Across the independent
  five-file sweep, 199 of 200 mutations were refused. The one equivalent
  case is in mutation-survivors.tsv. No final trial timed out.
* The native shader comparison covered 16 shaders at six output lengths
  each. The integrated release run passed 232 3D tests with 31 ignored
  and five sky tests with none ignored. All eight test programs finished.
  The additional wire example compared all 325 ordinary records and 15
  declaration rows with stock and checked 258 evolution cases.
* Stock release passed 232 3D and three mesh-gen tests with 31 ignored
  in 3D. The sky suite is the dependent used for the adapter.
* The named benchmark recorded 11 pairs, two warmups and three separate
  process memory readings. Median time for 256 shader calls was 9.765 ms
  Rust and 69.608 ms K. Peak RSS was 2,129,920 and 2,113,536 bytes
  respectively. Machine noise was high. Retain the shipping implementation.

## Failures and recovery

* The stock development test `every_test_file_is_registered` failed.
  The exact Bun diagnostic and the 317-pass, one-failure suite line are
  in BLOCKERS.md. The adapter development run finished all eight programs
  with 354 passes, one failure and 44 ignores. Its sole failure reproduced
  the stock Bun diagnostic exactly. No installation or filtering was done.
* The default SDK produced `ld64.lld: error: could not load TAPI file`
  and `unknown target arm64e.x1-macos`. SDK 26 resolved the link.
  `xcrun` alone reported `SDK "macosx26" cannot be located`. The
  first package probe reported `awk: nonterminated character class`,
  then matched two paths. The final receipt query selects one installed
  SDK. The same native tests pass with it.
* The first scratch adapter failed with
  `error[E0432]: unresolved import f32`. A typed from_bits helper fixed
  the conversion. The first cross-file write attempt gave LSR0203.
  BLOCKERS.md contains the reproducer and joined-source boundary.
* While adding the wire fixture, the interim suite reported
  `[LSR0102] unknown K function g3_test_wire`. The full reader replay
  and seeded mutations now pass. Earlier mutation misses and one stopped
  non-advancing mutant are described in research.md and BLOCKERS.md.
* The first repository gate printed
  `LLP references and metadata: spawnSync python3 ETIMEDOUT` and
  `Gate exceeded its 60-second budget.` All four prescribed commands
  passed separately. Caps inspected seven categories, 22/22 regression
  tests passed, issue format passed, and ref-check found zero errors or
  unchecked references in 1,640 references and 271 LLP documents.
  The subsequent complete `npm run check` retry passed in 54.01 seconds.

* The branch-wide whitespace check reports
  `vendor/game/math/types.lsrk:74: new blank line at EOF.` The file
  compares byte-identical with its provider. The brief requires unchanged
  vendor copies. The check excluding vendor passes.

## Remaining work

The coordinator can staff all 12 ready groups. Their path lists, owners,
prerequisites and K entry points are in GROUPS.tsv, PLAN.md and README.md.
Their code and test adapters have not landed here. Integrate them in
provider order before claiming any whole-crate rung. The separate
development failure also requires the project's pinned Bun runtime.
See BLOCKERS.md for the toolchain constraints and research.md for the
limits of the release experiment.
