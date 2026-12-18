# LLP 0049.019.005, Inline machine helpers — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/carryrev165.txt, SHA-256 335d2b4f57d06cf1b61bfe67735b14a98f9b49ea9d7a4529a362c222b01fd109

**Proceed as a bounded experiment.** Separate connections fix the dropped-use problem while permitting retry to skip the broadcast.

- Define dynamic consumption per expanded argument, regardless of repeated reads inside its helper. Reject unreachable consumers. Test a consumer-only cycle, a producer-only cycle, a bypass through a computed edge, and a loop refreshing both connections.
- Specify `.w` as low-32-bit truncation of the captured X version. Prohibit duplicate views, chained projections and implicit widening. Either W or X writes must invalidate both connections. The existing slot masks cannot establish read width. Check decoded operand widths independently.
- Retain a proof that the successful limit check makes truncation exact. Version tracking alone cannot establish that.

**Rust remains ahead on ergonomics.** Identical assembly’s positional advantage undermines short-run attribution. Compare optimized and shipping Rust across randomized placements, fresh seeds and integrated workloads. Try computing the second group’s relative prefixes independently, adding the first endpoint late. Prove overflow bounds and retry equivalence before timing.
