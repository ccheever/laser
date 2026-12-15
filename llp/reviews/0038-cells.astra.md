# LLP 0038, Visual cells — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the first visual cell port, the proposed clipping revision and Rust comparisons. See LLP 0038 for the final changes and measurements.
**Input:** Laser-Cells.bFeIfa/panel/cells.txt, SHA-256 3af8c62266f9da3754c70709c10929eb9e36fa3f76e4553d4a035aaaccd34b6d

## Disposition — REVISE

Keep the experiment in LLP 0038. Proceed with the discretionary-hyphen revision and retain shipping Rust. The initial results justify further experimentation. Neither implementation qualifies for adoption.

### Correctness and ownership

- **Scheduler.** Three steps per fused singleton correctly account for placement, emission and exhaustion. Gathering advances `visual_cursor` before computing `justification_end`, preserving lookahead. Verify that skipping intervening `find_ends` calls is observationally harmless. Differentially test every remaining-step count from 0 through 25, especially windows of 7–9 cells ending in boxes, empty slots, text ranges and multiple glyphs. Compare phase, cursor, pending gap, credits, publications and cancellation after each poll. One-credit polling alone cannot establish intermediate equivalence.
- **Ownership.** Private scratch and expired loans before `take` are sound design choices. Invalid later rows leave the cursor and credit advanced without publishing earlier rows. Establish that panic permanently invalidates the job, or stage those mutations until validation succeeds. Test unwinding, cancellation and exactly-once destruction.
- **Hyphens.** The initial line-wide exclusion unnecessarily disables fusion. The revision shares the original clipping operation appropriately. Test merged clusters, discontinuous source maps, RTL visual reversal, multiple discretionary breaks, and chosen versus invisible hyphens across window and credit boundaries. Assert exact source ranges, including the hyphen’s own, and validate the nonzero predecessor invariant for `index(end) - 1`.
- **Numerics.** Preserve separate measured and glyph advances, operation order, saturating coordinate subtraction and gap reconstruction from stored `f32`. Compare fused and deferred paths bitwise around ±½-unit boundaries, saturation, cancellation, subnormals, signed-zero hanging-bound ties, infinities and NaNs with and without snap overrides. Require default IEEE rounding and contraction off. Site approvals establish safety only.

### Adoption blockers

Initial K loses all twelve section comparisons against inline Rust and ten against out-of-line Rust. Every integrated matched comparison remains open. Shipping regressions include hyphen layout (+18.1%) and one-credit hyphen (+18.9%). Cached-path differences cannot establish placement effects. The section named `hyphen` contains no clipping. Its fixed advances also contradict the method’s varying-width description.

Rerun correctness, coverage, memory and paired timings for the revision. Measure stack high-water, particularly given the doubled alternate-link frame. Require the stated rank-14 parity criterion on isolated hardware at both links.

### Performance and language

Profile gathering, ABI crossings, conversion lowering and publication separately. Try compact singleton rows with a separate complex tail, hoisted hyphen metadata, batched clipping, specialized unsnapped loops and compiler-proven saturating subtraction. Compare each improvement against equally optimized inline and out-of-line Rust while retaining checked loans and strict arithmetic.

Extract shared correction logic now. Propose a small `else if` syntax RFC and investigate length-coupled disjoint output views. Defer broader language changes until profiling establishes their value.
