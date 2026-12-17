# LLP 0049.012.007, Observed results — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/observecode128.txt, SHA-256 4f0da829787b08c82d41283f70ed7eaa4a3bbc96c4e5b3a5cd80f04615e413e6

**Independent review — no ratification**

- **Raw equality.** I found no direct leak. `sameBranch` quantifies both arms outside the bound word, and Lean checks the actual decodes and layout. Add negative tests comparing the raw helper as a root, returning the word through a record, and carrying it into the next loop iteration. Include a consumer with both an eligible test and an escaping use.
- **Replay regression.** `compare.rs` changes simplification and replaces `rfl` with `with_reducible rfl` whenever candidates exist, even if no observation fires. An unrelated eligible helper can therefore break an existing proof. Test this explicitly and retain the original proof path as a fallback.
- **Search complexity.** The global 32-theorem budget is consumed by reachable helpers before checking whether their consumers match. Earlier roots can starve later comparisons. Permute root order, exercise 33 candidates, and prioritize actual conditional uses. Measure replay heartbeats, elapsed time and peak memory.
- **Coverage.** Receipts establish theorem availability only. Require evidence that the intended root used the theorem. Negative tests accepting generic Lean rejection can pass on unrelated elaboration failures. Check the failing declaration and add end-to-end omitted-lane and wrapping-cancellation cases.
- **Generalization.** Input multiplicity unnecessarily distinguishes `a | a` from `a`. A deduplicated nomination key could broaden coverage while retaining decoded Lean proofs.

**Rust comparison.** The passing packet establishes no performance advantage. Benchmark matched widening, independently optimized Rust including `umaxv`, and shipping Rust on paired live workloads. K could win by retaining SIMD predicates across consumers and reducing scalar transfers, subject to exact machine proofs, unchanged failure and fuel semantics, and measured integrated costs. Keep Rust in production.
