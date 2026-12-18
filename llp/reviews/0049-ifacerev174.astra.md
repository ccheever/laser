# LLP 0049.017.010, Composing verified programs — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/ifacerev174.txt, SHA-256 8e2f5b8e83d0c6b621cbbeff4c987bf537fe23c4bd554bba4e059cb65c54b39f

## Verdict

**Proceed with both experiments after tightening three acceptance tests.** The revised scope is credible. The new rank-48-versus-0 witness materially improves the evidence for linked execution. Carry/spill replay and timings remain pending. Neither an empty intersection nor an unsupported export should stop the independent trials.

## Ranked fixes

1. **Define what proves consumption of the second result (.002, .004).** `Goes.invoke` establishes execution, and `Cpu.back` clears the semantic result marker. Neither establishes which value subsequently feeds parity. Require a continuation theorem over independently varied admissible return channels, instantiated with the actual second leaf execution. Include a schedule that calls both clamps correctly, discards the second result and recomputes it. It should satisfy the mathematical and target demands while failing a structural consumption demand. Specify that distinction before collecting results.

2. **Bind publication to the particular return (.001).** Storage identity, offset and extent are identical across retries. Even heap equality can recur. Index publication by the call’s returned relation and current borrow, with an explicit rule for transferring facts across disjoint edits. Test a failed retry that leaves the entire destination bitwise unchanged. The historical scalar survives and current publication fails. No runtime generation counter is necessary.

3. **Make the instruction transfer control genuinely equivalent (.003).** The supplied leaf `.copy` takes the low word, whereas caller `mov` accepts X registers. Leaf `.shr` uses a variable shift modulo 32, whereas caller `lsr` accepts immediate shifts through 63. Establish an exact common operation or state the restricted equivalence precondition. Otherwise the proposed control already changes semantics. Conditional select also introduces a flags input and deserves a separate result.

4. **Protect quotation independence (.000).** Require an inhabited provider law at the claimed fuel values and a concrete reachable counterexample for each removed guard. Retain the old transcription as a differential control. A shared exporter error can survive both substitution and definitional equality.

5. **Strengthen replay invalidation (.005).** Change a dependency’s computational definition under the same name and type while preserving the printed axiom set. Require the affected downstream equality to fail exactly as in clean replay. Count the complete transitive rebuild.

## Rust and performance

The research draft correctly separates shipping Rust. The remaining comparison confounds table representation and inlining. Cross both factors independently in K and Rust, then compare direct observation, guarded reload and fused implementations under identical scratch effects, error precedence and ownership obligations.

K’s strongest additional opportunity is a capacity-specialized decoder. When `pcs.len ≥ code.len`, positive instruction widths establish sufficient output capacity throughout the walk. Prove that once, eliminate redundant capacity checks, retain the previous PC in a register and preserve every partial write. Give Rust the same specialization. Measure short-output regressions and integrated costs separately.

**Keep Rust in place.** These trials can establish useful design results even if every runtime comparison loses.
