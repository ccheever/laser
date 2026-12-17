# LLP 0048, Language design — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/revplan94.txt, SHA-256 c9d0b2f8843e31b0f1d5d90ca802e6f695c84e0263b898853e3d6c62e4e9aa77

**Trials worth doing now (probes only):**
1. Singleton-record return (`result.ordinal==i` and bound) with field-swap and shift-divisibility negatives.
2. Static-operation record return into an order-sensitive consumer (not XOR).
3. Arm64 `preserve x8, x14` checker (`kill`→`commit`) with W-alias, lane, and bypass negatives.
4. Decoder returned-loan probe (no extension unless sound).

**Blockers to adoption (no ratification):**
- **Trusted translator:** Finite tests cannot validate K-to-solver translation; independent validation is deferred.
- **No memory/contents theorem:** Scalar projection cannot link `links(graph:)` to `graph` elements or `values.len==graph.len>>2` (`row` lacks postconditions; shift divisibility remains open).
- **No refinement or strict selection:** `preserve` checks register equality only, not functional equivalence, `invalid`-exit state, or silent fallback.
- **Missing composition:** No module-interface facts, sound returned loans, or composable machine calling conventions.

**Rust comparisons & beating Rust safely:**
Specialized/shipping Rust baselines conflate layout, inlining, and possible `unsafe`; non-inlined safe Rust is too weak. With identical guarantees, K can beat safe Rust by: (1) proving immutable validated-contents invariants to drop indirect bounds/alignment checks LLVM cannot safely elide; (2) keeping pre-scaled layouts across boundaries; (3) verified Arm64 scheduling and private conventions where LLVM spills.
