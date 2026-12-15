# Apple tool lead handoff

The crate remains incomplete. The lead owns controls. The interface,
frozen types and writer manifest are in examples/exact3/apple/tool on
branch lane/apple-tool-lead. The 97 shared records retain their original
digest. The inventory check matched all 274 files and 117,666 lines
exactly once across 34 groups in prerequisite order.

| Highest rung | Lead files | Lead Rust lines |
| --- | ---: | ---: |
| 0 | 4 | 1,010 |
| 1 | 0 | 0 |
| 2 | 2 | 130 |
| 3 | 0 | 0 |
| 4 | 0 | 0 |

The two completed source files are control_hooks.rs and gesture_hooks.rs.
The four test rows have no full K replay claim. Under the one-writer
rule the other 268 paths, totaling 116,526 lines, belong to 33 open
groups. Ten can start now. This lane has no evidence for those paths.
The lead's coverage.csv lists only its six rows.

## Checks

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
* The coordinator can staff the remaining writers from GROUPS.tsv.
  No crate-wide rung 3 or independent review is claimed.
