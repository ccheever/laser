# Apple tool lead handoff

The crate remains incomplete. The lead owns controls and selection. The interface,
frozen types and writer manifest are in examples/exact3/apple/tool on
branch lane/apple-tool-lead. The 97 shared records retain their original
digest. The inventory check matched all 274 files and 117,666 lines
exactly once across 34 groups in prerequisite order.

| Highest rung | Lead files | Lead Rust lines |
| --- | ---: | ---: |
| 0 | 11 | 3,815 |
| 1 | 0 | 0 |
| 2 | 6 | 1,960 |
| 3 | 0 | 0 |
| 4 | 0 | 0 |

Three source files are complete at rung 2. They cover control_hooks.rs,
gesture_hooks.rs and selection/fields.rs. Selection.rs and selection/canvas.rs
are partial at rung 2. Counting the full file length does not imply all its code has
moved. The lead has 17 paths and 5,775 lines across two tables. The
other 257 paths and 111,891 lines are assigned to 32 open groups, 12
ready to start. The crate-wide totals are 268 paths at rung 0 and six
at rung 2. All six cases of image_hit_selection_tests.rs are replayed.

## Checks

* All 97 shared declarations and their 646 fields passed across modules
  on three native arms and Wasm. The 40-file joined archive had 1,507
  approved and 382 residual Lean sites. In the prior 39-file overlay, 125
  Apple tool tests passed with 6 ignored and 13 macOS library tests
  passed with 1 ignored. The filters cover selection and Swift hooks.
* Selection passed 358 differential vectors and four private rejections
  on each native arm and Wasm. Lean approved 340 with 249 residual in the
  library and 18,402 with 1,947 residual in the Wasm tests. Individual
  sweeps rejected 753 of 757 seeded faults across ten files. The four
  equivalent changes affect unused capacity or decimal formatting
  options, as recorded in selection/mutation-survivors.tsv. All 35 adapter
  bypasses were rejected. The generated comparison passed one million
  typed plans. The combined refresh is still in progress. The corrected
  generator also checked one million symbol lists and one million
  Canvas manifest and colour queries. A separate million generated
  link scans matched every output and 864,472 account consultations.
  The exhaustive comparison matched 4,608 valid row sets. All 52 row
  mutations failed. Twelve additional cases rejected five missed link
  changes. A sixth mutation originally stalled and was stopped. It failed
  by value on rerun. These targeted checks extend the last recorded
  combined run. The expanded sweep is still pending.
* The 240 oracle vectors passed all three native arms and Wasm. A further
  127 plan cases passed on all native arms with both borrowed and
  materialized storage. One million generated individual events and one
  million handler lists matched the untouched Rust methods.
* Lean approved 30 sites with 14 residual in the library, 950 with 59
  residual in the plan graph, and 501 with 14 residual in the Wasm test
  graph. These graphs share code.
* The checks rejected 87 of 88 automatic mutations, all 9 explicit
  mutations and all 6 adapter bypasses. The surviving mutation adds
  a third, unused word to a private two-word cursor.
* All 52 Swift hook tests and both date-picker tests passed with the
  overlay. The full default exact-macos dependent passed 128 with 77
  ignored. This includes its 13 library passes and one library ignore.
* The 21-pair repeated predicate workload measured Rust 1.301 ms and K
  1.497 ms per 920,000 calls. Median paired change was +15.00%.
  Both host allocation counters were zero. They exclude C allocations.
* The repository gate passed, including 22 budget regression tests.
  See evidence.json, integration.json and research.md for scope, commands,
  the original baseline, the additional probes and corrected failures.

The older 38-source refresh failed in both macOS overlays with
"path must be shorter than SUN_LEN" at resources_tests.rs:136. Each
had 12 passes, 1 failure and 1 ignore. With a shorter temporary path
each rerun passed 13 and ignored 1. The original failure is preserved
in research.md. Its successful selection sweep is in selection/evidence.json.

## Blockers and remaining coverage

* The Apple tool library passed 423, failed 1, ignored 43 and filtered 1.
  The pinned unmodified Rust baseline also failed with "Swift has 23066
  lines, ceiling 23000; reduce its source". The lane cannot execute the
  test that sends a termination signal to PID 1.
* The exact-session-ios library passed 44, failed 1 and ignored 38.
  Its replacement compilation test expected a captured-input recovery
  message and got a forma-unreadable OS error with a local path.
* Both pan inputs reach K. Product style refusal belongs to selection.
  The date-picker timezone case runs Swift alone. The other two test
  files depend on simulator XCTest or Swift with a live device.
* Wasm clang reports "unknown type name 'LaserArena'" for the native
  plan storage graph. The public slice variant runs on both targets.
  The lane-root BLOCKERS.md contains the reproducer and authoring notes.
* Roster parsing, worker setup and composite selection remain. The scene
  catalogue uses a documented local K mapping pending its upstream port.
  The coordinator can staff the remaining writers from GROUPS.tsv.
  No crate-wide rung 3 or independent review is claimed.
