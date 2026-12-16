# LLP 0035 child reference reservations — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the child reference proposal, previous work counts, Rust and K source excerpts and test criteria before timing. Dispositions are in LLP 0035.
**Input:** Laser-Child-Holds.AK7BxR/panel/pledge.txt, SHA-256 ab5cebfa00d3b30f13029626e547bf9af16c3718e9050fb41897518fcdc26d80

**Recommendation — proceed to a private correctness prototype. Hold timing until the reservation and trust tests pass.**

### Correctness

- Reserve once per zero-owner transition. Reacquiring and disowning the same `Rc` while its previous cursor remains pending must create a second independent set of holds. Never infer reservation state from `owners` alone.
- Reverse rollback handles duplicates correctly if each undo entry captures the immediately preceding slot. The supplied `publish` panics on capacity refusal. Expose a recoverable result internally so rollback precedes that panic. After native publication, interruption must poison the store.
- Removing the continuation row changes capacity arithmetic. A retiring head still needs one additional cell for a continuation. Test a full ring with retirement, continuation and four inline children.
- Preserve payload FIFO through nested callback drains. One budget unit still completes one occurrence, but first publication now concentrates up to 32 lookups, assignments and potentially 32 restorations. Measure worst-case latency and stack usage.

### Trust and decisive negative test

**Observed:** The existing planner independently checks successor credit. The proposed graph loses that check for distinct continuation IDs. A ticket count establishes aggregate credit, without establishing cursor provenance.

Inject a continuation naming an unrelated, fully ticketed live fragment. The old assignment should refuse. Determine whether the candidate publishes it and can subsequently spend another job’s ticket. Document precisely which host invariant prevents this in supported execution. Reject any reachable violation.

Also force capacity refusal after reserving `[A,B,A]`. Require exact restoration of both slots and queue before retry.

### Performance and language

**Hypothesis:** Reservation relocates most directory work. Savings depend on locality, fewer completion branches and cheaper commits. Compare against optimized Rust implementing identical eager reservation, including an inlined assignment loop, alongside existing and shipping Rust.

K could win through a bounded, specialized reservation loop with proven bounds and eliminated redundant checks. Verify generated code and retain dynamic credit checks. A scoped transactional edit with fixed undo storage would improve ergonomics if manual rollback proves error-prone. No language extension is justified yet.
