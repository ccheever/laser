# LLP 0049.017.012.000, Pure conditional values — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/choiceguard231.txt, SHA-256 6130edea20243181432d804a65b924a0b795827406a1b7d371cf328435e4de5a

**Disposition — Hold for a concrete compatibility-test discrepancy.** No semantic soundness blocker found.

**High — The supplied boundary fixture contradicts the reported evidence.** In `legacy_fallback_near_the_path_limit`, `.replace("\t\tb visit", …)` pads both branches in the supplied `weight.lsrm`, including the continuation executed 64 times symbolically. I count 5,056 split steps: 64 prefix, five header/read/exit, 315 conditional updates and 64 × 73 continuation instructions. Even restricting replacement to the first occurrence gives 1,088. Use `replacen(..., 1)` and five tail copies for 1,024. Reconcile the measured artifact with this packet.

**Resolved.** Weighted traversal preserves legacy multiplicity. Both mixed modes are asserted directly. The evaluator can only refuse, and the forced-permission negative control retains independent decoding and mandatory kernel validation. Repeat all 16 manifest comparisons with the final evaluator and record peak memory.

**Rust challenge.** Benchmark paired linked readers and integrated chains against unrestricted native optimized Rust, fused Rust and any applicable shipping implementation, with uncertainty and memory costs. Pursue verified NEON masking, independent accumulators and fixed-offset scheduling while preserving ordered access events and guarded tails.

No ratification.
