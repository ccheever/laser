# LLP 0036.005 writer results, first trial — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of research, proposals and source excerpts. Dispositions are in LLP 0036.005.
**Input:** Laser-Writer.58xiNM/panel/results.txt, SHA-256 5c10df97fcf773a7cec12cf6e295e70cee0344ad88424b0d106ea515d875848b

**Verdict: Proceed with a bounded experiment. Keep Rust in production.** The mutation study establishes a real specification gap. It justifies testing result contracts, while leaving the case for new writer syntax weak.

### Soundness

The guarded inequalities are mathematically exact over bounded unsigned integers. The main risk lies in translating and attributing them.

- Two maximum guards make `M·S` exceed even unsigned 64-bit range. Audit every intermediate in extraction, substitution, certificate search, serialization and validation. Reject overflow explicitly.
- A Lean equivalence lemma alone leaves the Rust translator trusted. Test the actual translation against an independent evaluator.
- Require a nonempty, complete goal mapping for every clause, including both equality directions at every reachable return. Bind approval to immutable IR and function identity. A symbol prefix cannot establish certification.
- Preserve independent store counting and publication checks. A proved count says nothing about initialization or endpoint values.

### Writing K

Prefer direct indexing for full fills. For filtered writers, the three disjunctions obscure a simple requirement. Trial an explicit empty-input branch and proof by assuming each guard false before introducing large coefficients. Compare implementation complexity, proof latency and diagnostics. Report unsupported syntax separately from failed proof.

Keep the original mutation fixture unchanged alongside any rewritten writer. An early return could conceal the very defect motivating the experiment.

### Required tests

Exercise zero, one and maximum lengths, repeated atoms, contradictory clauses, missing equality halves, multiple exits, failed cutpoints, stale masks, reordered functions, direct emitter calls and forced checks. Test partial refusal, dirty spare capacity, unchanged existing elements, empty success, malformed UTF-8 and agreement between count and materialized offsets.

### Winning against Rust

The link-order reversal defeats an ASCII parity claim. Eight-slot initialization remains substantially slower. Profile cross-language inlining and batch calls, then trial eliminating redundant ASCII scans while preserving validation and untouched suffixes. Give optimized Rust equivalent opportunities. Require paired, layout-robust evidence on every primary workload and integrated callers, including memory costs. Count proof-build overhead separately.
