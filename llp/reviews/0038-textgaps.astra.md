# LLP 0038, Resuming after an edit (first version) — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the first version of the experiment. Review predates the corresponding two-layout measurements. The research records the follow-up.
**Input:** Laser-ScanAgain.QM2Iya/panel/textgaps.txt, SHA-256 ec02d1a5c4160cadeecce9ceff2aad97a88bbf8d2c4777cda198eeb2b7b1d843

**Revise LLP 0038. Keep the single-Vec experiment, defer adoption, and leave Rust in production.** The interior-gap optimization addresses a real algorithmic weakness. The pilot also exposes where the next experiment should concentrate.

**Correctness and proof.** The anchor construction looks sound. A stable 64-byte run leaves at least 60 copyable bytes, and the visible endpoints reset normalization state even across pending bidi marks and ZWSP-sensitive breaks. `check_gaps` independently testing composition is particularly valuable. The next proof should establish that the scanner maintains a contiguous stable interval and that its adjusted cuts satisfy `splitGap`’s premises. `resume` currently proves composition for an assumed plan. Neither the 910 safety sites nor final UTF-8 validation establishes semantic equivalence. Record the native `bv_decide` dependency explicitly.

**Ownership.** The initialized Vec, bounded count, progressively shrinking input and borrowed-pointer checks form a convincing design. Fault injection should include plausible in-range cuts and incorrect counts producing valid UTF-8. Document which failures escape detection. Measure retained capacity on heavily collapsing inputs as well as allocation count and peak memory. Defer the stack variant unless its benefits survive both layouts and comparison with `stackrust`.

**Performance.** Spread navigation improves 88% against prior K but remains 15.9% slower than matched Rust in the pilot. More revealingly, `edges` navigation is approximately 7.8× slower than resumable Rust. Its clean Unicode endpoints defeat the outer scanner, and the scalar clean pass never invokes `normal_gap`. `late_multi` pays that scan before discovering the edit. These are architectural costs. Conversely, `transparent` exposes the independent Rust comparator’s restrictive visible-endpoint rule. Retain both comparators.

**Engineering direction.** Prototype a resumable SIMD clean scan that returns the first dirty position and sufficient normalization state, then continues writing without rescanning the prefix. Preserve lazy allocation, checked slices and UTF-8 validation. Compare against Rust implementing the same improvement. Investigate eliminating redundant per-block range branches visible in `gap.s` through compiler-proven induction bounds.

The named `groups` binding is readable. Treat proof sensitivity to expression spelling as a compiler regression test. **No language RFC yet.** Continue experimental ports after correctness, ownership and baseline costs are established, carrying unresolved performance gaps forward.
