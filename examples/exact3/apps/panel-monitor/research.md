# Monitor requests and history

**Type:** Research
**Status:** Draft
**Systems:** Exact3, Language, Interop
**Author:** Codex
**Date:** 2026-12-15

## Correctness and ownership

The original Unix interface test and six monitor tests use real sockets and files. A supplemental in-memory harness substitutes the two OS endpoints and the answer sink in both scratch trees. It compares the Rust parsing and state transitions with the K-backed adapter. The recorded cases include UTF-8 errors, malformed responses, cancellation, a missing socket, read failures, partial lines and all Unicode whitespace classifications. Original and adapted build failures match on invalid Contract, missing OUT_DIR and a failed write. CLI comparisons include a failed frame write.

K owns file order and fallback, field layout, ring state and graph publication. A 243-word ring holds two readings per slot and three state words. Dirty bits permit independent redraws. The host supplies storage and holds Unix, thread and display objects. K issues requests through panel_build, panel_main, panel_post and panel_host. Snapshot 007 supplies text, numeric parsing and digits. The local panel_rounded implements fixed precision zero with ties to even. The Linux and Contract reference units are vendored, while their live platform APIs still come from Rust.

The original join needed import lines removed and public records made local in scratch. A skipped panel_config changed the key table without changing the plan. The control now observes both. The [two remaining mutations](mutation-survivors.tsv) are equivalent by integer narrowing and saturating conversion. No live Wayland loop ran. The CLI comparison uses a stable machine fixture for pixel equality and additionally runs against the live root. On Linux, live readings can change between processes. The paired frame workload also uses a static fixture.

[Evidence](evidence.json) records compiler `3214567e49a7c269f30b969994aa3e2fde1541a2` and `rustc 1.100.1 (20ddd0171 2026-11-25)`. All 86 replay cases passed under native optimization, sanitizers, Pilot and Wasm. The original suite and adapter each passed 7 tests. The application build approved 426 of 738 Lean sites and retained 312 runtime checks.

The float probe changes load, total memory, available memory, uptime and heat one at a time. It also crosses eight values for the two history inputs and checks the recorded bits and both graphs against the Rust history. Both signs of zero, both infinities, NaN and both signs of the least subnormal are included.

The full check rejected 20 skipped entries, one selective Rust substitution and 45 deliberate K faults. The [audit response](AUDIT-RESPONSE.md) describes the delegation controls. The compiler must report a complete entry with exactly the declared test names for both the clean replay and every fault. A failed build or missing test cannot count as detecting a fault.

The [kmutate sample](oracle/kmutate.tsv) is retained from compiler `335a4d4504eec71fe52b2eec6c4cfcbad0c7b039`. The sample rejected 40 changes each to build.lsrk, main.lsrk and flipper.lsrk and 38 of 40 to lib.lsrk. Both surviving changes are [equivalent](mutation-survivors.tsv). The implementation, vectors and K tests replayed by that command are unchanged. No real downstream suite exists for rung 3.

## Paired measurements

[Raw samples](oracle/baseline.txt) include the benchmark run and two repeats of the same binary. Each run excluded a warmup pair and alternated the order of 13 measured pairs. The app uses optimized Rust and release K with Lean, Clang O3 and disabled FP contraction. Shared dependencies retain their Cargo test profile. An equality assertion precedes timing. The separate allocator run counts requested heap bytes including growth. Stack space and peak resident memory are unmeasured.

| Workload | Rust ns/call | K ns/call | Paired change | Median interval | Control noise | Rust calls / bytes | K calls / bytes |
|---|---:|---:|---:|---:|---:|---:|---:|
| encoded | 7,611.2 | 536.5 | -93.3% | -94.3% to -92.5% | 18.8% | 423 / 2,200 | 1 / 960 |
| direct | 485.6 | 535.7 | +10.0% | +7.7% to +10.5% | 1.3% | 1 / 960 | 1 / 960 |
| frame | 9,980,417.0 | 10,313,125.0 | +2.1% | -6.9% to +12.7% | 16.5% | 10,082 / 1,799,034 | 10,080 / 1,802,486 |

Times are marginal medians. Change is the median of the 39 within-pair percentage changes, with negative values favoring K. The interval uses the 13th and 27th ordered changes, about 97.6% coverage for independent continuous samples. Control noise is the median absolute percentage difference between the Rust timing and its repeat. Shared-machine contention and correlated samples limit the interval's interpretation.

Encoded compares returning a String with the shipping per-byte formatting implementation. Direct uses a Rust byte loop with the same output capacity and UTF-8 checks. K cuts median time by 93.3% against the shipping encoder. With matched allocation and validation, K takes 10.0% longer than the direct Rust loop. Frame includes plan decode, fixture reads, application boot, rendering and PPM serialization through the same Linux host. The full pixel buffers must match before timing. The frame interval spans zero and K requests 3,452 more bytes per call. Retain Rust. A future profile should separate frame construction, file reads and graph allocation.

The old before.txt records an earlier development experiment. Its samples are excluded from this comparison.
