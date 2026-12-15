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

[Evidence](evidence.json) records compiler `91ed8193ec878057442a32463ff2c33e4a7b57be` and `rustc 1.100.1 (20ddd0171 2026-11-25)`. All 39 replay cases passed under native optimization, sanitizers, Pilot and Wasm. The original suite and adapter each passed 5 tests. The check rejected 4 skipped adapter entries and 24 deliberate K faults. [Additional mutations](oracle/kmutate.tsv) use the default sample of up to 40 faults per implementation file. The sample establishes no guarantee about untested changes. No real downstream suite exists for rung 3.

## Paired measurements

[Raw samples](oracle/baseline.txt) include the benchmark run and two repeats of the same binary. Each run excluded a warmup pair and alternated the order of 13 measured pairs. The app uses optimized Rust and release K with Lean, Clang O3 and disabled FP contraction. Shared dependencies retain their Cargo test profile. An equality assertion precedes timing. The separate allocator run counts requested heap bytes including growth. Stack space and peak resident memory are unmeasured.

| Workload | Rust ns/call | K ns/call | Paired change | Median interval | Control noise | Rust calls / bytes | K calls / bytes |
|---|---:|---:|---:|---:|---:|---:|---:|
| feed | 129,530.0 | 149,085.0 | +14.4% | +4.7% to +19.4% | 15.5% | 3,140 / 192,558 | 408 / 126,129 |
| wire | 160,921.7 | 44,924.2 | -77.3% | -81.0% to -71.2% | 16.0% | 3,154 / 334,864 | 1 / 65,536 |

Times are marginal medians. Change is the median of the 39 within-pair percentage changes, with negative values favoring K. The interval uses the 13th and 27th ordered changes, about 97.6% coverage for independent continuous samples. Control noise is the median absolute percentage difference between the Rust timing and its repeat. Shared-machine contention and correlated samples limit the interval's interpretation.

The feed comparison returns a structured Value on both sides. The wire comparison returns exactly the same ordered bytes. Shipping Rust constructs the Value and serializes it for that comparison. The direct K writer avoids the tree, but the existing application boundary still demands a Value. K reduces allocation traffic and is faster on wire output. Publication through the current boundary regresses. Keep Rust. A profile of the combined ABI should isolate serialization and projection before any proposal to change the writer interface.
