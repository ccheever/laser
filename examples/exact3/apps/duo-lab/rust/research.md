# Duo Lab query generation

**Type:** Research
**Status:** Draft
**Systems:** Exact3, Language, Interop
**Author:** Codex
**Date:** 2026-12-15

## Correctness and ownership

The Rust suite checks Bun reference hashes, generated row counts, repeat generation and a changed multiplier. A scratch harness also records canonical values and draw counts for alternate sizes. The integrated build compares all ten exported requests, including metadata, activation and failures. A failed call preserves the last published output and its pointer.

The production loan is selected by query. A feed now requests 64 KiB instead of 128 KiB. The K writer owns the seed, draw count, order and publication cursor. The local duo_tag, duo_row and duo_finish functions encode the fixed plan subset into caller storage. The general plan arena writer needs a different storage interface. Base snapshot 006 supplies validation and number formatting. The combined build uses the vendored K logic ABI, its native record owner and its host adapter. The separate seam files are reference interfaces.

An early writer field named short conflicted with a C keyword. The small probe now compiles. Large replay frames needed an explicit Wasm stack. Mutation testing exposed unobserved writer flags and exact-fit boundaries. The added tests exercise rejected writes, decimal sections, the last word and its period. The corpus is entirely immutable data and offered no mutation sites.

[Evidence](evidence.json) records compiler `335a4d4504eec71fe52b2eec6c4cfcbad0c7b039` and `rustc 1.100.1 (20ddd0171 2026-11-25)`. All 41 replay cases passed under native optimization, sanitizers, Pilot and Wasm. The original suite and adapter each passed 5 tests. The application build approved 189 of 294 Lean sites and retained 105 runtime checks. The integration approved 1323/1640 sites.

The full check rejected 4 skipped entries, one selective Rust substitution and 27 deliberate K faults. The [audit response](AUDIT-RESPONSE.md) explains how the checks distinguish a correct answer from a completed K invocation on the observed paths. [Additional mutations](oracle/kmutate.tsv) use the default sample of up to 40 faults per implementation file. The sample establishes no guarantee about untested changes. No real downstream suite exists for rung 3.

## Paired measurements

[Raw samples](oracle/baseline.txt) include the benchmark run and two repeats of the same binary. Each run excluded a warmup pair and alternated the order of 13 measured pairs. The app uses optimized Rust and release K with Lean, Clang O3 and disabled FP contraction. Shared dependencies retain their Cargo test profile. An equality assertion precedes timing. The separate allocator run counts requested heap bytes including growth. Stack space and peak resident memory are unmeasured.

| Workload | Rust ns/call | K ns/call | Paired change | Median interval | Control noise | Rust calls / bytes | K calls / bytes |
|---|---:|---:|---:|---:|---:|---:|---:|
| feed | 163,477.5 | 189,793.3 | +10.6% | +2.4% to +32.2% | 26.4% | 3,140 / 192,558 | 408 / 126,129 |
| wire | 205,056.7 | 48,646.7 | -72.7% | -75.7% to -69.1% | 29.0% | 3,154 / 334,864 | 1 / 65,536 |

Times are marginal medians. Change is the median of the 39 within-pair percentage changes, with negative values favoring K. The interval uses the 13th and 27th ordered changes, about 97.6% coverage for independent continuous samples. Control noise is the median absolute percentage difference between the Rust timing and its repeat. Shared-machine contention and correlated samples limit the interval's interpretation.

The feed comparison returns a structured Value on both sides. The wire comparison returns exactly the same ordered bytes. Shipping Rust constructs the Value and serializes it for that comparison. The direct K writer avoids the tree, but the existing application boundary still demands a Value. Direct wire output reduces paired median time by 72.7% and uses a single allocation. The current Value boundary is 10.6% slower at the paired median. High Rust control variation limits the precision of that estimate. Keep Rust. A profile of the combined ABI should isolate serialization and projection before any proposal to change the writer interface.
