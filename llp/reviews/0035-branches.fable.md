# LLP 0035 local branch hints — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable (claude-fable-5-2), high effort, subscription and no tools
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the local code generation controls, alternatives, source, RFC excerpts and measurements. Dispositions are in LLP 0035.002.
**Input:** Laser-Branches.rwaBiu/panel/branches.txt, SHA-256 b68a83e53af19fea62094c12543932fd448d7cd82fde3364c21dc5d7e2ced038

**Recommendation: expose neither hint to authors now.** Run the private emitter-only branch experiment and leave `always_inline` in scratch C.

**1. The branch hint's scope fits neither the code nor the probe.**
- Every hinted row (`empty`/`then`/`const`/`value`) still ends `cmp csel cbnz`. Attribute that select first. My guess is `wide`'s one-armed early return, which the rule excludes twice: private helper, no else.
- Per-function scope is the whole-program switch in miniature. It forces branches where a select is right (alternating widths, shuffled sets).
- To LLVM the empty volatile asm is a side-effecting statement, so it can block vectorization and hoisting around it. "No extra instruction" is not "no cost".
- JSON counts record emission, not effect.

**2. `always_inline` has no new evidence and can fail silently.**
- The prior panel deferred it. Since then, fully inlined K was still +38% on mixed until the branch changed.
- It tripled the static frame (336 to 1,008 bytes).
- Across ThinLTO into Rust, I would expect import thresholds or target-feature mismatches to leave it unhonoured, and a flag cannot reveal that.

**3. The cause is unexplained, so the hint may treat a symptom.**
- Same backend and arithmetic, yet Rust branches and K selects.
- The 0.02% tie is under a changed link, and the Clang probe is not rustc's LLVM generating the final consumer.
- Diff the pre-codegen IR for one conditional in both languages (phi shape, block size, weights). An emitter shape fix would need no hint and help every author.

**Simpler alternative:** a hidden, unstable, provenance-stamped emitter switch for `line_glyph` plus one second kernel. Emit per site so one-armed and helper conditionals are covered, keep the link unchanged, and pass on final-consumer disassembly.

**Stop rule:** abandon if, at unchanged link, any of these holds:
- targeted selects survive in the consumer on either of two LLVM versions;
- the hint recovers less than half the 38% mixed gap against equivalent Rust;
- any unpredictable input regresses with an interval excluding zero.

**What would change the decision:** the residual select explained, two kernels passing with no emitter fix found in the IR diff, and a real consumer needing inlining within a stack budget. Per-site author control would then need its own syntax LLP.
