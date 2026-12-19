# LLP 0049.017.011, four-input writers, second review, code review — Astra

**Family:** Astra
**Provider/runtime:** OpenAI gpt-6.3-astra via Codex CLI, high effort
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent code review of the same implementation and results of the revised four-input trial.
**Input:** Laser-Ibex3.M7rKdG/panel/rerun203.txt, SHA-256 30ec2dcb95b43ccb8c82a47c4d0a12d1b9d743fa7f7e6e4528b0b8d421844e6f

## Second independent review — `afa2d32f4`

**Correctness and language.** I found no substantive correctness defect in the supplied writers or proof. The new overlap mutation correctly distinguishes restoring 4 at address 8204 from overwriting 7 at 8208, despite identical packets and live prefixes. Both schedules reject the mutation. `NextGroup` and `batches` demonstrate reusable induction with private register state. Establishing cache validity, replay preservation and individual branch transitions remains substantial manual work.

**Measurement.** The revised rotations remove the original alignment coupling and balance every arm’s position per task. One residual limitation is that each eight-pair rotation set preserves cyclic adjacency. Each arm therefore has at most three distinct immediate predecessors within a task’s timed permutations. Position balance leaves potential carryover effects. Bootstrap intervals describe the warm, fixed corpus. Placement checks support the stated address comparisons. Register choice remains coupled to procedure order.

**Rust comparisons.** Gale is the appropriate optimized control. Contrary to the earlier review, its cancellation fast path handles almost all generated cancelling pairs at 4,096 inputs, including after the second visit’s initial pop. Retained’s disassembly confirms both stores in both modes. Volatility and changed code placement prevent isolating the cost of the extra write. Neither Rust control establishes complete ordered history. Shipping Rust remains unassessed.

Mixed integrated execution still costs 3.7–4.2% more than previous K and 0.7–1.5% more than Gale. At 17 inputs, integrated cancelling pairs cost 15.6–16.9% more than Four.

**Next experiment.** Try plain `str [x9]` addressing for both cancellation writes, eliminating zero-offset post-index writeback while preserving their order. Also test consuming the third-word pop immediately after two appends using the existing prefix composition.
