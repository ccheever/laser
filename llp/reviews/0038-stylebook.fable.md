# LLP 0038, Styled paragraph edits — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review of the first implementation, research draft and measurements. Each reviewer received the same packet.
**Input:** Laser-StyleBook.pik5lQ/panel/stylebook.txt, SHA-256 da2a62df24dc14e0c5d2d6dd5db4296344562cc8e572b06fb2856383aec85e63

**Recommendation: revise. Experimental only; no production switch, nothing adopted or ratified.**

- **Shipping:** the −55% on `change_rich` comes from the storage scheme, not K; matched Rust gets it too and is faster still. Shipping is an easy target: `source.rs` clones every piece into unreserved vectors (15 allocations per edit); identical base/ship call counts contradict "shipping drains". Add a tuned shipping control. Costs moved: build +15%, window +10–17% versus shipping.
- **Matched Rust:** K is slower in 5 jobs, open in 7, faster in none. The gap is 0.65 ns per row at 96 and 1,024 runs: per-row code, not the call boundary. Layout wins versus shipping include other K modules, use 4 edits per sample at 1,024 runs, and are open versus matched Rust. Forced-check timings are missing; one build per variant.
- **Correctness, stale state, memory:** I found no divergence from `source.rs`. Spare contents are overwritten before any read and sit behind the `&mut` borrow. Words, spare and deleted payloads never shrink, as in matched Rust.
- **Verification:** Lean covers 55 trap/allocation sites; `postconditions` is empty, so equivalence rests on differential tests. Gaps: no atomic inlines or non-empty markers, one overlap case, one seed per size, and an unreachable Wide fallback (make the limit injectable).
- **Ergonomics and syntax:** classification is hand-duplicated between count and fill, with drift caught only at runtime; the row guard appears four times; the `end==0` sentinel and biased depth are obscure.
- **Most important retest:** `change_rich` and `change_big_rich` versus matched Rust after removing per-row overhead, with forced reported and three builds per variant.

**Improvements, none weakening guarantees:**
- One bounds check per row and block copies; prove the loop guards away.
- Fuse split detection into the count pass.
- For sorted rows, copy the prefix and shift the suffix.
- Keep full projections in Rust.
- Pass the marker count so K validates payload indices.

**Language change:** none justified; no measured authoring gain. Rejected postconditions are a verifier gap, not syntax.
