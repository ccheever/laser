# LLP 0035 combined constraint lookup — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, read-only and ephemeral
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the combined probe, its measurements and proposed code generation trials in LLP 0035 and 0035.002. Rejection handling and the ID-only experiment followed this review.
**Input:** Laser-Probe.eUc4Wf/panel/probe.txt, SHA-256 eb536337971cdc21f56529cb9e6258b5abbdd00610e26c19d24e9a444f9e2821

## Independent review of LLP 0035 and RFC 0035.002

The evidence supports continued experimentation. It establishes a targeted K improvement while leaving integrated parity unresolved.

### 1. Distinguish rejection from a valid miss

**Observed.** Malformed inputs and legitimate misses return `NONE`, but only legitimate misses initialize the prepared key. The private adapter currently establishes the necessary shape invariants. Its zero initialization could conceal a future violation.

**Proposal.** Give the native boundary a distinct invalid-input status. Explore fixed-size borrowed arrays and a named `Prepared` return record in K syntax. Generate both sides from one field schema. Preserve checked entry points for dynamically sized callers.

### 2. Specialize lookup by output demand

**Observed.** Cold lookup discards the prepared key. A successful node-cache lookup also needs only the ID. The combined implementation writes all ten words before knowing whether the caller needs them. The returned ID carries no hold.

**Proposal.** Benchmark an ID-only cold probe that keeps normalized words local. For normal jobs, measure deferred materialization against recomputation on node-cache misses. Explicitly document the borrowed ID’s validity across intervening operations and test release and slot reuse before retention.

### 3. Challenge the matched Rust baseline

**Observed.** Joined Rust takes 40.89% longer than shipping Rust on misses, yet 30.78% less on edges. Its hot comparison against split Rust includes zero. The matched representation materially changes the comparison.

**Proposal.** Inspect whether Rust unnecessarily packs, copies or reconstructs typed values. Benchmark an optimized typed Rust implementation with equivalent observable outputs and ownership. Report representation cost separately from language cost, retaining both shipping and matched controls.

### 4. Separate code-generation hypotheses experimentally

**Observed.** The assembly establishes zero stores, copying and an out-of-line normalizer. It establishes neither their individual elapsed costs nor their contribution to the remaining Rust gap.

**Proposal.** Run a factorial experiment crossing normalizer inlining with output initialization, holding the split interface constant. Measure their interaction, stack traffic, code size and integrated timings. Require generated full-write verification before using `MaybeUninit`. The combined probe’s rejection path makes the same optimization unsafe without additional guarantees.

### 5. Strengthen workload representativeness

**Observed.** The hot workload’s indices 0–15 leave several dependency bits permanently clear. Locality and normalization complexity therefore vary together. Retained layout remains 5.05% slower than matched Rust [3.14, 11.52].

**Proposal.** Draw multiple stratified 16-entry hot sets from the wide corpus. Measure actual space hits, node-cache hits and prepared-key consumption in integrated workloads. Use those frequencies to prioritize optimization and retain uncertainty estimates for every primary comparison.
