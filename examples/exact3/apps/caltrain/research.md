# Caltrain application boundary

**Type:** Research
**Status:** Draft
**Systems:** Exact3, Language, Interop
**Author:** Codex
**Date:** 2026-12-15

## Correctness and ownership

The three offers, Unicode columns, empty paragraphs, run boundaries and seeded IEEE inputs run against the pinned measurer. A new subnormal case exposed a negative-zero error at the minimum. The corrected K path preserves signed zeros and compares NaNs by class. Typed f32 factors make rounding explicit. An extra delivery with an empty batch is refused. K accepts cancellation and distinguishes release and debug behavior for unexpected verdicts.

The K state holds operation, request, total and batch remainder. Rust lends the engine and provider and retains the opaque plans, tokens and revisions. Contract compilation, snapshot baking, carrier and engine services still use foreign APIs. Their reference interfaces are vendored separately. The integrated differential and replacement suites use the vendored K data provider with its published libm units. The published K source constant is compared byte for byte with app.contract. Its immutable file offered no mutation sites.

The first combined build failed Lean cutpoint checks in ct_time and base_cbrt. The identical join later passed with the current toolchain. No dependency source changed to accommodate the verifier. Each loan now holds at most 64 KiB of UTF-8. K continues the calculation in three 64-bit counters. The wide-count test crosses the 32-bit limit using synthetic state. The adapter tests also exercise a split next to a four-byte character.

[Evidence](evidence.json) records compiler `3214567e49a7c269f30b969994aa3e2fde1541a2` and `rustc 1.100.1 (20ddd0171 2026-11-25)`. All 94 replay cases passed under native optimization, sanitizers, Pilot and Wasm. The original suite and adapter each passed 10 tests. The application build approved 98 of 148 Lean sites and retained 50 runtime checks. The integration approved 491/694 sites.

A separate matrix exercises both width and size with positive and negative zero, both infinities, NaN, positive and negative subnormals and an ordinary value. Each pair runs on empty, multibyte, single-character and newline-only text. The matrix checks the two K entries and the adapter independently of the random sample.

The full check rejected 6 skipped entries, one selective Rust substitution and 27 deliberate K faults. The [audit response](AUDIT-RESPONSE.md) describes the delegation controls. The compiler must report a complete entry with exactly the declared test names for both the clean replay and every fault. A failed build or missing test cannot count as detecting a fault.

The [kmutate sample](oracle/kmutate.tsv) is retained from compiler `335a4d4504eec71fe52b2eec6c4cfcbad0c7b039`. The sample rejected all 40 changes to lib.lsrk. The constant source.lsrk has no sites. The implementation, vectors and K tests replayed by that command are unchanged. No real downstream suite exists for rung 3.

## Paired measurements

[Raw samples](oracle/baseline.txt) include the benchmark run and two repeats of the same binary. Each run excluded a warmup pair and alternated the order of 13 measured pairs. The app uses optimized Rust and release K with Lean, Clang O3 and disabled FP contraction. Shared dependencies retain their Cargo test profile. An equality assertion precedes timing. The separate allocator run counts requested heap bytes including growth. Stack space and peak resident memory are unmeasured.

| Workload | Rust ns/call | K ns/call | Paired change | Median interval | Control noise | Rust calls / bytes | K calls / bytes |
|---|---:|---:|---:|---:|---:|---:|---:|
| measure | 204.4 | 273.5 | +29.6% | +18.3% to +33.6% | 2.5% | 1 / 336 | 0 / 0 |
| boot | 69,318,292.0 | 64,588,000.0 | -2.4% | -11.4% to +13.0% | 25.3% | 66,582 / 9,917,193 | 66,171 / 9,905,943 |

Times are marginal medians. Change is the median of the 39 within-pair percentage changes, with negative values favoring K. The interval uses the 13th and 27th ordered changes, about 97.6% coverage for independent continuous samples. Control noise is the median absolute percentage difference between the Rust timing and its repeat. Shared-machine contention and correlated samples limit the interval's interpretation.

The measure workload passes one mixed Unicode paragraph through the platform trait. Rust already receives validated strings. K checks bytes while scanning for line breaks. Direct lending saves one allocation of 336 bytes. K takes 29.6% longer at the paired median. Boot includes plan decoding, engine creation, the root route, draining and presentation, with a URL observation after boot. Both timed arms use the same Rust data service to isolate the app change. The integrated correctness suites additionally replace that service with K. The median boot time change was −2.4%. The interval spans both directions and the Rust control varied by 25.3%. Keep Rust pending a separate profile of decoding and scalar iteration.

The old before.txt records an earlier development experiment. Its samples are excluded from this comparison.
