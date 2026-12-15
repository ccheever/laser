# Monitor requests and history

**Type:** Research
**Status:** Draft
**Systems:** Exact3, Language, Interop
**Author:** Codex
**Date:** 2026-12-15

## Correctness and ownership

The original Unix interface test and six monitor tests use real sockets and files. A supplemental in-memory harness substitutes the two OS endpoints and the answer sink in both scratch trees. It compares the Rust parsing and state transitions with the K-backed adapter. The recorded cases include UTF-8 errors, malformed responses, cancellation, a missing socket, read failures, partial lines and all Unicode whitespace classifications. Original and adapted build failures match on invalid Contract, missing OUT_DIR and a failed write. CLI comparisons include a failed frame write.

K owns file order and fallback, field layout, ring state and graph publication. A 243-word ring holds two readings per slot and three state words. Dirty bits permit independent redraws. The host supplies storage and holds Unix, thread and display objects. K issues requests through panel_build, panel_main, panel_post and panel_host. Snapshot 006 supplies text, numeric parsing and digits. The local panel_rounded implements fixed precision zero with ties to even. The Linux and Contract reference units are vendored, while their live platform APIs still come from Rust.

The original join needed import lines removed and public records made local in scratch. A skipped panel_config changed the key table without changing the plan. The control now observes both. The [two remaining mutations](mutation-survivors.tsv) are equivalent by integer narrowing and saturating conversion. No live Wayland loop ran. The CLI frame comparison reads the live root. A Linux host with changing proc readings could produce a different image between invocations. The separate paired frame workload uses a static fixture.

[Evidence](evidence.json) records compiler `91ed8193ec878057442a32463ff2c33e4a7b57be` and `rustc 1.100.1 (20ddd0171 2026-11-25)`. All 71 replay cases passed under native optimization, sanitizers, Pilot and Wasm. The original suite and adapter each passed 7 tests. The check rejected 20 skipped adapter entries and 39 deliberate K faults. [Additional mutations](oracle/kmutate.tsv) use the default sample of up to 40 faults per implementation file. The sample establishes no guarantee about untested changes. No real downstream suite exists for rung 3.

## Paired measurements

[Raw samples](oracle/baseline.txt) include the benchmark run and two repeats of the same binary. Each run excluded a warmup pair and alternated the order of 13 measured pairs. The app uses optimized Rust and release K with Lean, Clang O3 and disabled FP contraction. Shared dependencies retain their Cargo test profile. An equality assertion precedes timing. The separate allocator run counts requested heap bytes including growth. Stack space and peak resident memory are unmeasured.

| Workload | Rust ns/call | K ns/call | Paired change | Median interval | Control noise | Rust calls / bytes | K calls / bytes |
|---|---:|---:|---:|---:|---:|---:|---:|
| encoded | 7,625.6 | 536.0 | -93.1% | -94.2% to -92.5% | 13.5% | 423 / 2,200 | 1 / 960 |
| direct | 487.2 | 534.6 | +10.0% | +9.0% to +10.4% | 1.3% | 1 / 960 | 1 / 960 |
| frame | 11,808,875.0 | 10,514,250.0 | -2.1% | -19.5% to +11.6% | 16.8% | 10,082 / 1,799,034 | 10,080 / 1,802,486 |

Times are marginal medians. Change is the median of the 39 within-pair percentage changes, with negative values favoring K. The interval uses the 13th and 27th ordered changes, about 97.6% coverage for independent continuous samples. Control noise is the median absolute percentage difference between the Rust timing and its repeat. Shared-machine contention and correlated samples limit the interval's interpretation.

Encoded compares returning a String with the shipping per-byte formatting implementation. Direct uses a Rust byte loop with the same output capacity and UTF-8 checks. K beats the shipping encoder but trails the direct loop. Frame includes plan decode, fixture reads, application boot, rendering and PPM serialization through the same Linux host. The full pixel buffers must match before timing. The paired frame interval crosses zero. Retain Rust. A future profile should separate frame construction, file reads and graph allocation.

The old before.txt records an earlier development experiment. Its samples are excluded from this comparison.
