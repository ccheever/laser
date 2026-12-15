# LLP 0038, Grouped intrinsic widths — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the same grouping draft, code, protocol, measurements and first controls. See LLP 0038 for follow-up tests and dispositions.
**Input:** Laser-WidthGroups.CpT4zZ/panel/groups.txt, SHA-256 c8690467ed40f73ba4f1178e9ac323e0b7ec0885184a7d462620827ec08345f0

**Verdict: Withdraw grouping (`intrinsic_group`); hold LLP 0038 adoption.**
The data strongly supports withdrawing `Pending`/grouping: `k` regresses +8.5% to +57% against `initial` and +13.6% to +70.4% against `plain` on resolved segment/width cases. However, the draft's decision to keep `initial` experimentally sidesteps a core gap: `initial` itself lags `plain` by ~3–19% across segment/width benchmarks (e.g., +11.3% on `segments_captures`, +6.2% on `width_captures`).

**Challenges & Findings**
- **Correctness & Design:** No functional bugs surfaced (31 digests, 12 streams, and differential `assert_eq!` pass), but grouping introduces algorithmic waste: `intrinsic_group` re-validates `cache_order` per group (nearly doubling rows checked in `spaced`, 2,315→4,460), and `Pending` duplicates `intrinsic_span`/`partition_point` on single-item and post-stop fallbacks (2,718 untouched requests in `captures`).
- **Ownership:** K's borrowed `SlabView`/`Slice` and `edit widths` ABI is clean (`no_alloc`, `no_trap`, no callbacks), but `Pending` adds a 432-byte stack reservation to `Prepared::intrinsic` even on 0-group workloads (`segments_ascii`, +19% vs `initial`).
- **Assurance:** Lean's 974 safety discharges prove memory/trap safety, not semantics. `WidthPrefix.beforeStop` is too abstract for protocol-equivalence claims—it assumes pre-classified steps, omitting `indent` reset, `hint` semantics, bounds, and ABI marshaling. Real semantic assurance rests on Rust differential tests.
- **Syntax & Ergonomics:** Packing 13 arguments into `WidthStyle`/`WidthRequest` cleans K's signature, though K retains noisy casts and named-argument repetition. Rust ergonomics regressed (`include!`, `Peekable`, 3-way `Answer`, duplicated eligibility checks).
- **Rust Comparisons:** Not apples-to-apples. `plain`/`matched` make far more heap allocations than `k`/`initial` (e.g., `width_captures`: 17,696 vs 10,781; `width_ascii`: 8,248 vs 4,136), masking K's kernel overhead in end-to-end timings. Meanwhile, `matched` is `#[inline]` while K crosses `@export_abi`.

**How to Beat Optimized Rust (`plain`) Safely**
Preserve `no_alloc`, `no_trap`, and borrowed views while eliminating lookahead buffering and per-segment FFI churn: (1) hoist `cache_order` once per immutable run; (2) pass break byte offsets directly so K drives the single-pass run walk without Rust pre-building `WidthRequest`s; (3) enable cross-language LTO/inlining where supported.

**Language RFC:** **Not justified.** Regressions stem from host preparation, stack bloat, repeated order checks, and FFI granularity—not missing K language features.

**Action Items**
- **Blocking:** Withdraw grouping from the port; equalize Rust comparator allocations for fair kernel attribution; scope `beforeStop` claims to an abstract model only.
- **Follow-ups:** Profile `initial` vs `plain` (FFI vs codegen); hoist `cache_order`; prototype a single-stream K break scanner; document caller prep/stack costs in LLP 0034.013.
