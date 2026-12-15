# layout-columns

The experimental native solver reached rung 3 on lane/layout-columns.
The shipping Exact3 tree is unchanged. The checked-in port, adapter,
vectors, line counts and evidence live under examples/exact3/layout/columns
in the Laser checkout.

| Highest rung | Rust files | Reference lines |
|---|---:|---:|
| 0 | 0 | 0 |
| 1 | 0 | 0 |
| 2 | 0 | 0 |
| 3 | 14 | 5,326 |
| 4 | 0 | 0 |

Rung 3 includes 11 complete source files (4,300 lines) and three
replayed integration files (1,026 lines). The implementation is 2,527
K lines. The 2,906 lines of scaffolding and all vendor files are excluded.

## Checks

* The full owner verifies with Lean. 1,032 sites were approved and
  480 retain checks. The build also works with no reference tree.
* 248 tests passed in all three K builds, including 339,480 gap
  evaluations, 206 admission steps and 79 bounded frame replays.
  All 21 individually seeded runs failed as required. All 55 message
  cases failed when layout refusal tags were substituted together.
* The stock and native K factories matched on 10,190 observed frames
  and 181,998 steps across 20 original cases and eight supplemental
  cases. SHA-256 of each normalized stream was
  4260ad91e98582986e6a41cbe360c802c3d409852e7cb998f594d831b314aa7a.
* The unmodified crate suite passed all 22 tests including five hourly
  cases. The unmodified dependent exact-layout-block passed 181 default
  tests. Two supplementary hourly cases produced one pass and one
  failure on both builds. The separate platform benchmark and release
  link-map test remained ignored.
* The portable Wasm subset passed admission, track count and gap
  checks in Node. Repository budgets, 22 cap regressions, issue
  format and reference checks passed.

## Measurement

Seven release pairs, 40,000 frames per process, 64 children and one
credit per poll. Median elapsed time was 48.19 ms in K and 34.58 ms in
Rust. Median paired slowdown was 1.38 times. Median process peak RSS
was 2,672 KiB and 2,748 KiB respectively. These numbers include the
bridge and cover only intrinsic admission. See oracle/bench.json.

## Scope and limits

The complete owner cannot target Wasm on this pin. The compiler rejects
an owner with --target, and the standalone arena runtime lacks LaserArena.
See BLOCKERS.md for reproductions and resolved authoring friction.
No source row is blocked on native. The bridge still talks to the
reference graph, block metrics, line and positioning services. The
corresponding K block groups have yet to land. Integrated use of the
other lanes' complete K solvers remains future work. The native trace
covers larger cases than Pilot, which uses bounded frames. Allocator
exhaustion was not injected.

The study records failed attempts and fixes, including two gap errors,
a doubled anchor offset, the escaped leading split mutation, an extra
release on parent reuse, an incorrect private test fixture, and a stale
native archive. No independent review or shipping parity is claimed.


## Existing failure in the dependent

The default suite ignores insertion_reuse_without_origin_and_incremental_equals_fresh.
Running it explicitly produced this result in both the untouched Rust
tree and the K overlay.

```
panicked at layout/block/tests/end_to_end_reuse_and_receipts.rs:146:9:
assertion `left == right` failed: uncached seed 1
test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 3 filtered out
```

The first difference in each comparison is the space key at node 5.
The assertion and both canonical trees match byte for byte between the
builds. The complete payload is in oracle/hourly-failure.xz. This extra
test stays failed. The fixture has no multicolumn container. Editing the
dependent is outside this lane.
