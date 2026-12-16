# LLP 0038, Paint windows — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the paint window port, measurements and Draft 0038.001. LLP 0038 and Draft 0038.001 record the outcomes.
**Input:** Laser-Paint-Windows.zqe3Aq/panel/windows.txt, SHA-256 322d30fcf31c8e96dfaca5a6bb3d0d00e4e5e9a1c4dd50078e8fa28ed5aed766

**Keep the mask optimization experimentally. Retain shipping Rust. Implement Draft 0038.001 now as a narrow verifier experiment.** The compiler change has a concrete proof benefit independent of runtime performance.

### Must-fixes

1. **Separate algorithm gains from language gains.** Hidden lines improve 52–53% against shipping Rust, while matched Rust remains 1.1–2.2% faster at the median. The inlined control also leaves little evidence of a K advantage. Preserved-space lines regress 8.8–8.9% against shipping and 5.3–7.7% against aligned Rust. Add a Rust control combining the mask with the shipping downstream pipeline. Report the six process-group ranges promised in the method and establish a separate parity criterion before considering adoption.

2. **Close the host composition gap.** The Lean theorem establishes successful return and every event bit for the emitted XOR witness. It does not establish that decoding a paid prefix preserves the first saved byte, outgoing pending state, hanging decisions or style selection. Add a prefix-composition lemma and differential host tests against scalar projection, including mixed whitespace styles, both newline settings and arbitrary window splits. Keep byte ownership in Rust.

3. **Demonstrate scheduling equivalence directly.** The arithmetic bounding `extra` looks sound. Precharging changes the interleaving of charges and cell processing within a window. The supplied edge test checks nine seeds and final accounting. Provide all 256 seeds with suspension-position traces, cancellation at each suspension, provider order and release behavior. Aggregate counts can conceal compensating differences.

4. **Strengthen the RFC’s semantic acceptance criteria.** Replacing `opaque` removes an oracle advance, potentially changing every subsequent opaque observation under the same oracle. Document the intended refinement relation and test mixed precise/opaque expressions. Use a side-effect-free eligibility check before serialization, require exact `u32` types throughout, and preserve the original fallback without duplicate certificate emission. Replay the theorem on the actual tilde witness, including a deliberately corrupted complement and nested trap-site controls. Keep XOR as fallback.

### Later trials

5. **Optimize remaining crossings and dense copying.** Preserved spaces still invoke 192 scalar whitespace decisions for 31 windows. Trial a second K mask for hanging decisions using bounded scalar facts, with Rust retaining offsets and styles. For sparse inputs, trial a contiguous visible-run copy path when both masks are zero, handling incoming pending state first. Profile restoration and output separately. Give optimized Rust the same improvements and rerun integrated timings and memory comparisons.

The current evidence supports continuing the port experiment. It establishes neither workload-wide parity nor an end-to-end correctness proof.
