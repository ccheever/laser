# LLP 0049.017.011, forwarding facts through edits, code review — Astra

**Family:** Astra
**Provider/runtime:** OpenAI gpt-6.3-astra via Codex CLI, high effort
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent code review of the same implementation and results of the pop and read-forwarding trial.
**Input:** Laser-Ibex3.M7rKdG/panel/consume205.txt, SHA-256 7bd41ee05b3a102308e77b7568d53ce370f5582066c2e7b9a897c389bcf6c40e

**Recommendation — retain the read rule and `absorb` as private experiments.** No ratification. The final `Prefix.consume` replay remains outstanding in this packet.

### Correctness and scope

I found no semantic defect in the supplied factoring. `latest_append` correctly prioritizes the suffix, including zero writes. Missing reads remain missing absent a matching edit. `Prefix.consume` obtains both operands from replayed memory and preserves the complete history. The surviving cache is indexed by live count.

Trail explicitly requires `Areas.apart`. Ibex3 separately establishes placement injectivity, physical separation and byte permission. The shared theorem introduces no implicit non-aliasing premise or wider access permission.

The stale-top and erased-store controls are particularly valuable. Linked refusals establish image identity, while the modeled alternatives demonstrate semantic consequences. Add regression cases for unresolved symbolic aliases, repeated writes ending in zero, and missing incoming memory.

### Decision-changing measurements

- At 4,096 mixed inputs, integrated K improves 5.9–6.7% over previous K and beats both matched Rust implementations and optimized Gale.
- Cancelling pairs remain 9.7–10.0% slower than Step Rust integrated. At 17 mixed inputs, integrated K also loses to every Rust writer despite improving over previous K.
- `time.c` splits every tested size at an odd index. The pairs workload therefore repeatedly returns to an empty prefix after the boundary pop. Add even splits, persistent nonempty prefixes, varied cancellation densities and fresh input streams.
- Resample complete four-block balanced sets and collect more independent sets. Separate register routing from file order. Trail has no shipping Rust baseline.

Matched Rust emits four indexed loads where K uses two paired loads. Benchmark an optimized Rust pointer-cursor variant retaining ordered stores. Gale’s retained variant controls double cancellation specifically.

### Next experiments

Specialize sustained empty-prefix cancellation, preserving both ordered stores and falling back immediately on mismatch. Reopen the conservative capacity window after pops restore slack. Investigate eliminating private receipt materialization for short integrated calls while proving publication and ownership unchanged.

Replace proof-text splicing with typed receiving-label invariants and explicit edge obligations. Track proof-checking cost alongside the additional 48 instruction bytes and unchanged writer stack use.
