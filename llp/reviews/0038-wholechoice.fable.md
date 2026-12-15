# LLP 0038, Selecting whole runs — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the sixteen-row candidate and first timings. See LLP 0038 for the follow-up controls and decision.
**Input:** Laser-LineChoice.ORuggq/panel/wholechoice.txt, SHA-256 e05df455ba766571c012b8566040b8de8351f9418bf53d2751d34fbcc2c4cec9

**Recommendation: revise.** The projection isn't worth its complexity; archive it as a negative experimental result.

**Measurements**
- Versus the prior K overlay, replay improves on switch, −32.8% [−34.1, −31.1], but primary captures is −10.8% [−12.0, −4.0], inside its 7.9% duplicate band: open.
- The caller never sees it: full captures +0.24% [−1.55, +1.96]. Replay is 238 µs of a 38,810 µs pass (~0.6%), so no selection change can clear 3%.
- The 7-line Rust patch wins every replay: captures +25.0% [20.3, 41.3], switch +31.5% [28.1, 36.1].
- Calls drop 10,634→4,518, but 29,365 intrinsic calls are untouched.
- Memory is identical to the prior overlay; the cleared 448-byte scratch is stack, which the probe excludes.
- "Matched" shows shipping's allocator counts everywhere, so the edit wins aren't a language comparison, and predate this port.

**Correctness and proof**
Selection looks sound by inspection: a whole run makes both `joined` results false, and one immutable borrow spans projection and use. But the test hard-codes the join flags, bypassing `check_run`. Lean covers the search model, not the prefix loop, padding or adapter, and assembly is unverified. Matched Rust passed the same 24 hashes, so K holds no guarantee advantage. Use `unwrap_or(0).min(n)` so failures fall back to `check_run`.

**Author experience**
Four copy-pasted key lines, a padding convention kept in comments, and `WINDOW`/≤4 duplicated across Rust, K and Lean. Projection exists only because a slab can't borrow nested glyphs.

**Cheaper path**
Add a ≤4-glyph early-out to the existing `cache_glyphs`, on the existing loan: all clusters in `[lo, hi)` returns the whole range. `enclosed` becomes the refinement lemma for the code it skips, with no record, scratch, window or host change. To pass Rust rather than tie, cut what every arm pays: 33,880 allocator calls building the slice list (unmeasured; helps Rust equally).

**What would change this**
- That early-out losing to projection outside the duplicate band.
- Any K arm beating matched Rust on choice_captures.
- A full-pass shift beyond 3%, realistically only via the intrinsic path.
- A proved prefix-loop and adapter refinement.
