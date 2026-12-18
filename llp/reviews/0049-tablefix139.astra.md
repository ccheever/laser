# LLP 0049.015.000, Byte tables — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/tablefix139.txt, SHA-256 75371ab3717da0fc763f29524b502e1bb56293b5b5501fe8639d86ab53fbc992

**Verdict — No blocking correctness bug found in the supplied diff.** Retain the general operation provisionally, withdraw the lookup schedule, and keep Rust in production.

### Proof and compiler

- Shifted ADD correctly restricts the encoding to 64-bit LSL, reads numeric operands, and reduces modulo \(2^{64}\). High INS preserves the low half. Confirm that the upstream INS decoder admits exactly lanes 0 and 1, since `lane == 1` otherwise silently maps unexpected lanes to low.
- Table encoding, wrapped dependencies, old-state evaluation, short-result clearing and TBX preservation agree across the supplied models.
- The adjacency witness is sound for the contiguous 24-register arc. Nested substitution, reversed declarations, conflicting predecessors, writable exclusivity and read-only aliases receive meaningful coverage. Add a nested negative test where substitution creates a cycle across independently valid children.
- `lookupOrder` establishes mask construction and routing for one packet. Subsequent iterations still require a loop invariant establishing mask preservation. The stated exclusions are appropriate.

### ABI and evidence

The five-argument row ABI, group counts, pointer advances and volatile register choices look consistent. The linked-image check correctly derives Darwin section offsets, compares private bodies and sign-extends direct BL displacements. Four matching calls establish static call destinations, without establishing argument correctness or dynamic execution counts.

**Residual evidence gap.** The new question identities are separate, as intended. `objects.json` omits `driver.o`. Archive its digest, the concatenated proof unit, final executable digests and sample identities together. Add negative linked-image tests for redirected calls and altered body extent. The ignored exhaustive LLVM test needs recorded execution evidence.

### Rust challenge and decision

Lookup beats both old K schedules substantially, but loses to tuned Rust in both orders at every size. At 1920×1088 it also loses to matched `paired` by approximately 1.8–2.1%. The 640×384 matched comparison remains unresolved.

Rust’s split control uses a different tail, affecting the smallest workload. Both large workloads avoid that confound. Inspect generated Rust mask materialization, scheduling and code footprint before attributing the gap. Report storage costs alongside timings.

Stop instruction expansion for this workload under the predefined rule. The private diagnostic cannot establish selection eligibility.

Static review only. I did not execute or independently reproduce the supplied evidence.
