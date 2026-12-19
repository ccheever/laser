# LLP 0049.017.013, Checking callers — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/concrete237.txt, SHA-256 1a1fc9e63ffbc5d8b39100c1240e0f9e7b1a2904ac3b4f69e9568017db103845

## Independent re-review

**Correctness blockers:** I found no concrete false acceptance in the supplied code for the narrow modeled Lift selection claim. Machine differential testing remains outstanding.

- **Encoding and control flow.** The BL opcode, signed word displacement, PC origin and exact helper-start lookup agree. Lift’s three calls have displacements `+15`, `+15`, `+9`. The frame constants and UXTW-scaled word accesses look correct. The atomic exit closes the previous interior-entry gap.
- **Memory and ownership.** Root-specific edit checks, shared W/X register keys, clobber invalidation and header liveness protect the modeled loans. The reload observes updated memory. Physical separation, initialization, frame exclusivity and address validity remain external obligations.
- **Proof boundary.** `contractsSound` establishes useful independent W-register refinement. `equivalent` includes that result alongside plan equality. However, `executeLeaf` receives its return PC directly, and the caller still constructs summaries and continuations symbolically. Neither theorem independently establishes BL installation of LR, physical RET behavior or caller instruction execution. The revised scope accurately acknowledges this.

## Advice before extending the claim

Add direct encoded-word mutations targeting the second exit instruction, helper interior, non-LR RET and altered UXTW scale. Exercise actual linked executions with canaries, conditional calls and reordered leaves. The packet omits `decodeDecision` and `Quad.decode`, limiting independent assessment of decoder overlap.

## Rust comparison

Optimized Rust can inline all three calls, forward the stored difference and potentially vectorize the reduction. Disabling vectorization alone leaves substantial asymmetry. Inspect emitted instructions for each baseline and report strict-trace overhead separately. No shipping Rust comparison exists here, so draw no shipping-performance conclusion.

For K, schedule the remaining-count decrement between the store and reload, advance the index immediately after the reload, and tune helper placement. These preserve ordered observations and ownership while potentially hiding latency. Measure paired whole-kernel timings before claiming improvement.
