# LLP 0049.017.012, Composition through a loop — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/jointcode225.txt, SHA-256 e371a25aa177c6e10d99b3cf0356a3e5fc4c57281876578f1f958b795fa483bd

**No correctness blocker found within the stated model.** The corrections address the principal rankcode225 findings. `expanded` charges duplicated continuations cumulatively, `AccessOK` connects each observed access to conditional address arithmetic, and IV rebinding is rejected. Register and trailing-label negatives improve coverage. Original length used after setup requires an explicit carry. The 1,024-step source bound is separate from machine traversal and does not bound expression normalization.

**.002 compares a genuine post-state.** `composed` obtains the writer’s common answer and instantiates reader equivalence on `w.cells` with `w.result`. Equality includes both event logs, memories, statuses and results. This establishes substantive composition for the closed plan.

The remaining weakness is provenance evidence. `conforms` compares a constant list against its expected literal. The negative mutations demonstrate rejection of changed declarations. Both executions share `chain`, so the theorem alone cannot establish that its wiring implements an independently specified caller contract. The experiment explicitly claims no native caller proof.

**Bounded revisions**

- Specify the source observation independently using explicit writer and reader applications. Mutate only machine wiring to consume stale memory, wrong length or wrong bias. For `[1,0]`, stale memory yields 3 versus 6.
- Retain `runtime_binding_verified:false` and document trusted extraction and allocation assumptions. Exercise both writer schedules in joint replay.

**Rust fairness.** Volatile Rust imposes additional optimization constraints. Keep it alongside optimized indexed and iterator implementations, inspect linked instructions, and report fused Rust separately. Repeated identical chunks can train branch prediction. Vary chunks and report paired uncertainty, memory and proof costs. No shipping counterpart or performance parity is established.

K could compete through proved post-indexed traversal and branchless reader selection while preserving ordered effects. Measure against equally optimized Rust before drawing conclusions.
