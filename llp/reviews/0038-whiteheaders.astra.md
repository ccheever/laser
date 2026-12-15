# LLP 0038, Borrowing item groups — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the experimental port, LLP 0038 addition and paired measurements. The research records revisions and follow-up tests.
**Input:** Laser-WhiteHeaders.wl3nDJ/panel/whiteheaders.txt, SHA-256 fdee3e54439e9921ee151fe66db168986e99f38beaa22d1fecc6032a27d241ca

**Recommendation: revise.** Keep single-source replay and continue the grouped-reader experiment. The pilot establishes a promising improvement for fragmented text and a substantial regression for atomic-heavy text. Neither warrants adoption.

### Correctness and ownership

- **Provenance.** `single_text` is defensible because `append` invalidates it before mutation and `push_text` restores it only after completing the first insertion. Document that invariant for future mutators. Differentially test cloned, cached and subsequently edited inputs, including recursive empty-inline insertion and interrupted construction. The existing Rust reference already uses `iter()`, so bypassing the cloning cache cannot explain the improvement over Prior.
- **UTF-8 and items.** Group admission assumes contiguous byte ranges, valid scalar boundaries and byte-preserving text source intervals. Assert these invariants in debug builds. Generate exhaustive scalar-classification comparisons against `push_text`, including explicit bidi controls carrying whitespace or U+FFFC. Reject malformed UTF-8 and split scalars transactionally. Preserve arbitrary nontext source intervals.
- **Atoms.** Admit both atomic tags explicitly, pass `places`, and require exactly one replacement scalar per atomic header. Publish each payload at its actual raw index after successful decoding. Exercise multiple atoms per group, both transparency policies and neighboring box rewrites.

### Scheduling and verification

Reserving bytes plus headers and charging actual scalars plus headers looks sound. Equal poll counts and residual credit cannot establish identical suspension points. Compare logical cursor, pending header, raw/output prefixes, edges and atom indices at every checkpoint. Preserve CRLF’s skipped style lookup, failed-probe charges and short-circuit box failures. Test competing source and style failures around cuts.

`white_next` can still scan a million transparent rows within one charge. Measure worst-poll latency separately from amortized throughput. Cancel owning jobs at every cut and verify release counts and retained memory after draining.

The Lean count bound leaves output contents, header correspondence, state preservation on rejection and ABI fidelity unresolved. Add relational postconditions. The `item.end` local-binding workaround deserves a minimized verifier regression test. Typed loans work well, although numeric tags, packed words and repeated bounds guards obscure intent.

### Performance

Accent Section improves 23.6% against Prior but trails Aligned by 3.9%. RTL trails Fused by **39.4%** and Earlier by **50.1%**. Full remains inconclusive. Aligned benefits from trusted UTF-8, Valid isolates validation, and Fused exposes avoidable marshaling costs.

Preflight two items before initializing 2,560 bytes of scratch. Profile actual initialization, group occupancy and boundary crossings. Try small scratch tiers, verified ASCII runs and direct bounded row publication. Give optimized Rust identical eligibility and atomic handling. Repeat paired measurements across both link orders, including stack, heap, cancellation and build costs. Keep shipping Rust and record unresolved gaps in the LLP.
