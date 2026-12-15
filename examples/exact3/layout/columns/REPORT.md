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
| 3 | 14 | 5,312 |
| 4 | 0 | 0 |

Rung 3 includes 11 complete source files (4,289 lines) and three
replayed integration files (1,023 lines). The implementation is 2,563
K lines. The 4,989 lines of scaffolding and all vendor files are excluded.

## Audit steps

1. Laser 378c10b8 and rustc 1.100.1 ran the full check. Joining the graph lifetime definitions fixed LSR0102. The new extreme percentage test exposed a lost carry, now fixed. Lean approved 1,122 sites and retained 583 checks.
2. The full command ran in a git archive of 36df42756 on Linux x86-64. The file names and contents hashed identically before and after the check. macOS arm64 was unavailable.
3. The native archive and bindings built again with RUST_TREE unset. This left the checkout digest unchanged too.
4. The native probe entered all 154 local functions and methods. The ordinary K archive passed all 22 original column tests including five hourly tests and 181 default exact-layout-block tests with four ignored. Two extra hourly cases produced one pass and one identical failure on both builds, detailed below.
5. The 14 coverage rows use wc -l and mark all three test files replayed. The gate records the compiler checkout commit and rustc version from the executed commands.
6. All 283 tests passed in each of the three K builds, including 111 groups covering 339,480 gap evaluations, 206 admission steps, 79 frame cases, 37 private tests and 55 refusal cases. The native host probe checks panic mapping and loan limits. All 55 refusal cases detected the substituted diagnostics at 65 sites.
7. All 21 separately seeded programs failed a three-arm test. Across 16 implementation files kmutate recorded 524 initial refusals, 84 survivors and no timeouts. Replaying all survivors against added tests rejected 79. The other five are documented in mutation-survivors.tsv.

The stock and native factories matched across 10,190 observed frames
and 181,998 steps from 20 original cases and eight supplemental cases.
SHA-256 of both normalized streams was
4260ad91e98582986e6a41cbe360c802c3d409852e7cb998f594d831b314aa7a.
The portable Wasm subset passed admission, track count and gap checks
in Node. All 20,472 binary64 floor results matched libm 0.2.16 and
the Linux platform operation. The repository checks passed, including
all 22 budget regressions, issue formatting and reference validation.

## Measurement

Seven release pairs, 40,000 frames per process, 64 children and one
credit per poll. Median elapsed time was 114.01 ms in K and 113.21 ms in
Rust. The median of the seven K-to-Rust time ratios was 1.12. Median process peak RSS
was 2,560 KiB for both implementations. These numbers include the
bridge and cover only intrinsic admission. See oracle/bench.json.

## Scope and limits

The complete owner cannot target Wasm on this pin. The compiler rejects
an owner with --target, and the standalone arena runtime lacks LaserArena.
See BLOCKERS.md for reproductions and resolved authoring friction.
No source row is blocked on native. The bridge still talks to the
reference graph, block metrics, line and positioning services. The
K code now uses the block producer's used-size calculation. Integrated use of the
other lanes' complete K solvers remains future work. The native trace
covers larger cases than Pilot, which uses bounded frames. Allocator
exhaustion was not injected.

The study records failed attempts and fixes, including the gap errors,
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
