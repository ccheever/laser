# Grid sizing results

| Highest rung | Rust files | Lines by wc -l | Status |
|---|---:|---:|---|
| 3 | 1 | 1,015 | sizing.rs partial |
| 3 | 1 | 57 | fractional_tracks.rs replayed |

The fourth audit refuted the port, and the coordinator recorded
`sizing.rs` as partial. It stays partial: K does every sizing operation
at rung 3, and [coverage.csv](coverage.csv) names what remains. The
assigned test file is replayed at rung 3. Of 1,072 assigned lines,
57 are complete or replayed and 1,015 are partial.

[The audit response](AUDIT-RESPONSE.md) answers F1 to F6 and the change
of method. It also keeps the answers to the seam round, the third audit
(G1', G7, G8) and G1 to G6. [The evidence](evidence.json) comes from an
unmodified `./check.sh` run from a fresh clone of the branch at
`cdac6207b9` on Linux x86-64. That run exited 0 and left the clone
unchanged. It used compiler 3214567e (Update 7), Rust fa6a2bcc and
rustc 1.100.1.

## Checks (clean run, compiler 3214567e)

* Lean: the optimized owner had 408 approvals and 159 residual checks.
  The extended layout join had 647 approvals and 195 residual checks.
* K tests: native-o3, ASan/UBSan and Pilot each passed 115 tests. They
  are 8 width vectors from both original tests, 64 axes with 3,885
  progress calls and 43 private tests. Both Wasm modules passed the 64
  axes in Node.
* Owner: 96 lifecycle rounds, 64 reference traces and 25 exported sweep
  cases passed. So did the readable-state tests and the allocation
  refusal tests. All ran against the generated K session with no Rust
  sizing present.
* Edge vectors: 108 rows matched Rust in each of the four settings of
  debug assertions and overflow checks, set independently. The R9
  controls failed for all ten adapter entries:
  * a call mask records which K entries completed;
  * an altered K owner changes every answer the adapter returns;
  * the finalizer bypass and the discarded result are refused.
* Sweep: 1,000,000 generated finalizer inputs and 1,000,000 generated
  axes agreed with Rust in all four settings. After every call,
  including a caught panic or a refusal, the sweep compares the
  caller's rows, the axis fields and every query.
  * With overflow checks, 563,327 finalizer overflow panics matched by
    operation, and 859,931 axes completed.
  * Without them there were no finalizer panics, and 881,426 axes
    completed.
* Mutation: all 112 seeded mutations failed their named K test on all
  three arms. kmutate tried every fault in the six files, 1,926 in all,
  and 1,850 were refused. One fault timed out. Of the 75 survivors:
  * 9 are now refused by new or extended tests.
  * 66 have a same-program reason in
    [mutation-survivors.tsv](mutation-survivors.tsv).

  [kmutate-runs.tsv](oracle/kmutate-runs.tsv) records the hashes each
  run used.
* Integration: the place group's overlay and cells owner were applied
  once, and sizing's adapter was copied over. Grid passed 65 tests,
  including the ignored ones. Block passed 181 with 4 ignored. The test
  sources were unchanged.
* Coverage seam (R9): the grid suite failed when the adapter skipped the
  lookup (2 tests), replaced the answer (3 tests) or read the next
  line (1 test).

## Measurements and limits

Eleven paired rounds of 2,000 jobs, with sizing and placement both in K,
measured K at a median +47.18% (p25 +5.76%, p75 +61.30%) against stock
Rust. The repeated Rust control measured −6.06% (−11.96%, +13.16%). K is
slower on this workload ([bench.csv](oracle/bench.csv)). Each overflow
the adapter meets in a build without overflow checks costs one stop and
one resume. This workload has none.

K owns every sizing.rs operation, and the placement owner answers
coverage. Rust supplies style and track resolution from sibling modules.
The place group's adapters supply repeat. These are the remaining limits
of the partial row:

* A reversed contribution span is refused at the contribution. Rust
  files it and panics some calls later. The grid never sends one.
* Panics other than integer overflow carry the adapter's message, not
  Rust's. The sweep compares only that such a panic happened.
* The adapter's AxisSizing has no `tracks` or `gap` field. K queries
  answer for them.
* The native arena accepts up to 2,147,483,646 tracks with a prefix
  row. Rust's usize can describe larger axes.
* The place group's `covered_line` returns `Option<i64>`, so the adapter
  re-encodes the cells owner's reply code. NOTES.md asks for the raw
  reply.
* macOS arm64 was unavailable.

## Supplemental failure

The extra ignored block run gave the same failure on the reference and
on the overlay. The tree dumps are identical
(`02dd653b6d47f69036308b46e6ecb43d84a9a0cbff1f68cd2c48bf314460cead`).

```text
test bounded_runs_and_cancelled_restart ... ok
test insertion_reuse_without_origin_and_incremental_equals_fresh ... FAILED
assertion `left == right` failed: uncached seed 1
```

## Blockers

There is no hard blocker. The lead must make these changes to its own
checks and install (see NOTES.md):

* drop the `check_products(0, cfg!(debug_assertions))` assertion from
  the grid check;
* drop `('sizing', sizing)` from `seams.install`.

The layout crates allow no process state. The adapter therefore learns
again, on each axis, that a build wraps.
