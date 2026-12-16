# Window cases audit

One of six files has whole-file replay credit. The unmodified crate
suite still fails its pinned census. The full check exits 1 and
reports the same failure for stock and K. The group is under
examples/exact3/engine/core-plan/window_cases.

| Highest rung | Status | Files | Physical Rust lines |
|---|---|---:|---:|
| 2 | replayed | 1 | 510 |
| 2 | partial | 5 | 3,946 |
| 0, 1, 3 or 4 | none | 0 | 0 |

## Seven audit steps

1. **Compiler** — The refreshed lane used K 3214567e from K_PIN and Update 7, Exact3 fa6a2bcc and rustc 1.100.1. All 178 replays passed in optimized native, sanitizer, Pilot and wasm32. Lean approved 801 plan sites with 600 residual and 443 window sites with 628 residual.
2. **Clean checkout** — The full command ran in an archive of 45e7b2b4f6. All 63,250 regular files had identical hashes before and after the checks. Linux x86-64 was available. macOS arm64 was untested.
3. **Standalone build** — All six native libraries built with RUST_TREE and EXACT3_BASE unset and a fresh cache. All 29 shared base files checked matched snapshot 007.
4. **Runtime calls** — All 91 distinct assigned cases passed through the adapter. The 79 default and 27 AppKit configuration passes overlap by 15. All 3,895 events matched. The three runtime bypasses failed as intended.
5. **Rows** — The parent ledger verified all 115 paths. The six assigned rows match wc line counts and total 4,456. Only eager_lists.rs has all its case inputs replayed. The five partial file lengths add no whole-file credit.
6. **Refusals and limits** — The corpus has 2,835 ordered replies across 162 distinct plans and 9,967 window queries with 3,143 distinct input and reply pairs. The 116 added probes include 32 InvalidGeometry refusals. The largest index holds 1,001,000 rows.
7. **Mutations** — All ten seeded production faults were detected. The extra kmutate sweep on the test driver detected 35 of 40 sampled changes after adding an overflow case. The five remaining survivors have individual reasons in mutation-survivors.tsv. No timeout occurred.

## Integration and blockers

Both runs returned the same 489 test outcomes. Each had 457
exact-core-plan passes and one failure. Its real dependent
exact-core-cost passed 25 with six ignored. Both census tables
recorded 83 apps and 103 plans. The reference expects 81 and 101.
See BLOCKERS.md for the panic and the remaining work on mounted
windows, row publication and page delivery.

Seven alternating pairs of 36,000 compact queries matched. The
median K/Rust query time ratio was 1.82 and peak process RSS was
1,536 KiB on both arms. These shared-host measurements include
the native boundary.

The checked-in evidence.json is the direct output of the full
archive run. The separate standalone build and benchmark have their
own reports. The supplementary sweep uses the same K driver and
vectors with further negative tests of the comparator.
