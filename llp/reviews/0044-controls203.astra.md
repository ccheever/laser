# LLP 0044, Performance control with evidence — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/controls203.txt, SHA-256 0bace5472a53bec637776b2dcbcbd553843cb555562435c7ee734683b10fa48a

## Research assessment

The strongest finding is that K can report a plausible layout for an invalid program. That justifies prioritizing trustworthy inspection. The queue results establish that representation matters, but provide weak evidence for which language feature would improve performance. The draft also leaves its central question about caller costs and edit turnaround largely untested.

## Four changes essential before planning

1. **Establish what each answer certifies.** Separate provisional source facts, successful verification, emitted artifacts and runtime observations. Bind answers to the complete dependency graph, target, compiler options and relevant artifact. Test invalid entries, stale dependencies, hidden cleanup and unknown providers. Runtime agreement can expose an incorrect certificate but cannot establish its completeness.

2. **Challenge the Rust baseline.** The repeated-edge win against shipping Rust obscures losses against equivalent contiguous Rust. Specify identical capacity, growth, ownership, failure behavior, initialization and destruction obligations. Include an independently optimized Rust implementation free to choose its representation under the same contract. Charge caller-provided storage to both sides, including reservation, clearing and peak concurrent use. A fixed buffer that refuses previously successful requests changes the comparison.

3. **Investigate the measured losses before expanding storage support.** The directory copy and widening burst gap warrant experiments isolating metadata movement, count ownership and growth frequency. Compare contiguous storage, pre-reservation and batched count updates independently. K could exploit a verified exclusive loan to keep counts in registers and eliminate redundant bounds checks, provided first failure, cleanup and observable partial progress remain identical. Give Rust the same batching opportunity. Establish which operations survive optimization before attributing gains to K.

4. **Make the developer workflow an experiment.** Select a real caller and callee before planning inspection features. Measure whether a developer can identify the dominant cost, change one choice and recover trustworthy results after local and dependency edits. Include verification, compilation, linking, cache invalidation, inspection overhead and generated code size. A downstream refusal explanation alone cannot establish caller cost after inlining or specialization.

## Falsifiable success criterion

On a preregistered workload and its integrated caller, require all deliberately invalid or stale evidence to be rejected or explicitly qualified, all semantic and ownership checks to pass, and the upper 95% paired confidence bound on K/Rust elapsed time to fall below 1.0 against both Rust baselines on every primary workload, within declared memory and edit-turnaround budgets. Record unresolved comparisons separately and retain Rust wherever adoption evidence falls short.
