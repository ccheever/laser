# LLP 0049.017.012.002, Consecutive ranges in one entry — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/rangestrial234.txt, SHA-256 01503d206590e26aff7e36f89ed5b1ec69e74a709604d036dae58d08ac31e4a8

**Verdict:** Fair for retaining experimental schedules, not for production adoption. The harness is sound: paired rounds, shuffled arms, `black_box`, link-order rotations, `cascade/repeat` ≈ 1.000, and disassembly-verified `external16`/`external3` ABI controls.

**Caveats/Blockers:**
1. **Missing/losing baselines:** `cascade` vs `fused`/`fused4` is omitted. On `calibrate`, `tuned` loses to `external3` (1.81–1.89×) and `fused3` (2.10–2.32×) at n=257/4096 because `mix` stays scalar-unrolled while LLVM auto-vectorizes and fuses passes.
2. **Short-length overhead:** At shuffled `n=0`, `cascade` trails `inline16` (1.11–1.16×) and `rust` (1.10–1.20×).
3. **Qualification gaps:** `runtime_binding_verified` is `false`; no independent optimization qualification; single-architecture data.

**How K can beat Rust with equal guarantees:**
Vectorize `calibrate`'s `mix` pass (NEON `ldp`/`eor`/`stp`), extend the proof model to permit fusing pass 2+3 (matching `fused3`), and allow inlining or fast-path short-slice dispatch to remove `n=0` ABI overhead.
