# LLP 0049.017.012.000, Several source steps per visit — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/groupdone230.txt, SHA-256 dcd7b46af1872f1ea35ce0140786403e3618a2ced110e39fcf403e463b34f865

**Verdict — No remaining code blocker identified** in the supplied diff against `6171b7474`.

**Soundness.** Retaining `follows` for singleton carries resolves the earlier compatibility regression. Pre-normalization addresses XOR-zero ordering. The grouped proof preserves natural remainder equality, strict progress, ordered memory events, sample stability and arbitrary physical carry decompositions. Rust and Lean now agree on positive-immediate guard eligibility and flag consumption. The theorem remains limited to modeled execution.

**Nonblocking test gap.** The eight-doubling integration test exercises the fallback, while `Group.same (doubleExpr 7) …` bypasses `Group.sums`. Reintroducing singleton padding could therefore escape both tests. Add a kernel assertion that plugging seven doublings through `Group.header (Group.sums 2 [(0,[2])])` stays within budget. Extend dirty-upper-half execution to the new grouped entries.

**Rust comparison.** The four-way reader beats matched narrow Rust but takes 2.66–2.70× the unrestricted iterator time. The combined chain takes approximately 1.38× iterator time and 1.02× ordered Rust time. Writer parity also remains unestablished. Rotating arm order preserves most predecessor relationships. Randomize balanced execution orders for subsequent measurements. No shipping equivalent is established.

**Next experiment.** Rotate the stride writer to eliminate its unconditional backedge branch. For the reader, prove pure conditional contributions separately from control flow, allowing ordered loads followed by NEON masking and independent wrapping reductions. Preserve exact sample order, bounds and scalar tails.

Keep grouping and guards experimental. No adoption or ratification.
