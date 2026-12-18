# LLP 0049.019.005, Inline machine helpers — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/inlinerev164.txt, SHA-256 c47272cdf4dc4846d0dace39978e39e28d1ede27b8b201e62a1b99ae9e9ccbdb

**No blocker to the experiment.** The revised store-base restriction closes the reassignment hole, and `sets nzcv` makes intentional flag export explicit. Require nested boundary checks to run in nesting order, even when several helpers end at the same instruction. The existing flattened flow analysis alone cannot enforce this.

**Discriminating test.** An outer `sets nzcv` helper performs `cmp`, then calls an inner `sets nzcv` helper ending in `subs`. The caller branches with `b.ne`. Accept it. Change only the inner declaration to `clobber nzcv`. Reject the outer export despite identical machine words. Restoring the earlier comparison would also be incorrect.

**Rust comparison.** Identical linked code preserves the measured losses. The shifted integrated deficit of 69–71% warrants testing an alignment prefix against equally tuned Rust, including prefix and tail costs. Shipping parity remains unestablished.
