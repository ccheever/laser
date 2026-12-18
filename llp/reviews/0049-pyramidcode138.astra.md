# LLP 0049.015, Frozen pyramid — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/pyramidcode138.txt, SHA-256 b13edbcb316f8a7629a990d727a3f43922b2ee13115ff45035bf04672103f3bd

**No concrete pixel arithmetic, indexing, or ABI defect found** under the stated caller guarantees. The primary loss stands. Three benchmarking qualifications matter.

- **Uncertainty.** `measure.py:interval` independently resamples trials within each placement, although trial IDs share input data, alignment, arm rotation and execution batches across placements. This discards cross-placement covariance and can misstate uncertainty. Resample trial IDs jointly across placements and report placement sensitivity separately.
- **Rust equivalence.** `sliced/tuned` changes both construction and reading (`natural_read` versus `tuned_read`). Its combined ratio cannot isolate checked traversal overhead. Likewise, `paired/tuned` changes traversal implementation alongside the call boundary. Use identical readers and compare build-only results for attribution.
- **Tail imbalance.** At 48×32, `eight` executes 62 single-output tail iterations versus 14 for `four`. Rust handles two outputs together where possible. Consequently, the small diagnostic confounds scheduling with tail efficiency. Both larger workloads have no tails, and their persistent 11–17% deficit against `paired` is stronger evidence against the current SIMD strategy.

**Next K experiments**

1. Replace each serial `UADDL → UADDW → UADDW` chain with two independent `UADDL`s and one `ADD`. This shortens the dependency chain at equal instruction count.
2. Test checked `TBL` plus `UADDLP/UADALP` packets, with a two-output remainder and exact-width final loads.
3. Prove the row partition once, derive packet counts and disjoint output ranges from validated slices, and eliminate redundant loop guards through verified lowering.

Require linked instruction inspection and equivalent checked public benchmarks. The supplementary bodies establish useful optimization directions but provide no release-parity evidence.
