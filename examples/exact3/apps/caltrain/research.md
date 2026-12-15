# Caltrain application boundary

**Type:** Research
**Status:** Draft
**Systems:** Exact3, Language, Interop
**Author:** Codex
**Date:** 2026-12-15

[observed] Measurement vectors from the pinned platform cover Definite, MinContent and MaxContent with Unicode, seeded widths, empty lines, missing runs and unusual float values. K counts scalar starts during validation using base 003 for non-ASCII text. The three returned words include the baseline. Pure K tests drive cancellation, failed effects, capacity, revision absence and exact action order. The app adapter checks each actual measurement against the original during integration. The app contract is a frozen copy compared to the pin before linking.

[observed] The K protocol uses four u64 slots for operation, request, total and remaining calls. The adapter holds opaque resources until the requested action consumes them. Failed construction or opening drops unpublished Rust objects. Contract compilation, snapshot baking, engine methods, carrier and scene services are actual Rust dependencies in this experiment. The vendored K interfaces do not yet provide this complete host path. cal_start and cal_step provide the local request interface. No shared type definition changed.

[observed] See [paired measurement](oracle/baseline.txt). The optimized host allocates to coalesce runs in both arms. K also validates UTF-8 and iterates bytes. The integrated engine still uses a Rust host. No application speedup is established.

[inferred] Measure a streaming version over already validated runs before proposing a trusted text type. The current untrusted byte path needs the checks. Retain Rust. There is no language change or panel review in this lane.

[observed] The integrated build also replaces caltrain-data with its unchanged vendored K unit and Rust wire adapter. All ten tests pass with both libraries replaced. The data lane reports unresolved distance precision for arbitrary coordinates. This application suite exercises a seeded corridor. A previous run of the same suite passed with shipping data. Neither constitutes a separate consumer of the caltrain crate.

## Paired samples

[observed] [Raw samples](oracle/baseline.txt) are nanoseconds per batch on macOS arm64. The driver uses optimized Rust for the measured crate and a release Lean K build with Clang at O3 and contraction disabled. Shared dependencies retain the Cargo test profile. The equality assertion precedes the warmup. A separate metered executable reports requested heap bytes and allocation calls, including growth. These are cumulative costs, excluding stack use and peak RSS.

| Workload | Rust ns/call | K with adapter ns/call | Paired change | Median interval | Rust control noise |
|---|---:|---:|---:|---:|---:|
| measure before | 208.5 | 1,285.4 | +498.1% | +461.6% to +520.1% | 8.0% |
| measure | 181.5 | 241.3 | +33.2% | +29.5% to +33.7% | 0.6% |

[observed] After one warmup the test alternated execution order for 13 pairs. Columns show marginal medians, median paired percentage change, the third and eleventh ordered paired changes, and the median absolute difference between the Rust control and Rust as a percentage. The interval has about 97.8% coverage for a continuous median with independent samples. Shared-machine contention and serial correlation limit that interpretation.

[observed] The [first run](oracle/before.txt) validated the complete byte slice before counting scalar starts. The revised loop consumes ASCII directly and uses base_scalar for other characters in the same pass. Both runs report one 336-byte allocation per call in each arm. The revision remains slower than the original Rust platform. End-to-end engine latency remains unresolved.
