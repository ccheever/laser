# Duo Lab query generation

**Type:** Research
**Status:** Draft
**Systems:** Exact3, Language, Interop
**Author:** Codex
**Date:** 2026-12-15

## Correctness and ownership

The Rust suite checks Bun reference hashes, generated row counts, repeat generation and a changed multiplier. A scratch harness also records canonical values and draw counts for alternate sizes. The integrated build compares all ten exported requests, including metadata, activation and failures. A failed call preserves the last published output and its pointer.

The production loan is selected by query. A feed now requests 64 KiB instead of 128 KiB. The K writer owns the seed, draw count, order and publication cursor. The local duo_tag, duo_row and duo_finish functions encode the fixed plan subset into caller storage. The general plan arena writer needs a different storage interface. Base snapshot 007 supplies validation and number formatting. The combined build uses the vendored K logic ABI, its native record owner and its host adapter. The separate seam files are reference interfaces.

An early writer field named short conflicted with a C keyword. The small probe now compiles. Large replay frames needed an explicit Wasm stack. Mutation testing exposed unobserved writer flags and exact-fit boundaries. The added tests exercise rejected writes, decimal sections, the last word and its period. The corpus is entirely immutable data and offered no mutation sites.

[Evidence](evidence.json) records compiler `3214567e49a7c269f30b969994aa3e2fde1541a2` and `rustc 1.100.1 (20ddd0171 2026-11-25)`. All 41 replay cases passed under native optimization, sanitizers, Pilot and Wasm. The original suite and adapter each passed 5 tests. The application build approved 190 of 294 Lean sites and retained 104 runtime checks. The integration approved 1327/1640 sites.

The generator compares answers at both the configured and production entry points. Each exported query must complete one K answer, including refusals.

The full check rejected 4 skipped entries, one selective Rust substitution and 27 deliberate K faults. The [audit response](AUDIT-RESPONSE.md) describes the delegation controls. The compiler must report a complete entry with exactly the declared test names for both the clean replay and every fault. A failed build or missing test cannot count as detecting a fault.

The [kmutate sample](oracle/kmutate.tsv) is retained from compiler `335a4d4504eec71fe52b2eec6c4cfcbad0c7b039`. The sample rejected all 40 changes to lib.lsrk. The constant corpus.lsrk has no sites. The implementation, vectors and K tests replayed by that command are unchanged. No real downstream suite exists for rung 3.

## Paired measurements

[Raw samples](oracle/baseline.txt) include the benchmark run and two repeats of the same binary. Each run excluded a warmup pair and alternated the order of 13 measured pairs. The app uses optimized Rust and release K with Lean, Clang O3 and disabled FP contraction. Shared dependencies retain their Cargo test profile. An equality assertion precedes timing. The separate allocator run counts requested heap bytes including growth. Stack space and peak resident memory are unmeasured.

| Workload | Rust ns/call | K ns/call | Paired change | Median interval | Control noise | Rust calls / bytes | K calls / bytes |
|---|---:|---:|---:|---:|---:|---:|---:|
| feed | 134,944.2 | 158,649.2 | +16.4% | +6.0% to +22.6% | 6.4% | 3,140 / 192,558 | 408 / 126,129 |
| wire | 156,746.7 | 44,850.0 | -72.6% | -73.5% to -71.2% | 15.3% | 3,154 / 334,864 | 1 / 65,536 |

Times are marginal medians. Change is the median of the 39 within-pair percentage changes, with negative values favoring K. The interval uses the 13th and 27th ordered changes, about 97.6% coverage for independent continuous samples. Control noise is the median absolute percentage difference between the Rust timing and its repeat. Shared-machine contention and correlated samples limit the interval's interpretation.

The feed comparison returns a structured Value on both sides. The wire comparison returns exactly the same ordered bytes. Shipping Rust constructs the Value and serializes it for that comparison. The direct K writer avoids the tree, but the existing application boundary still demands a Value. Direct wire output reduces paired median time by 72.6% and uses a single allocation. The current Value boundary is 16.4% slower at the paired median. The Rust control varied by 6.4% on feed and 15.3% on wire. Keep Rust. A profile of the combined ABI should isolate serialization and projection before any proposal to change the writer interface.
