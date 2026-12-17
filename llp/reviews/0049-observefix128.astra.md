# LLP 0049.012.007, Observed results — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/observefix128.txt, SHA-256 86ce326e3c3bfc7321c2f2003e0d92d988db5df4bf49da0a2190933de972442d

**Independent review — no ratification**

- **Raw equality.** No direct leak found. `sameBranch` keeps both arms independent of the bound word, and Lean checks layout and decoded expressions. Add a mixed-use negative test where one call passes the zero test and another exposes the same helper through loop state or a public raw root.
- **Replay regression.** `observer.lean.in` rolls back the entire prepass if `done` fails, losing successful observation rewrites. The fallback omits observation lemmas and still restricts `rfl`. Test a caller requiring both observation and regrouping, plus an unchanged exact comparison with an unused candidate. Preserve successful rewrites and retain the original exact proof path.
- **Bound coverage.** The oversized test constructs 512 totals, exceeding the 64-node traversal budget independently of the eight-total limit. Test eight and nine totals within 64 visits, including actual Lean replay at eight. Measure heartbeats and peak memory.
- **Search reliability.** The global 32-theorem budget remains root-order dependent. Permute 33 candidates and verify explicit reporting of skipped comparisons. Receipts still establish availability only.
- **Generalization.** `follows` misses boolean temporaries and harmless intervening statements. Add end-to-end omitted-lane, wrapping-cancellation and mismatched-layout negatives.

**Rust comparison.** Neither instruction count nor passing proofs establishes speed. Compare matched widening, independently tuned `umaxv` and shipping Rust using paired live workloads, linked disassembly, allocations and uncertainty. K could eliminate repeated scalar transfers by sharing proved SIMD predicates across consumers while preserving each decision, failure and fuel boundary. Keep Rust in production.
