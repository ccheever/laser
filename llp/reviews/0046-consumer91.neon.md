# LLP 0046, Direct control in Laser K — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/consumer91.txt, SHA-256 968a1332134921b9045c1803f045446354d54ed0722aa13559a40dd20b1a998f

### Challenging the Rust Comparisons
- **Shipping/original Rust** (K wins 21.8–22.7%) conflates representation changes with compiler merit; it proves compaction helps, not that K beats Rust.
- **Independently specialized Rust** (beats K by 11.5–13.1%) conflates algorithmic and structural advantages—precomputed facts, reused scratch, skipped passes, zero FFI tax—with codegen. Comparing it against a per-function FFI-wrapped K solver measures boundary friction, not ceiling performance.
- **Matched narrow Rust** (beats K by 26.2–28.4% on the prepared loop; 3.0–4.0% integrated) is the sharpest indictment: on identical layouts, K loses on inner-loop codegen (`a==i+4` branching, handler loops, zero-checks) and per-call `laser_inner`/global-state bridge overhead.

### How K Can Beat Rust (Same Guarantees)
1. **Whole-subsystem ownership & batching**: Move `prepare_module`’s scratch and compact columns into a K-owned reusable arena. Amortize FFI across functions, eliminate per-call `Vec` allocation and `incoming|after` zero-scans, and keep safe read-only Rust borrows.
2. **Proof-carrying specialization**: Propagate validated facts (no-handlers, `num_regs <= 64`, alignment, bounded indices) across composed machine regions to emit branchless, handler-free loops without Rust’s slice bounds checks or `laser_inner` re-validation.
3. **Direct consumer fusion**: Expose compact bitset queries directly to emitter consumers instead of Rust-side widening or per-read enum dispatch.

### What to Generalize & Alternatives
Generalize **multi-method checked views** (replacing `packed.py`’s text splicing), **record-prefix projection**, and **region-to-region composition** with explicit register/view survival contracts and static required-selection manifests—lifting `emit_writer_trial`’s ban on reaching a second region and `Plan`’s single-`while`-cursor assumption.

**Alternatives** preserving ownership and K readability:
- **Explicit capability handles** in K signatures instead of fragile compiler-inferred `Plan`s.
- **Module-batch K kernels** owning scratch arenas while exporting safe Rust iterators, rather than per-function Rust-hosted calls.
- **Staged specialization** (e.g., no-handler vs. handler kernels) selected explicitly at link time with no silent fallback.

### Falsifiers
- **Codegen falsifier**: A scratch-reusing, handler-free K kernel still trails matched narrow safe Rust by >5% on the prepared loop (implicating codegen over boundaries).
- **Consumer falsifier**: Compact `RegSet` materialization in Ibex3 degrades Mini/Dashboard whole-C emission time or yields negligible retained-memory savings.
- **Generalization falsifier**: Multi-method views and cross-region proofs fail to simplify a second non-liveness pass or degrade K readability below idiomatic Rust.
