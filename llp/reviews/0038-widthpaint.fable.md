# LLP 0038, Width-only painting — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the initial integration experiment and timing results. The proposed change to the tuning guidance was summarized in the packet. See LLP 0038 for revisions and retests.
**Input:** Laser-WidthPaint.SOLp9f/panel/widthpaint.txt, SHA-256 e02f84c60624d609adce07c297c14da058fa8492024939881da078313aa638db

**Verdict: revise.** Keep the host shortcut and offer it to shipping Rust; it is not evidence for K, and no language change is justified. I wasn't given LLP 0034.013's text, so I can only say this data supports no general change under it.

1. **Parity is open; K loses to matched Rust.** K is 4.9% slower on `miss_captures` and 8.9% on `width_captures`, despite 39% fewer allocation calls. `width_spaced` and `width_rtl` have no misses or allocations, yet K trails matched by 17.6% and 6.9% (ship: 32.8%, 13.6%). That is K's hit path, untouched here.

2. **The half-built `Line` is avoidable.** `minimum_line_width` reads only `bytes` and `used`, and `intrinsic` already holds `start` and `end`. Return the unit and float widths, then call `minimum_segment_width` directly. That is worth a separate sync driver.

3. **"Nothing later changes width" is asserted, not checked.** `slot.glyphs.is_empty()` stays a live signal in `place_metrics`, and `font` is unset during alignment. Captures show zero ranges and zero placement changes, with no RTL or spaced misses. The cleanup test compares the full path to itself when queued, and empty to empty otherwise. Add differential fuzzing over soft hyphens, justification, RTL and vertical alignment.

4. **Larger waste remains upstream.** ASCII full paint makes 93,224 allocation calls against 4,136, which points at per-slot glyph vectors. Width-only still peaks at 1.4 MB, roughly 126 bytes per slot, when it needs only advances. Slots indexing one shared glyph buffer would help real painting too. Each miss also reshapes (4,123 shaper calls for 3,769 misses); until the trace lands, shaper time dilutes every percentage.

5. **Controls are confounded.** Matched bundles three changes and is itself 13% slower than ship on `width_spaced`. Widths are about 10% of the capture pipeline, so the 3% band cannot see this change end to end.

**Helping K:** forced equals regular within noise, so checks aren't the cost. Look at the `@export_abi` boundary: let Rust inline across it, return small records in registers, unswitch `rtl`, hoist the spacing products, and make one K call per paragraph rather than per break.
