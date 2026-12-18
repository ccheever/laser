# LLP 0050.001.008, One contract through linking — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/rcrevise181.txt, SHA-256 d35b58c8e75684f138f9617a90b1ebcda436ab40b9e9fbc74ed05243786d60e7

**One blocker in the bypass test.** The revised scope and decision rules are sound for a manually linked scalar caller. The bypass can still fail before reaching the demand check.

`Caller::parse` requires exact equality between declared clobbers and the union of writes along called edges. If only the replacement uses `x9`, redirecting call two to the original leaves `x9` overdeclared. Keeping the replacement installed does nothing to that union. Use a replacement with the original’s clobber set for this control or regenerate the exact declaration and record that metadata change. Keep the consumer proof frozen. Require inspection and the application theorem to pass on the redirected image before checking the demand.

**Minor cost clarification.** For a concrete decrementing input, require an exact count or a proved lower bound above five, including `RET`. An upper bound above five cannot establish that the execution exceeds the budget.

**Rust comparison.** Give optimized Rust the same substitution and bypass tests. Separate what the signature guarantees, what tests detect, and what inspecting the linked image establishes. Allow inlining for ordinary substitution. Require a retained call only for the explicit routing demand. Otherwise a successful optimization could count as a Rust failure. The integrated deficit supplies no evidence about the cost of this particular scalar handoff.
