# LLP 0038, Reading across text items — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the experimental port, LLP 0038 addition and paired measurements. The research records revisions and follow-up tests.
**Input:** Laser-WhiteBatch.t6hnwe/panel/whitebatch.txt, SHA-256 cab2f4d6822291c7cd535c7fabad8f1742f1e5fc75272e4b8496973fbc4239bd

**Recommendation: revise.** The cross-item read is worth keeping as an idea, but this mechanism and its claims should not go to the final measurement protocol as written. This is from reading the supplied files only; nothing was run.

**What the numbers show**
- **The win is the batching, not K.** Against Fused Rust, the K reader is slower on cjk (+15% section, +20% paid, ranges excluding zero) and on overflow (about +8%). It is roughly level on late and editor.
- **The effect on layout is narrow.** Full against Prior improves only on overflow (−50%). Late and editor are flat, and cjk is +4.4 [−0.4, +23.8].
- **The proposed ASCII loop targets the wrong case.** The loss is in multibyte decode, which re-validates a string Rust already trusts.
- **The larger regressions are untouched.** Accent and rtl stay 13–14% behind ship and 34–41% behind Earlier on Section.
- **The noise floor is at the threshold.** The duplicate-K control reaches [−14.8, +62.5] on brackets section and sits wholly above zero on cjk paid (+3.6). `survey.py` samples 0.75/1.2 ms, not the 2/6 ms in the method.
- **Two claims need rewording.** Scratch is still 32 bytes per input byte, and memory equals Prior, so "without a paragraph-sized table" overstates. "No shipping edits" sits oddly with a new `Items` field and a store on every `push`.

**Correctness**
- **Provenance.** `single_text` holds only if every mutator clears it. Move the clear into `append`, the one choke point. `items.last().is_none()` stops meaning "empty" if `Parts::pop` is ever used; test `len() == 0`.
- **UTF-8 and items.** By my reading the 4×limit window argument holds and the tag rules match `push_text`. The classifier now exists in three places, though, and the all-scalar sweep is still planned.
- **Scheduler.** Credit and poll parity looks right. The room/prepaid/credit sequence is written out three times.
- **Failure order.** It is inherited by pre-filtering, which is fine. The new `expect` and `assert!` are release panics outside the two tested classes, with no fallback.
- **Cancellation.** It looks clean by construction, since the host owns all state and the job stays 736 bytes. No test drops a future mid-flight.
- **Verification.** The 846 sites prove bounds only. Content rests on debug differential tests of hand-picked strings; the zero-check release objects are untested.

**Friction**
- Phases and faults are bare integers.
- `tag, mode: u32` are swappable, and `WS_BREAK` and `WS_NORMAL` are both 1.
- Output is packed by hand, then unpacked and re-asserted by the host.
- Guards such as `size>4` and `paid>=256` exist only for the verifier.
- Controls are built by Python text surgery on `.rs.in` files.
- The K version takes roughly three times the lines of `rust_stream`, and matched authoring cost is unmeasured.

**Fixes, and where K could beat Rust**
1. Replace the replay with a bounded window of item headers (end, tag, style, mode). This removes the flag and the duplicate classifier, and covers accent and rtl.
2. Add a validated string loan and a proved postcondition on `decode`. Keep the bounds checks and drop the per-scalar re-validation and the host asserts.
3. Let K write rows directly into spare capacity.
4. Use 8-byte rows, or a streaming collapse, on the uniform-style path. That would undercut ship's peak heap, which Rust does not do today.
5. Add an all-Rust arm with the same batching, mid-flight drop tests, and a random differential fuzz run on release objects.
