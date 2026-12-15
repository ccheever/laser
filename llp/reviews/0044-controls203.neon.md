# LLP 0044, Performance control with evidence — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/controls203.txt, SHA-256 0bace5472a53bec637776b2dcbcbd553843cb555562435c7ee734683b10fa48a

### Research Review

**Grounding, scope, and priorities:** The reproduction table is well-grounded; concrete probes expose real defects (`query layout` succeeding on invalid files, missing `--target`, `u32`-only fixed storage, non-transitive stack checks). However, scope sprawls across six systems—mixing query soundness, storage, C/IR inspection, SIMD, and native encodings. Putting trustworthy queries first is sound, but treating the C/Clang path as unquestioned risks misallocating effort if C-lowering impedance is the main bottleneck.

**Omitted costs and false evidence risks:**
- **C-to-binary gap:** Certifying source or emitted C risks false evidence; Clang can add spills, optimize away buffers, or alter stack frames, invalidating source cost claims.
- **Latency and dual-code tax:** Edit-to-answer latency is raised in the question but unbudgeted in the plan; maintaining portable plus specialized variants also adds verification and CI cost.
- **Unattributed benchmarks:** Queue data drives storage priorities without isolating whether losses come from layout, bounds checks, copies, or ABI boundaries.

**Challenging the Rust comparisons:** Treating equivalent contiguous Rust as a ceiling is premature. Comparisons do not normalize failure semantics (K's defined failure vs. Rust's panic/unwind paths) or explain *why* K lost. K can *beat* idiomatic Rust while preserving guarantees by leveraging stricter static contracts:
- Lowering non-aliasing lexical loans and `K_NO_ALLOC` into `restrict`/`assume` hints to unlock vectorization and hoisted loads.
- Discharging bounds and overflow checks across call chains via K's verifier rather than LLVM's local range analysis.
- Eliminating unwind tables and drop-flag traffic when static effects prove no cleanup or escape.

### Essential Changes Before Planning

1. **Attribute the Rust gap first:** Profile exact losses against equivalent Rust (checks, aliasing, copies, ABI, Clang codegen) before adding storage or SIMD syntax.
2. **Split source proofs from backend observations:** Separate what K certifies at source/C level (effects, layout) from what requires post-Clang binary inspection (stack depth, spills, vectorization) to prevent false certificates.
3. **Narrow scope and budget latency:** Defer native encodings and register constraints; add two non-queue workloads and a warm edit-to-answer latency budget.
4. **Normalize Rust baselines and test K's edge:** Match failure semantics and call boundaries, and test whether verified K contracts (`restrict`, check elision) outperform equivalent Rust.

### Falsifiable Success Criterion

On two non-queue workloads with matched failure semantics, a developer uses fail-closed queries (warm response <2s) to guide one localized K change that matches or beats equivalent Rust while passing an independent check rejecting a broken variant. If verified C-hinting still trails Rust due to C-lowering limits, the "keep C/Clang unchanged" premise is falsified.
