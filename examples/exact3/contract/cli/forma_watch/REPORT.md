# Forma watch lane

Keep shipping Rust. The experimental port covers parts of three private
CLI modules in 738 K lines. There is no complete source file or rung 3
claim. The [coverage ledger](coverage.csv) uses the brief's physical
line counts. A row's size is the input size, not the amount replaced.

| Rung | Files | Rust lines | Evidence |
|---|---:|---:|---|
| 0 | 2 | 1,165 | Limits and retention tests only partly reached K |
| 1 | 3 | 845 | All resolve-batch, scrub-fold and walk-cache cases reached native K |
| 2 | 3 | 1,933 | Selected checker, scrub and walk operations compared on all three builds |
| 3–4 | 0 | 0 | No integrated replacement or external review |
| Total | 8 | 3,943 | Five test files and three partial source files |

## Scope of the comparison

* Checker event replay covers verdicts, job requests and the completed
  cache. Filesystem differential tests used the native library only.
* Scrub replay compares the changed and removed names, including requests
  to check every chain after a parse failure. It cannot establish whole
  planning or diagnostic equivalence.
* Walk replay covers slot reference spans, freshness and stamp updates.
  The retention classifier is a component of a larger key. Rust still
  renders parsed design data. The gesture, filesystem and worker harnesses
  do not bound integrated time or memory.
* The [case trace](oracle/trace.json) recorded completed K calls for
  42 of 47 assigned cases. Resolve batch had 5/5, scrub fold 2/2, walk
  cache 6/6, retention reuse 25/26 and limits 4/8. These are per-case
  observations. The Rust tests still drive the original CLI. The five
  remaining cases call library code or build paths outside the group.

## Checks

* [Evidence](evidence.json) records the compiler, Rust reference, commands,
  counts and hashes. Lean approved 662 of 1,049 native sites with 387
  residual. The Wasm test build had 1,373 approved and 427 residual.
* All 35 tests passed under native O3, ASan/UBSan, Pilot and wasm32.
  Rust supplied nine scanner and 41 retention vectors, 160 checker
  events, 320 freshness and 18 slot histories. Native probes matched
  13 filesystem snapshots and one million each of row values, retention
  values and metadata stamps. All 30 individual binding bypasses were
  detected by the native probe.
* Of 240 seeded changes, 238 were refused below the timeout. One
  retention mutation made no progress and stopped after 304 seconds.
  The one [equivalent mutation](mutation-survivors.tsv) compares
  unequal bytes with a non-strict inequality. All six sweep hashes
  matched on the final check.
* Both focused suites passed 56 tests, comprising all 47 assigned cases
  and nine private cases. Stock Rust and the adapter each passed 2,274
  Contract tests, failed the same 118 and ignored two. Both passed all
  19 exact-agent-mcp tests. The full Cargo commands both exited 101.
  See [test names and failure excerpts](oracle/suites.json).
* The combined npm gate exceeded its budget on three completed attempts.
  Its four commands passed separately, including seven budget categories,
  22/22 cap tests, issue format and 2,371 references across 337 LLP docs.
  The timed gate remains red.
* The [scanner triples](oracle/bench.tsv) show a paired median K/Rust
  time ratio of 1.355 and range 0.258–2.918 with 512 bytes of caller
  backing per arm. The measurement cannot establish parity.
  See [research](research.md) for memory costs and open review seats.

## Blockers and earlier failures

The server and params groups have only assignment ledgers in this
checkout. Checker needs a shared owner for worker payloads, path
interning, dispatch and compilation. Walk needs the actual graph, design
facts, serialized retention and params and slot lifetimes. Scrub needs
the pinned snapshots, synthetic planner, complete folds, row and slot
checks, compilation and reply assembly. The dependent links the library,
so cannot drive these private binary modules. See [handoff](NOTES.md)
and [blockers](BLOCKERS.md).

The [initial trials](oracle/initial-evidence.json) include the debug
stack overflow, a host stall and an interrupted optimized control.
Its initial count of 117 Contract failures missed the libtest suffix
`- should panic`. The new parser reconciles each test binary with its
printed totals. The first expanded adapter build left an orphan doc
comment. The first separate trace lacked EXACT_ROOT and saw a broken
pipe. Both were fixed before the successful runs. The check stages were
run separately, with ./check.sh collect assembling the current evidence.
