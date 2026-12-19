# LLP 0049.017.012.000, Independently checked labels — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/blockfix233.txt, SHA-256 3286994f8658a7a37d34ab2f493a1b3af8b43fbb9e964fbc34221b4feeaba43e

**Verdict:** Continue bounded research; no ratification. Production Rust unchanged.

**Targeted Findings Addressed:**
1. **Diagnostics:** Fixed. `Diagnose.exceptFor` now relaxes one predicate while preserving all other edge obligations, and `diagnosis_keeps_all_other_edge_obligations` covers the 1- vs 2-step carry/index regression.
2. **Measurement validation:** Fixed. `trial()` now validates every chunk’s ordered `(x, y)` pair and edited cells via `Batch::<true>` outside timing before running `Batch::<false>`.

**Correctness Blockers:**
No soundness blockers found in `Blocks` or `Group`; `edges` strong induction on `total * period + phase`, `fits_ok`, and kernel-checked `validate` are consistent. Two caveats remain: the packet’s test log is truncated (only 4 of 7 tests shown), and `handoff.lean.in` still assumes abstract caller wiring rather than verified Rust caller instructions.

**Comparative Measurements & Beating Rust:**
- **Challenges:** No shipping Rust analogue exists; `fused` alters event traces. In `chain` mode, `inline8` pays FFI for `stride_integrate` while `rust`/`fused` inline `advance`. `intrinsic::fold8` initializes NEON state even when `n < 8`. Report `-C target-cpu`, proof cost, and paired uncertainty.
- **How K can beat Rust (same guarantees):** Use interval-gated labels to skip NEON setup on short inputs (`n < 8`), drop vector live-ranges before decrement-and-branch scalar tails, and schedule multi-accumulator `ldp` pipelines LLVM misses.
