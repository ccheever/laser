# LLP 0049.017.013, Checking callers — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/observer238.txt, SHA-256 33e171dba70d1574de99010b08d0b17b22527ccade2df446a151284f197c6f69

**Blockers**
- **Precise ABI gap:** Value observation assumes caller-owed disjointness, liveness, and exclusivity, yet K does not verify raw caller ABI guarantees. State these explicitly as trusted boundary axioms, not verified facts.
- **Mixed BL:** Clarify refusal when a `proc` is declared under `observe values` but never called (reject or force the 16-byte frame?).
- **Refusal:** Separate 256-node substitution-budget exhaustion from semantic mismatch with deterministic diagnostics.

**Advice**
- **Generality:** Pointwise cell/carry joins over single-index two-view scalar loops are sufficiently general for a first experiment; deferring SIMD and multi-accumulator induction is sound.
- **Measurement:** Comparing scalar K (`W/X0..15`, no SIMD) against auto-vectorized Rust conflates observation freedom with vectorization. Keep production Rust as the ceiling, but add a scalar Rust baseline to isolate the value-grant effect.

**Challenging Rust & Beating It**
- Production Rust’s 6–12x lead is largely SIMD and unrolling, not just inlining.
- **Now (scalar, same guarantees):** K can beat Rust on unpredictable/dense `Repair` via explicit `csel` predication where LLVM’s branch heuristics fail, and via tighter register scheduling without spills.
- **Next stage:** Extending value observation to unrolled/SIMD groups lets K beat Rust by eliminating LLVM’s runtime alias checks and conservative vectorization heuristics.
