# Grid sizing results

| Highest rung | Rust files | Lines by wc -l | Status |
|---|---:|---:|---|
| 3 | 1 | 1,015 | sizing.rs complete |
| 3 | 1 | 57 | fractional_tracks.rs replayed |

Both assigned files reached native rung 3, totaling 1,072 lines.
No file has a different highest rung. The assignment's two larger
counts each included one extra line. A new independent review is pending.

[The audit response](AUDIT-RESPONSE.md) addresses G1 through G6.
[The evidence](evidence.json) records the commands, pins, source hashes
and results from an unmodified check in a clean Git archive on Linux
x86-64. The run left the sizing directory unchanged. The archive also
built the K owner with RUST_TREE, LANE_ROOT and EXACT3_PIN unset.

## Checks

* The optimized owner had 380 Lean approvals and 153 residual checks.
  The extended layout join had 624 approvals and 191 residual checks.
* Native optimization, ASan/UBSan and Pilot each passed 89 tests.
  They cover eight width vectors from both original tests, 64 axes
  with 3,885 progress calls and 17 private state and boundary tests.
  Both arena and fixed-array Wasm modules passed the 64 axes in Node.
* The generated owner completed 96 lifecycle rounds, invalid input and
  allocation refusal probes and 64 reference traces. The Rust adapter
  matched the same traces, plus 87 edge output rows per build profile.
  The call checks detected a stock Rust fallback for all ten operations
  and a separate bypass of just the finalizer.
* All 76 targeted mutations failed the expected K test. In the separate
  240-fault sample, 230 were rejected immediately and eight after adding
  tests. Two were [equivalent](mutation-survivors.tsv).
* Grid passed 65 tests including the ignored cases. The default block
  suite passed 181 with 4 ignored. The test sources were unchanged.
* The lead's staged tests passed 104 replay cases and 96 owner rounds.
  The full grid join built 58 sources from 11 groups with 3,863 Lean
  approvals and 2,112 residual checks. The grid inventory verified all
  22 assigned Rust paths and their line counts.
  A supplemental comparison matched 2,048 traces and 132,399 calls.
  See [research.md](research.md) for reproduction and the benchmark.
* The offline repository check passed 22 cap tests, issue formatting and
  LLP validation. During the original port npm's notifier made a metadata
  request despite the offline restriction. No package was installed.
  Subsequent runs used offline mode with the notifier disabled.

## Measurements and limits

The eleven paired rounds of 2,000 jobs measured a median time change
of +17.84% for K. The repeated Rust control changed by +17.37%.
All samples reported 2,359,296 bytes peak RSS. The host variation
precludes a speed or memory advantage claim.

K owns the sizing draft and operations. Rust supplies style, repeat,
coverage and track resolution from sibling modules. The native arena
accepts up to 2,147,483,646 tracks with a prefix row or 2,147,483,647
in simple layout. Rust's usize can describe larger axes. Tests check
the construction threshold without allocating billions of tracks.
Checked overflow follows debug assertions in the adapter. Custom Rust
profiles that set overflow checks independently were not tested.
macOS arm64 was unavailable.

The parent grid mutation sample has eight obsolete sizing locations.
[NOTES.md](NOTES.md) identifies the affected files and asks the lead
to refresh those entries and the parent evidence on integration.

## Supplemental failure

The extra ignored block run produced the same failure on the reference
and the overlay.

```text
test bounded_runs_and_cancelled_restart ... ok
test insertion_reuse_without_origin_and_incremental_equals_fresh ... FAILED
assertion `left == right` failed: uncached seed 1
test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 3 filtered out
```

The left and right tree dumps match byte for byte between the builds.
The first internal discrepancy in both is the key at node 5, SpaceId(11)
versus SpaceId(0). The common digest is in the supplemental evidence.
The million-line clamp and link-map tests retain their ignored status.
