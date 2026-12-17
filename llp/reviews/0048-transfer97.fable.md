# LLP 0048, Language design — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/transfer97.txt, SHA-256 a663991c85c056f70d528476878d3445774f35930b9917169310bc31742f88c7

**Revise.** Not a ratification.

**Outcomes**
- **Pairwise (unchanged primary):** ties intrinsics but fails the plan's rule. The upper bound exceeds 1 in 5 of 6 shown cells (1.0027–1.0362), and libyuv is 2× faster at 16.
- **Split:** withdraw. It is 2× behind intrinsics and 1.007–1.013 behind safe Rust at 960/961.
- **Stereo:** 1.12× (side) and 1.25× (center) behind intrinsics in both orders. Bare ≈ checked, so the wrapper is not the cause. Vector ops are 14 and 16 against Rust's 12: without a multiply, 3a costs two adds.

**Limits**
- Shown: 3 of 5 filter widths and 2 of 5 stereo widths; no expert-assembly, portable-K or leaf-versus-wrapper rows.
- Five builds make the bootstrap intervals anticonservative, with no multiplicity adjustment.
- Width 16 measures integer-cycle call overhead, hot and fully predicted.
- Admission is uncharged and the host ABI unproven, so guarantees are not matched.

**Beating Rust**
The Rust control is not the frontier. ⌊(3a±b)/4⌋ = shadd(a, shadd(a,b)) or shadd(a, shsub(a,b)), exact in 16-bit lanes. With plain Q loads and `rev32` supplying the swapped channel, that is 3 ops per 4 frames with no ld2/st2 or widening. I predict about half Rust's vector work; this is unmeasured. It needs no saturation or flags, and Lean can prove the identity universally.

**Next priority:** admit halving add/subtract and adjacent-lane swap, then rerun with a fresh author, all widths and admission charged.
