# LLP 0038, Graphemes in the line engine — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the proposed integration, tests and initial timing excerpt. The research records the later controls and tests.
**Input:** Laser-WholeText.CkTsQk/panel/together.txt, SHA-256 e411fa7452e4663422d49bc5f8042d6fcd35434d4f61ff112bd98920afde709a

**Recommendation: revise.** Keep the reproducer, but the draft's framing does not survive its own table. I reviewed by reading only; nothing was run.

**Material flaws**
- **Misattributed win.** The seven job wins over shipping belong to the line port: `k` vs `prior` is open on all eight inputs. Grapheme scanning is 0.6–6% of job time against 3–11% bands, so "none clear" is no power, not parity.
- **K loses to equivalent Rust.** Unicode steps run 22–41% slower than `matched` (same adapter, so the gap is K codegen or checks). Sync runs 29–55% slower than `tuned`, which itself beats shipping 2–4× with no FFI.
- **Understated regressions.** ASCII steps are 1.7–2.8× slower than `prior` and shipping; `matched` ties, so the batch protocol is the cost. The scalar API is 5–8× slower on ASCII, label job leans 4–12% slower than shipping, and `wide` sync requests 18,456 bytes against 32.
- **Missing evidence.** `timing.py` should emit `only` and `forced` rows, but the summary has none, so the factorial and check cost are unreported. `matches.txt` compares only shipping vs combined, so the same-line-module poll claim is unshown.

**Scheduling.** The differential test is strong (256 credits, every cancellation point) but only with `can_wait_for_shaping: true`. The uncharged `else { 256 }` branch is untested, and per-poll latency is unmeasured.

**Correctness.** I found no defect in the ASCII shortcut or retry. "No new unsafe" relocates it, though: prefix initialization rests on trusted store counting plus a runtime-checked count, and 34 of 97 sites are unproven.

**Ergonomics and syntax.** The build needs 32 ordered patches, a hand-patched binding, global `RUSTFLAGS --extern` and sed splicing. The adapter re-asserts five facts K should `ensures`. The syntax reads well; the hazards are build-injected class names, raw `10`/`13` beside `CR`/`LF`, and a duplicated SWAR block.

**Faster, same guarantees**
- Classify ASCII once, instead of `is_ascii` plus `all_ascii` per window.
- Prove prefix initialization so `resume` writes uninitialized capacity, removing the zero-fill.
- Add `requires` on `base+text.len` and `offsets.len>=quota` to hoist per-store checks, and charge fuel per call.
- Pack `History` into one word and make `step_scalar` inlinable (emitted Rust or LTO).

**Next action.** Publish the `forced` and `only` rows and diff the `resume` loop against `matched` to attribute the Unicode gap.
