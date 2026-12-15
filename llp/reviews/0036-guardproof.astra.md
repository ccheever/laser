# LLP 0036.005 writer results, revised trial — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of research, proposals and source excerpts. Dispositions are in LLP 0036.005.
**Input:** Laser-Writer.58xiNM/panel/guardproof.txt, SHA-256 6a02769c90b1dc42f1442cf0da922a898a7efa6910132262c13e74b47b19ed21

**Verdict — proceed with the experiment. Block publication pending three checks.**

1. **The original mutation remains unresolved.** The probe adds an empty fast path, changes the capacity guard and mutates both functions together. Deleting the original final increment now bypasses the empty case entirely. On nonempty input, the proposed clauses permit zero or an undercount. Repeat all 30 mutations against the revised writer, mutate each function independently and report which failures certification catches versus runtime checks and output tests.

2. **The bounded translation looks sound for u32.** The extractor is incomplete by design. It needs one disjunct independently provable at each return, so a merged branch can defeat a true contract. Prove equivalence in Lean, including repeated atoms, guard/terminal identity, zero and maximum constants. Differentially test small exhaustive domains, both equality directions and returns requiring different certificates. Confirm weighted goals never enter caller hypotheses or ordinary optimization.

3. **Publication remains un demonstrated by these probes.** Exercise the actual CLI through native execution. Reject missing equality halves, unsupported sibling clauses, wrong function identities, stale masks and failed warm rebuilds. Compare forced checks and deletion choices against annotation-free identical bodies. Report each checked source clause. A count alone obscures attribution.

**Ergonomics.** The lower-bound clause makes authors encode implication backwards. Keep the narrow experiment, but compare a diagnostic rendering such as “empty text with available capacity requires one endpoint.” Prefer the explicit empty branch over changing entry assumptions.

**Performance.** Existing timings predate the new branches. Measure proof time, object size, memory and paired integrated latency across link layouts against equivalent validating Rust and shipping Rust. Try a single-pass ASCII block scan that transfers exact grapheme history into Unicode fallback, preserving prefix and refusal checks. Give Rust the same algorithm. For roots, test cross-language inlining to isolate call overhead. Keep Rust until every primary workload establishes parity.
