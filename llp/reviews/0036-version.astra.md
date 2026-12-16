# LLP 0036.004 checked writes, revised trial — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of research, proposals and source excerpts. Dispositions are in LLP 0036.004.
**Input:** Laser-Ranges.CevLgD/panel/version.txt, SHA-256 398193c071fccab0ddb1379211c500994595b7deeaf47ebecd4944da7cac0a74

**Verdict — approve the revised diagnostic, conditionally. No adoption.** Loop versioning is a cleaner experiment than matching range values. It preserves ordinary K expressions and tests a reusable optimization without introducing syntax.

### Blockers before trusting results

- Match exact local identities, types, checked unit increment and output descriptor. Require the actual index to be the bare cursor. Reject hidden effects, including fuel charges.
- Snapshot the end exactly once. Prove `n = w` and `w + k ≤ capacity` using widened arithmetic imply representability of every increment, including the final one. Preserve value evaluation, trap ordering and final IV.
- Keep the independent publication check. For the direct `usize` binding, require target compatibility, exclusive spare storage, full-width writes and successful status before publication. Validate the roots-specific exact count, including zero. The observed release roundtrip is useful evidence about this host, not a portable guarantee.

### Ergonomics and tests

The output-only signature eliminates artificial borrowing. Roots remains substantially more verbose than Rust’s `extend`, so defer surface syntax pending evidence.

Differentially test scalar, versioned and forced builds with cursor-dependent values, trapping expressions at every iteration, a trapping end expression, zero trips, nonzero starts, short capacity, mismatched cursors and arithmetic boundaries. Compare status, initialized contents, dirty suffix, vector length, capacity and allocation identity. Include stale-link rejection and sanitizer runs.

### Rust comparison and performance

The earlier 2.15→1.52 µs probe synthesized a different implementation. It cannot predict this revision’s gain. Closing the reported 30–33% Rust-word deficit requires roughly **23–25% less K time**.

Keep shipping, range, word and validating Rust controls, paired integrated measurements and separate links. Treat physics solely as a generality and overhead control.

Inspect whether Clang can vectorize the guarded loop and eliminate redundant cursor arithmetic. If checked value arithmetic remains expensive, investigate independently proven induction bounds while retaining scalar fallback and precise traps. Preserve Rust throughout.
