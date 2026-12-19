# LLP 0049.017.012.000, Selecting values across decisions — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/decisions228.txt, SHA-256 17ee2229453d70180506ebf46b2c6358f363bc782ddfb60b53bfa9ade2767df1

**Recommendation:** **Revise before running the experiment.** Satisfied to proceed as bounded development once the exact fixes below are in place (no ratification, no static gate changes).

**Exact fixes:**
1. **Lean core & decoding:** Add independent full-bit Lean decoding for `cmp wA,#imm`, `cmp wA,wB` (`subs wzr`), and `csel wD,wA,wB,eq/ne` (allowing `wzr` sources, rejecting X-width/other conds). Extract one shared core Lean transformer for both `machine` and `explore`: record low-word `Z` from data on `cmp`, split once on the first consuming `csel` (charging both symbolic continuations to the 1024-step budget), cache the boolean until the next `cmp`, clear flags at `cut.pc`, and require `out.isNone` on `csel`.
2. **Normalizer:** Extend `E.arrange` with proved `clip` projection and neutral-element identities (`+0`, `^0`) so contribution-selection matches whole-accumulator selection without rewriting instructions.
3. **Rust entry/frames:** Allow `nzcv` in `clobber`. Replace `encode_body`'s blanket `site.entering()` rejection with NZCV lifetime tracking in the Rust frame path: reject flag use across helper `kills` or missing `exports`, while keeping one physical fallthrough for `csel` and preserving 256/1024/45s limits.

**Challenging Rust comparisons & beating Rust:**
Comparing scalar K against vectorized shipping Rust (`addv.4s`) conflates branch misprediction with SIMD; scalar `csel` will likely only approach the 0%/100% ratio (~1.6–2.3x), not beat Rust. To beat Rust with identical guarantees, K needs proved 4-wide NEON reductions under the same cut induction and fused single-pass writer-reader entries eliminating the intermediate buffer round-trip.
