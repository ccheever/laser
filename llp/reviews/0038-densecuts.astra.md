# LLP 0038, Certifying every cut — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the second placement of the check, before moving the decision into construction. See LLP 0038 for the revisions and retest.
**Input:** Laser-CacheQueries.GuVRzq/panel/densecuts.txt, SHA-256 b8f411497a80203c50d12bb1a3d1a858415c03030a232c9740a357ca7a6a2fc0

**Revise the LLP, keep the experimental optimization. No language change justified.**

The density argument is sound under the stated premises. The main risk is preserving those premises across the Rust–K boundary.

- **Ownership and freshness.** `covers_every_cut` accepts any `&CachedRun`, whose public fields can invalidate strict ordering. Restrict certification to fresh construction or a private preparation-only wrapper. Add a counterexample with mutated interior offsets and unchanged endpoints. Never persist the decision across edits.
- **Correctness.** Differentially test both break loops with trimming, emergency breaks, empty flows, endpoint cuts and budget-one suspension. Inject duplicate and descending offsets precisely across 4,096-comparison window seams. Verify identical charges, prefix flags, packed breaks and edit checkpoints. Confirm the displayed test has `#[test]` in the generated source.
- **Evidence.** The 96–99% section improvement establishes the value of eliminating repeated searches. Matched Rust achieves essentially the same result. Every integrated comparison against initial and matched remains open. The plain and wide wins against shipping Rust cannot be attributed to this change. Report these distinctions explicitly.
- **Benchmark fidelity.** Show the generated `ENABLE` expressions for every variant and assert certificate invocation and fallback counts. The harness uses `new` while preparation uses `build`. Exercise both. Explain how reported paired changes relate to the displayed timing columns and label the heap blocks.
- **Next optimization.** Profile the remaining 2,289 multi-run queries. Try per-run certification during construction, retaining boundary selection and joining rules. Measure metadata costs first. Separately specialize direct and indexed rank searches to reduce branches and ABI overhead while preserving checked bounds and malformed-input behavior. Fallback queries remain substantially slower than matched Rust.

The split guards are readable and discharge the proof obligations. Improve verifier diagnostics for combined guards before considering syntax changes. Keep shipping Rust pending workload-level parity.
