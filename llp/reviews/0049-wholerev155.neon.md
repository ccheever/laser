# LLP 0049.019.003, Inspect whole procedures — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/wholerev155.txt, SHA-256 58695319e2f45c6ff97327082cc31935d76f405f255200dd15edb96c89bc3a01

**Assessment:** Partially. Separating inspection from proof isolates the real barriers—cross-call monotone invariants, lookahead vs. trace equality, bounded `br` dispatch, and register-sensitive resource inference—while shared layout checks aid unification. Yet growing an LLVM-encoded inspection dialect ahead of Lean semantics still risks a permanent split.

**Reject unsound inferences:**
- *Byte identity implies parity:* Matching Gold’s bytes ignores caller/ABI cost; `0049.019.002` showed inline Rust running 1.5–3.6× faster than identical out-of-line code.
- *Trusted LLVM inspection:* Without Lean replay, inspection’s control/permission checks are unverified; word equality covers only the overlapping subset.

**Rust comparison:** Pitting hand-tuned NEON assembly against generic Rust conflates algorithm, intrinsics, and ABI. Benchmark both idiomatic Rust and explicit `aarch64` NEON Rust (same algorithm), inlined and out-of-line C-ABI.

**Speed without weakening guarantees:**
1. Replace the `*out`/status-0 ABI with direct register returns and verified K-to-K inlining.
2. Upgrade trace equality to relational refinement (allowing bounded in-bounds read lookahead) with SSA back-edge ranking.
3. Prove reusable NEON block lemmas in Lean rather than expanding unproved inspection.
