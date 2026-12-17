# LLP 0049.002, Linked values — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/callercode109.txt, SHA-256 bd02f997585a6afa153d56a538a023baf4b21ac83eaba6a6c74b3b4508e2305a

**No concrete false positive or blocker found in the scoped standalone caller proof.** This is a packet-only review, without independent execution or ratification.

### Proof review

- `Connected` requires exact route equality, actual reachability, containment, edit separation and successful machine execution. `compose` discharges the body precondition for every invocation. No unproved length assumption survives in the conclusion.
- `prefix` is sound. For parent length 5 and cut 2, its child lengths are 2 and 3. The short machine consumes exactly two elements from each. The original two-clip specification correctly rejects this route.
- The missing-left counterexample is particularly useful. It demonstrates a status discrepancy even after accommodating the changed dispatch specification. The overlapping-window and skipped-call controls independently exercise different obligations.
- The full schedule can read one additional left element when the right side is exhausted. That access remains permitted under the stated child-extents guarantee. The theorem establishes access permission, not identical read traces.

**Binding caveat.** The combined digest covers the generated question. `Split.spec`, its Boolean choices and the connecting proof are appended separately. Consequently, the digest alone cannot identify which dispatch specification was established. The harness explicitly selects that specification, which suffices here. Preserve that distinction in any recorded evidence.

### Rust comparison and optimization

The reported ordinary K regression is credible across both link orders. The fixed `SIZE=1024, CUT=491` leaves the left clip redundant on every timed invocation. The experiment therefore cannot establish the general cost of asymmetric clipping. Add mirrored, balanced and highly skewed cuts.

The packet omits the Rust implementation and shipping comparison. I cannot independently establish that the optimized safe Rust baseline uses equivalent inlining, call boundaries and specialization opportunities.

To compete with Rust, propagate the proven length inequality into ordinary K lowering, eliminate the redundant minimum and bounds checks, inline the update, and test reassociating wrapping addition as `b +% (r +% a)` to shorten the accumulator dependency chain. Preserve the zero sentinel, ordered stores and child permissions. Give optimized Rust the same transformations and measure both against shipping Rust separately.

No machine-body timing conclusion follows from these measurements.
