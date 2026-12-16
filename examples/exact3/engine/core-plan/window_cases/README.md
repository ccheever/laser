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
offline registry and Node. Supply EXACT3_PIN and K_PIN when the trees
have no Git metadata. The current toolchain also exports LASER_PIN.

BUILD in the logs means `$CARGO_TARGET_DIR/window_cases`. PORT is the
parent core-plan directory. The checked-in reports are snapshots.
Fresh reports go to BUILD. The lead also receives a report in its
disposable copy when it removes the previous one before running.

* `./check.sh` builds the native libraries, harvests and byte-compares
  three reference vectors, verifies and tests the K replays, checks
  seeded faults and runs the original and adapted suites. Cargo uses
  isolated target directories for the three builds. See
  `$BUILD/evidence.json` and the [recorded result](evidence.json).
  A stock failure makes the command fail even if K matches it.
* `./check.sh build` builds all six native libraries with RUST_TREE
  unset and writes `$BUILD/build.json`. This still uses rustc to compile
  the generated regions bindings.
* `./check.sh portable` reruns both K suites, wasm32 and source
  mutations with RUST_TREE unset, using the committed vectors.
  Its report is `$BUILD/portable.json`.
* `./check.sh --record` saves candidate vectors in BUILD and checks
  them against the committed versions. A difference fails the check.
* `./check.sh bench` measures 36,000 compact queries per arm for seven
  alternating pairs. It writes `$BUILD/timing/baseline.json`.
  See [the recorded samples](baseline.json).

The AppKit configuration uses the lead's cfg wrapper on Linux. It
exercises admission rules without a native macOS host. The zlib streams
contain per-test JSON in cases.z, length-prefixed binary facts and
replies in plans.z, and the original gap queries as JSON in compact.z.

## Numeric boundaries and faults

The window API refuses non-finite offsets and viewports as
InvalidGeometry. A NaN input therefore requires that refusal and has
no numeric result. No successful window returns a NaN. Compare a NaN
result by class if a provider can produce one. The valid offsets,
including signed zero, and every band and segment compare bit for bit.
The probe checks row positions and range endpoints before packing them.
The test driver checks the segment count before narrowing. The fixture
format is private test data. This group implements no production parser.

The full check perturbs the production implementations in scratch and
bypasses three runtime calls independently. An additional sweep tests
the comparator itself. From the parent core-plan directory run

```sh
kmutate window_cases/oracle/replay.lsrk --root . \
  --run 'python3 -B window_cases/oracle/fault_check.py' \
  --out "$CARGO_TARGET_DIR/window-cases-mutations.tsv"
```

The sweep joins each temporary copy with the real index, exercises
committed requests with capacity up to 1,024 and checks the exact
field and ordinal for intentionally damaged replies. It also checks
allocation refusal above the largest representable complete tree and
rejects a damaged snapshot whose two finite heights overflow the root.

Local scaffolding totals 1,153 lines of harness (825 Python, 261 Rust
and 67 K), 116 lines of adapter (86 Python and 30 Rust) and five shell
lines. These totals exclude generated code, vectors and the reused
parent and sibling harnesses. No scaffolding is counted as ported.
