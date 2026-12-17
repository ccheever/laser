# LLP 0049.006, Choose one shared count — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/sharedcode113.txt, SHA-256 c27c821c4812416a8e2492b4d10fbb23a3b5b1824ce410b0063965228e607605

## Independent review

**Blockers for interpreting the experiment**

- **The handwritten ABI adapters remain outside the demonstrated proof.** `Shared.connected` establishes the modeled caller contract, and byte checking establishes the selected leaf. Neither establishes that the timed adapter implements that contract. Check the linked adapter’s full-width cut comparison before narrowing, element-count subtraction, right-base scaling, register assignments, return mapping and ABI preservation. Differential-test the actual timed entries, including `cut = 1 << 32`, which catches premature narrowing that `u64::MAX` can miss.
- **Shipping Rust is unidentified.** The supplied oracle establishes a credible safe implementation. It does not establish equivalence to shipping code or its build configuration. Record that baseline separately if different, or explicitly leave the shipping comparison unresolved.

**Correctness and proof coverage**

I found no demonstrated defect in the shared-count placement itself. Physical-register reservation precedes implicit allocation, explicit W/X conflicts are rejected, and `Bounds.check` requires the exact set of views. Replay divides each byte length by its own element width before minimizing. Span inference uses each participating view’s own stride.

The paired proof retains original heap permissions and handles arbitrary incoming upper bits. The independently checked mixed proof strengthens coverage of three-way minima and interleaved accesses. Neither generalizes automatically to arbitrary handwritten listings.

Two coverage gaps remain:

- Exercise mixed-width minima through both linked entry reconstructions. The supplied mixed-width test exercises replay only. Verify the parameter-index limit before every mask shift, including index 63 and rejection of index 64.
- Test handwritten duplicate physical bindings, omitted shortest views, read-only stores and overlapping edits through the relevant rejection paths. Conditional span evidence alone establishes no ownership right.

**Performance and future work**

Keep all three proposed Rust variants. Add a noninlined safe Rust helper receiving two equally clipped slices, with clipping charged to its caller. This isolates shared-count preparation from Rust’s ordinary two-length calling convention. Inspect optimized machine code for eliminated checks and merged variants.

K’s strongest opportunity is to fuse count selection with caller placement, use a W-width zero test and decrement where verified, and eliminate redundant normalization and register moves. Preserve early-exit ordering and untouched suffixes. Measure paired whole calls across short, skewed, long and early-exit workloads, reporting uncertainty and memory costs.

No production recommendation.
