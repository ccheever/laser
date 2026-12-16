# LLP 0038, Walking cluster boundaries — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the K walk and CSS context, Rust comparison, experimental evidence and safety limits. LLP 0038 records the outcomes.
**Input:** Laser-Boundaries.Y5cYAt/panel/sweep.txt, SHA-256 862f25564076c8778f2c9210a580bcc3b70a7e0a5d4bcec9cea37fa803546f8a

**Keep the bounded traversal for continued experimental porting. Revise the adapter and benchmark controls. Retain shipping Rust for production.** No language change should block the next section.

1. **The optimized Rust comparison understates the competitive target.** Aligned Rust implements `step` through a one-element array and `decide`, while K calls `transition` directly. Verify inlining and generated code, then benchmark Rust calling its scalar transition directly. Direct Rust also changes tables and decision batching. Cross the old and new CSS implementations with both traversals to isolate costs. K loses 13/17 line workloads against direct Rust and eight against aligned Rust. All 17 integrated comparisons against aligned Rust remain unresolved.

2. **Address redundant staging first.** `walk_batch` prepares up to 35 descriptors, 33 starts and 32 cuts for 32 charges. Ordinary one-token-per-cluster text typically consumes roughly half those staged tokens. Measure descriptors prepared per token consumed. Try reusing descriptors produced during tokenization, narrowing staged prefixes using proven bounds, and specializing verified one-to-one runs. Preserve exact charging and callback order. Unbroken walk costs +27.1% against direct Rust but only +0.1% against aligned Rust, making shared traversal overhead a strong suspect.

3. **Strengthen the merge contract.** The 117 approved safety sites leave semantic progress unproved. Add a small exhaustive differential model covering credits 1–32, carried boundaries, equality, absent lookahead and valid zero decisions. Check monotonic consumed prefixes and both checkpoint states. Inject style callback panics and compare remaining work against the previous loop. The cancellation tests do not exercise unwinding. Keep Rust ownership and synchronous loans as designed.

4. **Recover cheap CSS paths.** `edge_kind` performs two paged lookups even for ordinary ASCII pairs. Benchmark a verified ASCII table path. Restore policy gating before `words.binary_search`; the current adapter probes even under `NO_WRAP`, `ANYWHERE` and `BREAK_ALL`. Measure independently, since the walk benchmark supplies no dictionary hints.

5. **Improve ergonomics without expanding K yet.** Named arguments make `transition` readable. Packed counts, validity tags and overloaded bits remain error-prone. Generate typed packing and decoding helpers from the shared wire definition. Measure actual stack usage alongside the 660 scratch bytes and 3,072-byte table increase.

Proceed with the next ownership boundary given the reported correctness, ownership and baseline evidence. Keep these gaps in the LLP. Require positive per-workload parity evidence against optimized and shipping Rust before adoption, including the unbroken job regression of 4.9% and 6.9% across layouts.
