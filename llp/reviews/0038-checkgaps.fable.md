# LLP 0038, Resuming after an edit (revised clean decision) — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the revised clean decision of the experiment. Review predates the corresponding two-layout measurements. The research records the follow-up.
**Input:** Laser-ScanAgain.QM2Iya/panel/checkgaps.txt, SHA-256 e4cb4a1f78c5834e646916fe7c3ef723c6ab497870ec0b5b6b28cf232bdcc258

**Verdict: defer the preference, keep lazy as a candidate, and revise the evidence first.** By reading alone I found no fundamental flaw in lazy: the anchors, the `stop - rest.len()` prefix copy, the shrinking slice and loan identity all hold, and `cleanGap` supplies the converse. The timing runs are pending, so nothing performance-related is established.

**Clean decision**
- **Fault coverage:** `Borrowed` now depends on `normal_gap`, but the `normal_clean` stub in `fault.rs` always returns false. A false gap yielding a wrong borrow, and errors on later borrow-loop iterations, are never exercised.
- **Model gap:** Lean does not prove the three-state automaton equivalent to `normalize xs = xs`; only tests cover it.
- **Missing worst case:** on long clean text with no ASCII gap (dense CJK or Arabic), lazy adds a full failed gap scan before the scalar check. No fixture times this.

**Rust comparison**
- **Unequal costs:** `resume` and `swar` are single-pass, with no boundary crossings, zero-fill or whole-output `from_utf8`.
- **Attribution:** `lazyrust` inlines everything and classifies by byte pattern, while K decodes. Lazy-versus-lazyrust therefore cannot separate K codegen from call and fuel overhead; a Rust arm with non-inlined boundaries would.
- **Noise floor:** the duplicate band comes from the same binary, so layout noise rests on two links. Effects near 10% will likely stay open.
- **Script fragility:** `noise.py` needs both `LAZY` and `CANDIDATE=lazy`; the default silently analyses `k`.
- **Insufficient evidence:** sources for `fair`, `equiv`, `stack` and `spans`, and the comparator build flags, are not shown. `lanes.log` ends with an unmatched `scalar` label.

**Faster K, same guarantees**
1. Append the loaned prefix, gaps and suffix with `push_str`, and validate only K-written spans. This removes the whole-output `from_utf8` without unsafe; its share of the time is unmeasured.
2. Use one K call for the borrow decision, or fold the stable-block skip into `normal_clean` and `normal_write`. Either removes the per-piece crossings.
3. Byte-pattern `normal_special` (0xD8 leads most Arabic letters), add the ASCII shortcut, and unroll the scan to 64 bytes per branch.
