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
replayed integration files (1,023 lines). The implementation is 2,569
K lines. The 5,570 lines of test and adapter code and all vendor files
are excluded.

## Final independent review

The macOS arm64 reviewer confirmed all 14 rung 3 rows. The coordinator
closed the audit rounds. The final review found two gaps.

* The check failed on macOS with Thin LTO and Python 3.9.6. It now
  disables release LTO before building Rust libraries and hashes
  vectors in chunks with hashlib.sha256.
* Changing the exclusive crossing bound to include the column end
  survived the old tests. Rust and K now exercise box tops at 219,
  220 and 221 with end 220. Only the first is refused. The new seed
  causes a test failure at equality.

The earlier crossing-order and absent-width fixes and the first-line
regression remain covered. [AUDIT-RESPONSE.md](AUDIT-RESPONSE.md)
maps the findings from both rounds to their tests.

## Verification

I ran the full command from a clean Git archive of this crate and the
base checker and snapshots at 2cde915c2 on Linux x86-64 with Laser 9d7587d8
and rustc 1.100.1. The native archive and bindings also built with RUST_TREE unset. Hashing the files before and after each
command confirmed that the checkout remained unchanged. macOS arm64 was
unavailable.

* Lean approved 1,122 sites and retained 583 checks, unchanged from
  update 3. The Wasm build passed admission, count, gap and pushed
  crossing checks in Node. All 15 vendored base files matched 006.
* Each K build passed 290 tests. These cover 339,480 gap evaluations
  across 111 groups, 206 admission steps in a single test, 82 bounded frames,
  41 private tests and 55 refusal cases. All 55 cases detected diagnostic
  substitutions across 65 sites. All 25 separate seeds caused test failures.
* The stock and native factories matched across 10,193 observed frames
  and 182,026 steps from 20 original cases and ten supplemental cases.
  The SHA-256 of both normalized streams was
  e004f4cf0ca323e92e6a02cb12c996c3ec6f65d78f348d9804bd5c062151ecab.
* The private Rust continuation codec and K agreed on 1,048,576 valid
  and 1,048,576 malformed inputs. The floor comparison matched libm
  0.2.16 and the Linux platform on 20,472 bit-exact results and eight
  NaNs compared by class.
* The native probe entered all 154 local functions and methods. All six
  adapter bypasses failed, including cancellation cleanup.
  The ordinary archive passed all 22 original columns tests including
  five hourly cases, and 181 default exact-layout-block tests with four
  ignored. Two extra hourly cases produced one pass and one identical
  failure on both builds, detailed below.
* Across all 16 implementation files, kmutate recorded 603 nonzero
  exits and five equivalent edits in 608 trials, with no timeouts.
  These exits include compile failures. All five edits were replayed
  against the final vectors. The survivor table explains
  all five and two additional edits from the independent reviews.

The repository check passed all 22 budget regressions, issue formatting
and reference validation. I compared the verified archive with the final
solver, vectors and check sources byte for byte. All 14 coverage rows
match the reference paths and newline counts.

## Measurement

Seven release pairs, 40,000 frames per process, 64 children and one
credit per poll. Median elapsed time was 173.37 ms in K and 71.24 ms in
Rust. The median of the seven K-to-Rust time ratios was 1.88. Median process peak RSS
was 2,304 KiB for both implementations. These numbers include the
bridge and cover only intrinsic admission. See oracle/bench.json.

## Scope and limits

Local arenas now work on Wasm. The full persistent owner remains native
because the compiler rejects --target=wasm32 together with --owner.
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
native archive. Shipping parity remains unverified.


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
