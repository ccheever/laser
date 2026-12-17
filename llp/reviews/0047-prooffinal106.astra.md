# LLP 0047.010.004, Private calls — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/prooffinal106.txt, SHA-256 907da4cfcc3d56556c99fb6133bbea5cdb022d1a228a74b7abdc7d654d8ffabb

**No demonstrable blocker for retaining the test-only control and scoped Lean checks.** The forward induction and composed `runCall` address the previous link-preservation gap within the stated projection. Exact incoming meets, missing-site refusal and independent linked-word mutations materially strengthen the evidence. The explicit refinement flag correctly limits the claim.

**Two remaining test gaps**

- The `combine` oracle cannot distinguish simultaneous flips of bit 63 in both returned registers. Modular addition preserves that flip, and the final XOR cancels it on either continuation. All 1,200 cases would pass. Add independent observations of each returned half in a fixture. The solver’s full-buffer comparisons provide separate evidence.
- The Lean mutation clearing `live[18]` fails because `umov` immediately reads `v4`. It does not isolate the continuation-clobber check. Mutate `pair.results` and both requested lists to `[64]`, retaining the exact input and write masks. The now-taken `x.high` remains live and should independently force rejection through `instanceOK`.

**Rust comparison**

The one-site results show no convincing advantage over inline K. The second Mini rows measurement regresses 1.91%. Against tuned Rust, rows cost approximately 32–34% more and integrated live costs approximately 4% more. Savings against `live_original` and `rows_rust` cannot establish optimized parity. Identify the shipping comparator explicitly. The two-site replay times cannot substitute for paired timings.

**Opportunity to beat Rust**

Specialize the first pass. The validation scan establishes zero initial `after` and accumulates all uses. Any nonzero use already guarantees change, while zero uses leave every valid merge zero. This permits eliminating first-pass old-row loads, XORs and change reductions while preserving validation, stores, pass counts and failure behavior. Recheck ownership and credits, then compare against equivalently specialized Rust including code size and integrated cost.

Keep inline K and shipping Rust unchanged. No ratification.
