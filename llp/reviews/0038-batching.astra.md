# LLP 0038, Batching short sequences — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the experimental port, LLP 0038 addition and paired measurements. The research records revisions and follow-up tests.
**Input:** Laser-Batching.VdUY0a/panel/batching.txt, SHA-256 7d264e94f0baf338ba758900523ff3c61c3a13d2075bca2efc0c5cb9aaa522a4

**Disposition — Revise LLP 0038 and retain the experimental port. Keep shipping Rust.** The short-sequence specialization is worth pursuing. The evidence establishes substantial improvements over the previous K pipeline, while attribution and adoption remain unresolved.

### Correctness and handoff

I found no reachable class or implicit-level divergence in the admitted sequences. K preserves the pre-W2 class for NSM, propagates converted ET runs before W7, and separates W7’s strong state from neutral context. AL restarts correctly become R for neutral resolution. Original isolate markers still determine grouping under overrides. Rejecting bracket candidates before reusing their payload bits is sound given the pinned table.

Clarify the malformed-input contract. K trusts first-cell parity and ignores subsequent parity bits. Indeed, the exhaustive odd-level test supplies parity only on the header. This is consistent with the host’s eligibility check, but the exported entry cannot independently establish that invariant. Document which fields are authoritative and which are ignored. Add 256 singleton ET sequences to exercise the attainable maximum return of 513.

The exclusive loan ends before suspension. A failed native call can dirty scratch, and `plan.nth` advances before output decoding finishes. The private-job discard argument therefore matters. Inject a malformed **successful** return late in decoding and verify that no partial paragraph or checkpoint escapes. Distinguish assertion failure from recoverable refusal in the LLP.

### Scheduling and storage

The eleven-credit bound holds. Speculative work deserves a sharper test. With 255 credits available, a singleton followed by a 22-cell sequence ending in a bracket can cause two rejected scans of that sequence before general packing scans it again. Measure rejected cells and bracket lookups per poll, including cancellation immediately afterward. Existing aggregate credit and cancellation checks cannot reveal this cost.

Reserve at most 23 scratch cells for scheduled jobs. Current reservation can reach 256 even on immediate rejection. The future remains 2,048 bytes against shipping’s 1,056.

### Performance and language

Shipping comparisons include earlier ports and representation changes. The chain drops from 388 calls to five and improves 42.4% over prior in-section, yet its comparison against Single remains open. Only three section and two public comparisons beat Single, with zero scheduled wins. Qualify the claim that all six previously lost to shipping, particularly for chain.

Aligned and ABI are useful kernel controls, but retain the surrounding K pipeline. Add an optimized all-Rust packed pipeline and independently vary scratch reuse, omitted N0 scans and call aggregation. Profile the short regression of 32.8% against shipping, where batching never runs. Require demonstrated parity on every primary workload before adoption.

Try verified `u32` batch cells and a singleton fast path preserving exact charges. K’s explicit loans and bounded helpers read clearly. Repeated bounds guards and the artificial outer trip limit expose proof friction. Improve diagnostics to identify missing cursor-progress and range invariants before proposing new syntax.
