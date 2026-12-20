# LLP 0049.017.013, Checking callers — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/register248.txt, SHA-256 eed6f8bb2ef5e1e65a81a46c7b05d8c53b5381a8bbb4c0ac50078cdfcdd7aee5

**Not ratified. Blockers first.**

1. **No timing evidence.** The log ends at composition with no `paired` lines. `copy` is linked but absent from `costs.inputs` and `contrasts`, so the placement control appears unmeasured. Withdraw any speed wording.
2. **`direct` is confounded.** Its loop head moves from byte 44 to 40, mixing counter form with alignment. `a[10]`, `a[31]` and `b[28:31]` are never pinned.
3. **`Rounded` is underspecified.** It is accepted as an access base, but nothing shown covers arithmetic, post-index writeback or joins. Test that slack survives each or fails closed, and likewise `View + Residue`.
4. **`counter` replaced `merged`** but normalizes only `arg 1` chains. Zero tests on other registers may lose merging, and only `prior` was re-selected. Run the full corpus.
5. **Zero-register hazards.** `Field` and `Difference` with `d=31` write slot 31, and `NEG` needs slot 31 to read `Zero`. Add `0x4a01001f`, `neg wzr` and `ubfx wzr` cases.

**Keep:**
- Snapshot MLA semantics and `displacement_ok`.
- Threshold-only narrowing.
- Bit-23 pair decode and the UBFM and mask rejections.
- The unproved, unselectable report.
- The word-refusal test, extended to `ordinary_` and both images.
- The `remaining` object, with a schema version.

**Withdraw:** the "matched" label. At 70 words without indexed MLA it is algorithm-matched only.

**Rust.** The intrinsics arms presumably need `unsafe`, and shipping Rust can link the expert through `global_asm!`, so K's ceiling there is equality. The same-guarantee control is safe Rust alone. K wins only by making the peel and overlapping tail selectable:
- Discharge slack with a processed-prefix invariant.
- Replace the zero/one product rules with a proved ring normal form.
