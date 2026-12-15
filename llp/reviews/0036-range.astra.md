# LLP 0036.004 checked writes, original trial — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of research, proposals and source excerpts. Dispositions are in LLP 0036.004.
**Input:** Laser-Ranges.CevLgD/panel/range.txt, SHA-256 d36826732c08b4f724ade80d57b27f7b2db78d8520ea33399bb8fdd4813415b0

**Verdict — Approve a restricted experiment, with revisions.** Keep production Rust. Test the second producer before deciding whether to retain the optimization.

### Diagnostic

The 29% CRLF improvement warrants investigation. It does not establish the benefit of `memcpy` or range recognition. The direct guarded loop already saves 19%. More importantly, mixed input improves despite never executing the ASCII fill. Code layout or measurement noise could explain part of the result. Repeat with independently linked binaries, randomized layout and dynamic fast-path counts. Inspect generated instructions before attributing gains to vectorization.

### Blockers and semantics

- Preserve fuel accounting, exhaustion behavior and trap ordering. If fuel can expire within a group, prove sufficient fuel or execute the original loop.
- Prove equivalence of successful stores, cursor updates, induction-variable exit state and untouched suffix. Widen all guard arithmetic before evaluation. Failed guards must leave the original execution state intact.
- Keep the independent publication counter authoritative. The recognizer enlarges the trusted implementation beyond 0036.003. Test malformed near-matches and differential trap states against forced scalar execution.
- Treat allocation reuse across `Vec<usize>` and `Vec<u64>` conversions as a measured implementation property. Verify pointer, capacity and allocation traffic in both directions, including empty reused vectors. Preserve exclusive ownership throughout.

### Simpler approach and ergonomics

Start with direct guarded stores and one shared cursor update. Try the temporary array only if it consistently improves generated code. For roots, `k == capacity` implies both starting cursors must be zero. Exploit that simpler case.

The output-only signature is justified independently. Rust’s `extend` remains substantially clearer. Defer syntax until the two producers establish a common abstraction.

### Fair comparison

Benchmark shipping Rust, optimized Rust range and word fills, scalar checked K and guarded K with identical sizing. Include validating Rust as a diagnostic. Measure CSS and actual solver scenes, fresh and reused storage, tiny counts, growth and empty worlds. Verify complete outputs and island assignments.

K could win through amortized checks, vectorizable consecutive stores and elimination of redundant ASCII classification through a separately verified invariant. Retain the existing parity and memory gates.
