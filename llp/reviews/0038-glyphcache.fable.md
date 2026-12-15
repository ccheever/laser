# LLP 0038, Shaped run cache — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the initial cache port, tests, timings and proposed port review guidance. The research records the subsequent controls and changes.
**Input:** Laser-GlyphCache.0j3gBR/panel/glyphcache.txt, SHA-256 a27dd57335828682e08c438938234f92ff0047598a2dcebaca13f28dce58d327

**Read-only assessment; nothing run.** 0038 section: revise. Its performance attribution: withdraw. 0034 subsection: keep with one addition. Not a ratification.

## Correctness

`cache_policy`, the `SafeBits` fill, window charging and heap peaks trace to the original; suspension points are preserved. Risks:

- `return 0` is both failure and a valid answer in `cache_rank` and `cache_compact`, so `no_trap` is bought with fail-silent paths: a plausible wrong span or dropped clusters. Prove them unreachable and delete them, or return a distinct failure.
- Six `.unwrap()`s and two `assert!`s reintroduce panics outside the certificate. State what `Err` means. If fuel, bound it for the 4,096-row window, which no test reaches.
- `assert!(!work.due_chunk(..))` hides the charge inside an assertion. Bind it first.

## Rust comparison

Neither direction is like-for-like.

- **Build:** prior ≈ ship, so "optimized Rust" still charges per glyph inside an async loop. The gain coincides with windowed charging and 64-flag chunks, written in the adapter and never given to Rust.
- **Query:** the extra cost is about 7.5 ns per pair at 18 rows and 17 ns at 2,048. It tracks search depth, implicating the loop body, not the crossing. Forced ≈ unforced rules out emitted checks. Merging the two calls helps Rust equally.
- **Jobs:** every K-vs-prior row is open, so wins over ship belong to the earlier overlay. `label` leans slower.

## Faster K, guarantees intact

- **Author control:**
  - Separate table and glyph searches, dropping three mode flags and the empty slice.
  - A single-exit `while n>1` loop with `base+n≤len` established once, removing in-loop guards.
  - One entry per line decision that tests hyphen and joins first and, in the direct layout, reuses the hit index for the glyph span.
- **Broadly warranted only if it recurs:**
  - A library `partition_point` verified once.
  - Coalesced fuel for statically bounded loops, if disassembly shows it per probe.
  - Field reads directly on `rows.at(i)`.

## Falsifier

Give Rust the adapter's windowing and chunked mask, with no K. If it matches K's build times, the port's only resolved gain is not K's. For queries, a single-exit K search still trailing same-algorithm Rust would put the gap on the compiler.

## 0034

Sound. Add symmetric restructuring of the reference as a required control. 0038 keeps no naive K baseline yet.
