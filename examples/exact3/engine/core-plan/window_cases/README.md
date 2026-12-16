# Window and eager-list test interface

This group owns six private Rust test modules. They export no public Rust
items. The reference owns each fixture, the original test driver and all
assertions. The table maps the production interfaces and their intended owners.

| Rust test module and entry | K counterpart used for replay | Owner and lifetime |
|---|---|---|
| revealed_tests, SizeIndex::window_led and Session::report_window | cp_window_cases_replay calls CpSizeIndex operations 33 and 34 | K owns index nodes and segment storage. Copy the ordered ranges before the next query. The windows group owns feedback, mounted rows and rollback. |
| work_tests, Session::action, report_window and list inspection | CpSession, CpSizeIndex and cp_lists_query | Session commits or abandons a turn. Index owns the journal and charges logical reads. Rust observes work and host allocations. |
| ordered_turns_tests, action_with and row changes | CpSession and CpSizeIndex | Session holds a candidate through cancellation. Rows and windows own ordering, limits and retired mounts. |
| page_tests, delivery and pagination | CpSession, cp_lists_query and CpSizeIndex | Data owns tickets and answer commitment. Windows owns follow-up publication. |
| streaming_tests, append, dirty renders and scroll follow | CpSession and CpSizeIndex | Session owns the live graph. Index owns measurements and anchors. Rust checks rendered rows and invalidations. |
| hello/eager_lists, admit and admit_linked | cp_lists_query operation 9 and cp_lists_inspect | The lists group owns ordered reason and site decisions. The oracle lends plan facts for one call and retains the original admission assertions. |

## Scope of the evidence

At this revision K owns the ordered list inspection and the geometry
calculation. The driver restores the physical leaves and passes positions
to the index. K allocates the tree, rebuilds summaries, answers the query
and retains the segments until the next request. The native run also
uses the actual keys and the K session, timer, live and regions libraries.
Rust still supplies compiler and provider facts, host and graph loans,
mounted window feedback, rendering, row work and page state. See
[coverage.csv](coverage.csv) for the claim per file.

All six test sources stay byte-identical in both disposable workspaces.
The reference observer records calls around the existing bodies. The
adapter copy replaces selected bodies with the implementing groups'
bindings. The fixtures and assertions in Rust drive both. This group
provides no alternate implementation or dependency snapshot.

## Reproduction

Set RUST_TREE to the pinned workspace and set LASER, LASER_LEAN_CHECK,
LASER_CACHE_DIR and CARGO_TARGET_DIR. Use the pinned rustc, Cargo's
offline registry and Node. For trees without Git metadata also supply
EXACT3_PIN and LASER_COMMIT or the shared compiler pin file.

* `./check.sh` harvests and byte-compares the three committed vectors,
  verifies and tests the K replays, checks the seeded faults, builds the
  native libraries and runs the original and adapted suites. It writes
  [evidence.json](evidence.json) and returns nonzero on any unexpected
  failure, including the unresolved stock census. The original test
  results stay in the report even when both census tables agree.
* `./check.sh portable` reruns the two K suites, wasm32 and source
  mutations from the committed vectors. Its report is portable.json
  in the build directory. It leaves the integration evidence alone.
* `./check.sh --record` refreshes the vectors from the Rust oracle and
  runs the same checks. Review the changed inputs before committing.
* `./check.sh bench` measures 36,000 compact queries per arm for seven
  alternating pairs and writes [baseline.json](baseline.json).

In the logs, BUILD is CARGO_TARGET_DIR/window_cases and PORT is the
parent core-plan directory. The AppKit Rust configuration uses the
lead's cfg wrapper on Linux. It exercises admission rules without a
native macOS host. The zlib streams contain per-test JSON in cases.z,
length-prefixed binary facts and replies in plans.z, and the original
gap queries as JSON in compact.z.

Local scaffolding totals 1,014 lines of harness (706 Python, 242 Rust
and 66 K), 116 lines of adapter (86 Python and 30 Rust) and four shell
lines. These totals exclude generated code, vectors and the reused
parent and sibling harnesses. No scaffolding is counted as ported.
