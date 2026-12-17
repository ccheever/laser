# LLP 0049.002, Linked values — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/valuefinal108.txt, SHA-256 584f2b4196eb1e3b86d7ed24b711b0e5c4f16d8065d02428d0c9297ba648c3e8

**Disposition — No blocker found for the scoped verification experiment.** The six positive results support the stated private-body claims. I found no concrete false-positive in `Claim` under the supplied trust assumptions. No ratification or selection recommendation.

**Concrete weakness — The differential observer can accept an invalid read.** `Refute.run` deliberately ignores `State.ok`, and `Observe.check` uses that projection. Consider changing the full paired image at PCs 6–7 to execute `ldr x6,[x1]` before `cbz x3,done`, adjusting the branch displacement. For `[0] 1 => 1 [0]`, the right slice is empty. The modified body reads outside both slices, then returns success with unchanged memory and write history. The observer accepts that result.

The universal theorem still rejects this image because `Arm.meets` requires the accumulated permission predicate. This distinction matters when reporting what the Rust differential replay independently establishes.

**Highest-return remaining test — Prove rejection based solely on access validity.** Use that mutation in Lean, establish successful decoding and identical visible projections, then prove `¬ Claim mutated .all` directly from the failed permission obligation. Repeat after one successful iteration with a longer left slice. Existing negative examples demonstrate observable disagreement. This would isolate the safety condition even when every observable result agrees. No native execution is needed.

**Rust comparison.** The optimized Rust oracle establishes concrete functional agreement. Its final buffers cannot independently establish ordered writes or access validity. Neither the proof timings nor the replay counts establish execution-speed parity. The previous 15.6–18.6% integrated deficit remains unresolved, and shipping Rust remains unmeasured here.

**Opportunity for K.** In a separate performance experiment, test computing the minimum length once and inlining the three-instruction update. That removes four dynamic link-management and call/return instructions per successful pair, alongside the redundant length bookkeeping. Then investigate overlapping independent loads within proven bounds while preserving early exit and ordered stores. Give optimized Rust the equivalent specialization and inlining opportunity. Measure both the isolated section and integrated solver against optimized and shipping Rust, with paired uncertainty and memory costs. Retain Rust pending convincing parity evidence.
