# LLP 0038, Font fallback runs — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the experimental port, LLP 0038 addition and paired measurements. The research records revisions and follow-up tests.
**Input:** Laser-Fallback.gjaHUf/panel/fontruns.txt, SHA-256 efdfd1c3bc4dfbf110e87e43975707c849f206561edbac6cf87f38c633bef5b5

**Recommendation: Revise LLP 0038 and keep the experimental port.** Continue to the next section after recording the two-link results. Retain shipping Rust pending affirmative parity on every primary workload.

### Authoring and ownership

The immutable byte column is a good boundary. Rust owns the scripts and typed runs, K borrows synchronously, and only a scalar mask returns. Explicit loops, named arguments and wrapping arithmetic suffice. No language change is warranted.

Document the apparently unreachable guards returning zero. Zero is a valid continuation mask, so a future bounds regression could silently merge runs. Add a bridge invariant checking that a forced start always produces bit zero for nonempty input.

The future shrinks 24 bytes against prior but remains **224 bytes larger than shipping Rust**. Report both comparisons.

### Correctness and scheduling

The mask arithmetic looks sound. Each masked byte plus 127 reaches at most 254, preventing interbyte carries. OR restores differences confined to the high bit. The wrapping multiplication packs flags in ascending lane order. The sentinel’s low-byte truncation is safe because the initial mask independently forces bit zero. The detached Lean theorem appropriately limits its claim.

Budget order also looks correct. Each range is charged before validation. The first cell is charged before computing remaining capacity, and `due_chunk(n - 1)` cannot cross the next checkpoint. A 64-cell cut preserves the preceding script without introducing another charge. However, partial runs become visible in Rust storage earlier than before. Compare cancellation-time allocation and retained-run behavior against prior, alongside poll counts, request targets and residual budget.

Preserve the distinction between equal adjacent replies and equal fonts across requests. Add differential tests for:

- Empty, reversed, overlapping, out-of-bounds and mid-scalar replies, including malformed second ranges. Verify failure order and polling against Exact3. A short singleton can fail grapheme validation before coverage.
- Nonzero run origins, style splits inside graphemes, and multibyte flows at 1,024 and 1,025 cells, exercising both `Flow::index` implementations.
- Coincident script, request, mask and budget boundaries, including an oversized grapheme whose omitted tail changes script.

### Speed and comparison

Five pairs establish no parity. The overflow section is encouraging against shipping Rust (−91.7%) but **122.4% slower than fused Rust**, remaining 57.9% slower with checkpoints. Short and brackets full-layout medians regress 19.7% and 18.2% against shipping. Their near-flat prior comparisons suggest investigating accumulated integration costs separately.

Aligned Rust isolates mask implementation. Direct and fused also remove the 64-cell cap. Add capped fused Rust to separate scanning efficiency from batching overhead.

Prioritize a certified uniform-block fast path in K. Compare repeated-byte words, skip mask construction for homogeneous interiors, and evaluate returning a bounded uniform-prefix length across multiple words within the available budget. Preserve seam handling, fuel, bounds proofs and synchronous borrowing. Benchmark equivalent optimized Rust under both link orders before drawing conclusions.
