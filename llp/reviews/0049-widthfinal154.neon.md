# LLP 0049.019.002, Authored register widths — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/widthfinal154.txt, SHA-256 b61b764a518667713c24d895e5fd939fea991646852e86670fac83324c972e97

**Soundness & ownership:** The width/zero/status proof is sound for this subset. `decode` enforces `sh=0`/`hw=0`, excludes `r31` (except ORR `mov`), and preserves width in `authored` so width-only swaps fail. `E.clip`, `projection`, and `Trace.refines` soundly justify erasing W-truncations under dirty upper bits; `Trace.status` proves full `x0=0` across W-copies. Ownership holds because no instruction copies or forges `.addr`/`.out`, and W/X writes revoke pointer authority. Trust boundaries remain explicit: raw C callers must uphold `out` disjointness and slice lengths, and the serializer's immutable-store diagnostic will need dataflow tracking if pointer copies are ever added.

**Rust performance:** Exact 7/7 and 14/14 word matches still trail `matched.o` by 21–31% in one link order, while inlined Rust is 1.6–2.7× faster (`0.375–0.617`). Out-of-line word identity is not Rust parity; call, out-slot, and status-return overhead dominate tiny leaves.

**Keep:** W/X authoring, `clip`-erasure and full-`x0` proofs, operand-width agreement, immutable-store diagnostics, and dirty-upper-half transfer tests.

**Next priority:** Finish the full suite and reversed-layout checks; then target loops/amortized kernels (or direct-return/inlinable lowering), not more single-word leaf instructions.
