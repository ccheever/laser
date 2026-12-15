# LLP 0038, Revisiting inline boxes — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the proposed direct traversal and preview timings. LLP 0038 records subsequent changes and tests.
**Input:** Laser-Revisit.9Ruh3G/panel/revisit.txt, SHA-256 7b750e5e6edfc1c8f1e38275392bdd9bfa317e2a136916d8733d6433656f240e

**Disposition: keep as experimental, do not adopt.** The trace evidence supports correctness, but the design and the preview both suggest the gain comes from cached links, not from K.

1. **Attribution.** 4,973 direct visits over 12 layouts is roughly 400 per layout, so the kernel is well under 1 µs on 4–160 µs layouts. `empty` never enters this path yet shows the same ~29% deficit against ship as `single`, `nested` and `tabs`. Explain that fixed mixed-build cost first, or the "parity on each" gate fails for unrelated reasons.

2. **Missing control.** No arm is shipping Rust plus cached links and the revisit fast path. `fused` keeps `steps.min(BOX_WINDOW)` although it packs no rows, so it is handicapped against K's 128. Add an uncapped `fused` and a ship-plus-links arm; otherwise "retain Rust" discards the `deep` win.

3. **Link validation is in the wrong place.** The per-step descending-index check is not needed for memory safety (bounds are checked) or termination (budget). It also does not prove the link is the paragraph parent; only the `debug_assert_eq!` in `lookup` does. Release-assert that once at the two install sites and drop the per-step check. That also removes the failure exit after partial `ends` writes.

4. **Dual representation.** Consider inverting it: keep `last` as the true visual end, as ship does, and put the opener or MAX sentinel in the idle `adjacent` column. Attachment then only clears, and the `_attached` special case in `differential.py` disappears. This needs K `edit` access to `nodes`. Also confirm a discarded job resets `adjacent`, since painting assumes zeros.

5. **Result conflation.** `count == 0` means malformed, zero budget or inactive start. Return a distinct status.

6. **Test gaps.** `fails(&rows[..1], 0, 1, 1)` trips the length mismatch, never the dangling parent. Failure cases pass a temporary `ends`, so partial writes are never asserted.

7. **ABI.** `Revisit` is 12 bytes, and the out-pointer plus status code prevents register return on arm64. Return it by value; `Err` is unreachable after the length check.

8. **Syntax.** `key>=ends.len` is redundant after the equality test. If certification needs it, fix equality propagation in the certifier. Name the sentinel instead of `0xffffffffffffffff`.

9. **Harness.**
   - `blocks.py`: the section exclusion list has a stale `'single'`, and `capped` is reported for sections although it replays K's captured budgets.
   - `noise.py`: it implements direction only, not the adoption rule.
   - Preview: K and repeat-K differ by up to 10%, and there is no `fused` or `aligned` column.

**Beating Rust.** As written K cannot win, because `aligned` is the same loop and K adds ABI cost. There are two routes:

- **K-owned link column.** A sole-writer `link()` with a Lean invariant (parent in range or ROOT) would remove the per-step bounds checks that safe Rust must keep. This needs the missing ownership proof.
- **Opener monotonicity (language-neutral).** Ancestor openers never exceed the child's, so once `row.last < cell` no ancestor can open. Non-ink revisits then do nothing but pay fuel, and ink revisits only write ends. Exploiting this further means amending the one-visit-one-step model.

**Language changes.** None are justified. At these visit counts the first route cannot pay for a new invariant-carrying column feature.
