# LLP 0047.010.003, Two live values — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/twoagain.txt, SHA-256 e7b745ac62eba682cef06aa0168ca37481148e0b9b9da0bcf69f72f42081c672

**No concrete landing blocker identified.** Residual risk is adequately bounded for inspection and differential replay.

The fix correctly records implicit roots when lowering `rowaddr`, eliminating the mistaken inference that every expanded `ADD` requires a stable base. The whole-region write check remains intact, including W-register aliases and post-index writeback. Declared row constraints and independent loan-origin analysis remain unchanged.

The regression coverage addresses the important distinctions between arithmetic, explicit pointer advancement, and implicit addressing. Both register orders, branch liveness, operand-field changes, conflicting placements, and path-specific clobbers provide meaningful evidence. The reported 3,288 linked-leaf cases in each order strengthen semantic confidence.

**Nonblocking test weakness.** The out-of-range replay assertion accepts any error via `.is_err()`. Assert the specific address-bounds failure so an unrelated replay error cannot satisfy the regression test.

**Rust comparison.** The supplied Rust generator establishes an independent semantic oracle. It provides no optimized or shipping performance baseline. The 19-word leaf and placement swap establish neither speed nor parity. Compare against optimized, allocation-free Rust under the same ABI and ownership contract, separately measuring the shipping implementation and integrated costs. Include short inputs, early and late exits, sustained successful loops, paired uncertainty, and memory costs.

**Opportunity for K.** Experiment with scheduling the counter decrement between the load and zero test to hide load latency, preserving flags through the arithmetic and store. Also investigate guarded paired seed loads where supported. Preserve exact early-exit writes, wrapping arithmetic, loan checks, and bounds guarantees throughout.

Packet-only review. No independent execution, portability assessment, shipping recommendation, or ratification.
