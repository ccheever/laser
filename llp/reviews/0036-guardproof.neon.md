# LLP 0036.005 writer results, revised trial — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon, no tools
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of research, proposals and source excerpts. Dispositions are in LLP 0036.005.
**Input:** Laser-Writer.58xiNM/panel/guardproof.txt, SHA-256 6a02769c90b1dc42f1442cf0da922a898a7efa6910132262c13e74b47b19ed21

### Correctness & Blocking Issues
1. **Mutation control bypassed.** Adding an explicit `if text.len==0` early return lets `Guarded` prove the empty-input clauses, but makes the original mutation (deleting the main loop’s final `n+=1`) dead for empty text and vacuously satisfied for `text.len>0`. It verifies the new special case, not the loop exit.
2. **`Guarded` brittleness and aliasing.** `flatten` demands the terminal last (rejecting `result<=1 or text.len>0`) and rejects `>` terminals. If `LinIneq::from_terms` overwrites instead of summing duplicate keys, aliased atoms (`result>0 or result==0`) are unsound.
3. **IR-erasure seam.** Stripping `ensures` from a private IR copy before lowering breaks single-IR provenance and ties soundness to CLI orchestration.
4. **Verifier fragility.** `requires text.len==0` broke cutpoints and dropped approved sites (44→18), signaling brittle proof search.

### Ergonomics & Rust Comparison
Writing three order-sensitive `or` clauses—and rewriting control flow with an explicit empty branch—is heavy friction for a narrow fact. Rust still wins on `roots` (+52.7% K overhead), non-ASCII, and reordered-link ASCII, while owning `Vec` capacity and error handling.

### How K Can Win
K’s edge is **machine-checked boundary guarantees Rust lacks without `unsafe`**: `no_alloc`, safe write-only prefix publication into spare capacity, and path-complete postconditions (covering non-empty exits too), not zero-length workarounds.

### Simpler Alternatives
- **Separate refusal from count** (return an explicit status/error rather than overloading `0`), removing the ambiguity driving this RFC.
- **Add a native guarded rule in Lean** instead of Big-M `i128` encoding, and have the emitter ignore verified `ensures` rather than mutating IR.

### Decisive Tests
- Inject the original final-`n+=1` deletion into the rewritten `boundaries`.
- Test aliased atoms, reversed `or` order, `c=u32::MAX`, and an early `return 1` omitting `offsets[0]=0`.
- Re-benchmark ASCII codegen with the added early branch.
