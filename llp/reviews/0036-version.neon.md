# LLP 0036.004 checked writes, revised trial — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon, no tools
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of research, proposals and source excerpts. Dispositions are in LLP 0036.004.
**Input:** Laser-Ranges.CevLgD/panel/version.txt, SHA-256 398193c071fccab0ddb1379211c500994595b7deeaf47ebecd4944da7cac0a74

**Verdict:** Approve the revised trial for isolated diagnostic measurement only; no adoption. Replacing the brittle value-pattern/`memcpy` matcher with general loop versioning over a two-statement store-and-advance body shrinks the trusted surface and preserves exact trap semantics.

**Blockers:**
1. **Vectorization risk:** In `probe.txt`, the loop-carried `written++/n++` variant (`guard8`, 1871 ns) trailed `memcpy` (`guardboth`, 1523 ns) and saved only ~13% over `old` (2146 ns). If Clang cannot vectorize the revised fast loop, integrated ASCII offsets may miss the 10% gate.
2. **ABI & trap hygiene:** The direct `usize` append binding is sound on 64-bit targets with compile-time `size_of`/`align_of` checks, but must stay gated to 64-bit targets and document `-fno-strict-aliasing`. Verify `end` snapshotting and pure value expressions reading `n` cannot desynchronize `n` from `w` before a trap.

**Ergonomics & safety:** Output-only signatures eliminate dummy inputs, and direct `usize` appending avoids relying on `Vec<u64>`-to-`Vec<usize>` reuse. Safety remains strong: `w` is tracked independently, empty/failed groups form no pointers, traps leave exact prefixes, and forced builds disable versioning. Still, `roots` is far more verbose than `roots.extend(0..b.len())`.

**Tests & Rust comparison:** Test mid-loop traps (`j > 0`), value expressions and `end` referencing `n`, `k == 0`, and `w + k == u32::MAX`, plus sanitizers and bad links. Keep the validating word-test Rust control alongside shipping/range/word Rust; keep `roots` strictly as a generality and overhead control.

**Faster K without weakening guarantees:**
- Store via `ptr[w + j]` and bulk-advance `w`/`n` on exit (or `w += j` on trap) to unblock LLVM vectorization.
- Fuse `all_ascii` with writing (or add a checked UTF-8 view) to remove the extra ASCII pass.
- Reduce branching in the general Unicode loop, where K still trails validating Rust by 12–19%.
