# LLP 0038 and 0038.000, rolling lookahead — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of research, proposals and source excerpts. Dispositions are in LLP 0038.
**Input:** Laser-Phases.2JR5EO/panel/rolling.txt, SHA-256 449d402925df15a08bcf5c8a57cbb9b4335aed22ae2131357db9887ac236a0d4

**Keep experimental. No adoption.** Further experiments can proceed after recording correctness, ownership and baseline costs.

1. **Checkpoint validity remains conditional.** The rolling transition appears equivalent, but `result == words.len` proves only the returned count. Test edits changing `$​(.2` (without the zero-width space) to `$(.x` across refill boundaries. Compare both saved histories and every subsequent opportunity against fresh tokenization. Document the required invalidation distance in resolved tokens.

2. **Ownership is sound locally.** The exclusive loan ends synchronously. However, `Decisions::at` accepts arbitrary streams and states, and its debug assertion checks only summary history. Bind the cache to one immutable stream and validate both predecessor tokens during testing. Record the 688-to-960-byte future growth and repeat tail-latency measurements.

3. **The encoding remains fragile.** Generate shared descriptor masks and history constants alongside class codes. Introduce named packing helpers before proposing pattern syntax or typed descriptors. Correct the obsolete bit-10 discussion.

4. **Optimized Rust wins decisively.** The completed link shows K rules 7.7–14.7% slower across all workloads and ASCII preparation 3.0% slower [1.2%, 6.3%]. Finish the second order. Profile generated branches, inlining and ABI overhead. Test an early common-letter path and reuse overlapping descriptors in both implementations, retaining all guarantees.

5. **0038.000 needs tighter regression coverage.** Each verification mode currently exercises only one cache ordering. Test both independently per mode, automate the WebAssembly emission comparison, and preserve certificate rejection on warm builds.
