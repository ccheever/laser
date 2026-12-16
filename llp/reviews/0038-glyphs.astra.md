# LLP 0038, Cached glyphs — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the initial cached glyph implementation, two compiler proposals and Rust comparisons. See LLP 0038 for revisions.
**Input:** Laser-Glyphs.NwX8n8/panel/glyphs.txt, SHA-256 b70b5f653241e586976994733110b9de568e379218a451bd1529355551575ee6

## LLP 0038 — Keep experimental, revise before adoption

The separate cluster subtotal and visual pen are justified. RTL preserves addition order within clusters, and the cancellation tests meaningfully exercise that distinction.

- `Positions::next()` can return stale scratch after exhaustion. `finish()` silently accepts partial consumption in release builds. Enforce consumption in release or expose a bounded iterator. Test overconsumption, premature finish and empty runs.
- A final NaN advance can produce `valid=1` with a NaN final pen. Define whether validity covers emitted positions alone or the returned state. Test trailing NaN, opposing infinities, window boundaries and equal keys across adjacent runs against shipping behavior.
- The redundant RTL `break` silently returns a partial result if its invariant fails. Improve induction over decreasing unsigned bounds and verify strict progress. Preserve checked access meanwhile.

Keep the experiment provided differential correctness and ownership checks continue passing. Record performance gaps and proceed to the next experimental section.

## RFC .002 — Keep, strengthen evidence

`f32_to_f64` fits existing explicit conversion syntax. Restoring source precision in both implementations is appropriate for stored values.

The supplied Pilot test covers signed zero and literal rounding, leaving subnormal and NaN agreement untested there. Add identical bit-pattern fixtures across Pilot, optimized normal and forced C, including both infinities, maximum finite values, adjacent rounding boundaries and negative subnormals. Assert finite result bits and NaN classification. Reject zero arguments too.

Keep conditional on agreement and absence of conversion buffers. Preserve the explicit limitation on Pilot intermediate arithmetic.

## RFC .003 — Revise, retain isolated trial

`SlabView[Glyph]` economically reuses existing borrowing syntax but suggests a slab stride ordinary records lack. Document that distinction and improve diagnostics to identify the offending field or parameter mode.

The supplied compiler test inspects Rust wrapper text without executing it. Compile and call the generated wrapper. Verify alignment, offsets, stride, mixed-width padding, both sibling-header inclusion orders and unchanged IBSL layouts. Exercise empty slices, oversized lengths, attempted escape and overlapping mutable loans. Withdraw the trial for any unsound acceptance or ABI mismatch. Resolve nominal Rust type compatibility before adoption.

## Performance and adoption

Eight section losses against inline Rust and six shipping losses each in layout and one-credit scheduling block adoption. Walk gains remain unattributed because all comparisons against prior are open. Section shipping labels duplicate reconstructed Rust.

All four section wins are RTL. Cross direction, length and cluster distribution independently. Benchmark shipping-style indexed Rust alongside `chunk_by`, with identical optimization opportunities.

Profile fused boundary discovery, short-run specialization, cross-language inlining and verified saturating conversion lowering. Preserve summation order and loan guarantees. Measure stack, code size and heap.

Require prespecified equivalence margins and paired uncertainty establishing parity against both optimized equivalent and shipping Rust on every primary workload across layouts. Open comparisons cannot establish parity. Keep shipping Rust.
