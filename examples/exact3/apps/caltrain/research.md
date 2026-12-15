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

[Evidence](evidence.json) records compiler `335a4d4504eec71fe52b2eec6c4cfcbad0c7b039` and `rustc 1.100.1 (20ddd0171 2026-11-25)`. All 94 replay cases passed under native optimization, sanitizers, Pilot and Wasm. The original suite and adapter each passed 10 tests. The application build approved 97 of 148 Lean sites and retained 51 runtime checks. The integration approved 490/694 sites.

The full check rejected 6 skipped entries, one selective Rust substitution and 27 deliberate K faults. The [audit response](AUDIT-RESPONSE.md) explains how the checks distinguish a correct answer from a completed K invocation on the observed paths. [Additional mutations](oracle/kmutate.tsv) use the default sample of up to 40 faults per implementation file. The sample establishes no guarantee about untested changes. No real downstream suite exists for rung 3.

## Paired measurements

[Raw samples](oracle/baseline.txt) include the benchmark run and two repeats of the same binary. Each run excluded a warmup pair and alternated the order of 13 measured pairs. The app uses optimized Rust and release K with Lean, Clang O3 and disabled FP contraction. Shared dependencies retain their Cargo test profile. An equality assertion precedes timing. The separate allocator run counts requested heap bytes including growth. Stack space and peak resident memory are unmeasured.

| Workload | Rust ns/call | K ns/call | Paired change | Median interval | Control noise | Rust calls / bytes | K calls / bytes |
|---|---:|---:|---:|---:|---:|---:|---:|
| measure | 219.4 | 274.0 | +24.3% | +15.0% to +29.1% | 14.1% | 1 / 336 | 0 / 0 |
| boot | 82,395,792.0 | 88,724,250.0 | +10.2% | -6.3% to +21.4% | 28.0% | 66,582 / 9,917,193 | 66,171 / 9,905,943 |

Times are marginal medians. Change is the median of the 39 within-pair percentage changes, with negative values favoring K. The interval uses the 13th and 27th ordered changes, about 97.6% coverage for independent continuous samples. Control noise is the median absolute percentage difference between the Rust timing and its repeat. Shared-machine contention and correlated samples limit the interval's interpretation.

The measure workload passes one mixed Unicode paragraph through the platform trait. Rust already receives validated strings. K checks bytes while scanning for line breaks. Direct lending saves one allocation of 336 bytes. K still takes 24.3% longer at the paired median. Boot includes plan decoding, engine creation, the root route, draining and presentation, with a URL observation after boot. Both timed arms use the same Rust data service to isolate the app change. The integrated correctness suites additionally replace that service with K. Boot took 10.2% longer at the paired median. The interval crosses zero and the Rust control varied by 28.0%. Keep Rust pending a separate profile of decoding and scalar iteration.

The old before.txt records an earlier development experiment. Its samples are excluded from this comparison.
