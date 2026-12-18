# LLP 0049.016.006, Upper vector registers — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/bankstudy145.txt, SHA-256 3ccabceb782e1f30f1064299c8303d038292c558887debb17f5cb3b2f60cad0f

**Assessment.** The call-boundary result holds: same K on both sides, 16/16 intervals below one. Most of the rest sits under the noise floor. The duplicate route alone reads 1.072, so the 46-word assembly "loss" is unresolved, and nothing is corrected for multiplicity. The bank diagnosis is accurate, but its premise is untested: `hand.s` differs from Sixteen in register count, pointer bumps, countdown counter and tail all at once. On a renaming core, physical numbers should be nearly free. K ties eight-vector Rust at 32, and the gap appears at 46, which is a 14-word tail.

**Trial, before any checker change.** Vary the assembly, not K:
- `hand.s` reusing four destinations twice.
- Eight registers with indexed addressing.
- `hand.s` with K's tail.

Cross these with load-all-then-store versus interleaved. Add 4K-aliased and page-crossing offset pairs and cache-exceeding sizes, where traversal actually matters. Pre-register sizes and threshold.

**Design, only if four registers lose.** Use one volatile-bank table keyed by decoded form, shared by parser, proof writer and Lean. Integer-destination forms keep `d<16`; vector destinations admit 0–7 and 16–31. `16+2v+i` already extends to 48–79 without renumbering, and 32–47 stays the forbidden V8–15 hole. Keep blocks small; traversal remains ordinary K statement order.

**Rust.** It has native flags against K's regular ones, unsafe intrinsics with assumed validity, and a one-vector-per-step tail. Treat it as a second ceiling. The equal-guarantee comparator is the safe iterator arm.

**Faster K.**
- For `len>=16`, replace the tail with one overlapping block at `len-16`. This is sound because `edit` proves disjointness.
- Emit `restrict` from the same proof, if not already emitted.
- Strength-reduce indices to pointer bumps under one hoisted range proof.

**Stop.**
- Four-register assembly lands within noise.
- The checker needs more than a class table.
- The gain shows at only one size or link order.
- A width leaks into the compiler.

**Composability.** Wider clobber sets become interface: binds collide across inlined edges and callers spill more. Existing packets stay valid.
