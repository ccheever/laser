# LLP 0049.017.011, restoring room after a pop, code review — Astra

**Family:** Astra
**Provider/runtime:** OpenAI gpt-6.3-astra via Codex CLI, high effort
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent code review of the same implementation and results for the layout follow-up against the submitted schedule. The separate direct comparison against batch was still running.
**Input:** Laser-Ibex3.M7rKdG/panel/reopen215.txt, SHA-256 ceba1e84de9dc8d4972c91d4f8ff387141fce347980bd4eab4a6fc7263c1449c

**No remaining correctness blocker apparent for the development replay. Runtime promotion remains blocked.**

**Trial validity.** The source diff confines the change to `refill`: invert `b.ne pair` to `b.eq pop` and relocate the unchanged pop block. Both routes retain their sizes, addresses match across swapped placements, and other K procedures retain identical words. The experiment measures branch direction and layout jointly. It cannot isolate branch prediction from instruction alignment.

**Proof reuse.** The original `align_blocks 16` and `Region.transfer` arguments survive unchanged. Outstanding regions shrink from three to two (20→20 and 30→29). The manually retargeted mutation controls were subsequently generalized and rechecked on both libraries. Credit that adaptation separately. Eligibility remains conditional.

**Performance.** Against the author’s layout, integrated 4096-input append improves to 0.804–0.807× and capacity to 0.838–0.840×. Conversely, 17-input pairs regress to 1.018–1.019× and 257-input recovery walks to 1.036–1.047×. Retain these findings. Await direct batch comparisons without chaining ratios. Require demonstrated parity across every original integrated case.

**Rust controls.** `positions.py` omits Renew from its explicit comparator listing checks. Verify its emitted words and addresses separately. Renew permits inlining, tuned Rust can omit ordered writes, and retained Rust adds volatile constraints. No shipping comparison exists.

**Next experiment.** Forward the second appended value as the cached top and increment the capped window by two after cancellation. Preserve ordered stores, ownership and progress proofs.

No ratification.
