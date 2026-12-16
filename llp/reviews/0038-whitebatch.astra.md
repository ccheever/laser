# LLP 0038, Reading across text items — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the experimental port, LLP 0038 addition and paired measurements. The research records revisions and follow-up tests.
**Input:** Laser-WhiteBatch.t6hnwe/panel/whitebatch.txt, SHA-256 cab2f4d6822291c7cd535c7fabad8f1742f1e5fc75272e4b8496973fbc4239bd

**Recommendation — Revise and retain as an exploratory pilot.** Batching addresses a demonstrated bottleneck. The preliminary overflow Full result improves 49.9% against Prior and 18.3% against Earlier. That justifies continuing the experiment. Rust parity remains unresolved.

### Correctness and ownership

The provenance rule is convincing for the mutations shown. Empty pushes preserve eligibility, explicit pushes invalidate it, and cloning preserves independent histories. However, `single_text` depends on every future mutator remembering this invariant. Centralize invalidation in `append`, restore eligibility only after successful construction, and test cached views, part boundaries, clones and interrupted construction.

`TextInput::from_items` checks style existence but omits `u32::try_from(style)`. A valid oversized index could bypass `may_fail` and panic during publication before its scheduled charge. Require representability explicitly, even if constructing such a style table is impractical.

The UTF-8 window argument holds because 128 scalars consume at most 512 bytes. The duplicated classifier appears faithful, including vertical controls and discretionary hyphens. Run the exhaustive scalar comparison against actual `push_text` output, checking item boundaries, tags, source spans and charges. Preserve arbitrary explicit bidi payloads on the fallback path.

### Scheduling and verification

Phase 2 correctly represents a paid header with an unconsumed scalar. Test batches ending with both emitted rows and a pending header. Compare complete checkpoint traces, including cursor positions, failure identity and remaining credit. Poll totals alone can conceal shifted work. Preserve CRLF lookup suppression and short-circuit box failures.

Drop owning jobs at every suspension, drain releases and compare retained bytes and release counts. Measure worst-poll latency separately because `white_next` can scan arbitrarily many transparent rows within one charge.

The 846 approved sites establish limited safety properties. They leave classification, scheduler equivalence, ABI correctness and native lowering unproved. Forced checks provide a useful differential control.

### Performance and language design

CJK Section and Paid trail Aligned by 18.1% and 14.7%. Overflow Full trails Fused by 5%. Aligned already benefits from validated `str`, while K revalidates bytes. Add a matched validating Rust control alongside both optimized comparators. Complete the two-link study and report uncertainty, unchanged-path regressions, the eight-byte scheduled heap increase, stack scratch and matched Rust build costs.

Replace numeric phases and manual bit packing with named states and typed encoding helpers. Prototype a verified UTF-8 prefix loan and checked direct row writes to eliminate redundant decoding, scratch initialization and copying. Profile multibyte decoding before prioritizing ASCII specialization. Preserve exact charges and rejection semantics throughout.

Continue subsequent experiments once correctness, ownership and baseline measurements are complete. Keep shipping Rust.
