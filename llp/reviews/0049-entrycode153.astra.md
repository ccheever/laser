# LLP 0049.019.001, Public machine procedures — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/entrycode153.txt, SHA-256 f27b9d724492593043a7a17369fbc15832033226e825e08a5b89312a839001aa

No silent miscompile found in the supplied examples. Two evidence gaps and one qualification follow.

**High — Archive identity can diverge from proof.** `object()` verifies the archive before `replay()`. Afterwards `build()` hashes the archive without rechecking its member. Replace the archive during Lean replay with one containing a different implementation. The shown code records the replacement’s digest alongside the original proof. Reverify the archive against the proved object digest immediately before publication and bind the report to those verified bytes. This requires concurrent modification of staging files.

**Medium — Linked alias rejection is incomplete.** `entry()` checks competing `N_SECT` symbols only. An `N_INDR | N_EXT` alias whose string-table target is `_laser_deposit` escapes that scan. Resolve indirect aliases, rejecting cycles and aliases targeting the selected definition, or explicitly restrict the claim to section-defined symbols. The enclosing image parser was not supplied.

**Low — Result-store ordering is erased.** For a scalar function whose two conditional arms both return the input, `str w0,[x1]` before `cbz w0,...` can pass. Both arms then clear status and return. The trace places the result at `.done`, losing its ordering relative to the decision. Model an explicit result-write event if exact decision ordering matters. Final observable memory remains correct under the stated obligations.

**Verified by inspection:** The ten reported deposit words match the authored instructions. Branch displacement, widths, immediate masks, register restrictions, low-word arithmetic, argument layouts, first-word guards, output uniqueness and zero status look sound. Both deposit schedules and all three mix paths agree with K. The shown machine-selection path propagates errors without fallback.
