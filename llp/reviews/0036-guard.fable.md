# LLP 0036.003 initialized output, revised trial — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable (claude-fable-5-2), high effort, subscription and no tools
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the grapheme research, RFCs, comparison and source excerpts. Dispositions are in LLP 0036.003.
**Input:** Laser-ASCII.WDtqRV/panel/guard.txt, SHA-256 c39e61559ba6c67d08a06d9701629fdb30fe37e910ad9b4cd56f1cf6b588b639

**Verdict:** the runtime cursor is a sounder trust boundary than structural recognition. I support the diagnostic trial once the three blockers are fixed; nothing here supports adoption.

**Blockers**
1. `from_status` maps every status ≥ 6 to `Fail(n)`. Fix the cursor-trap status first: reuse an existing trap code or add a variant in the versioned binding.
2. The retention gate compares against initialized K, so passing mostly restates the 1.38 µs zeroing probe. Predeclare append K versus no-zero Rust as the informative result.
3. In the shown `SliceStore` arm, checks hang off `unchecked` and `trap_code`. The cursor guard must sit outside both, and outside the `FixedArray` branch.

**Restrictions**
- Make the IR traversal an exhaustive match, so a new variant breaks the build.
- Bind the namespace to emitter build and target as well.

**Ergonomics**
- `Ok(0)` conflates invalid UTF-8, short capacity and refusal, so the caller cannot tell whether to reserve and retry.
- Ordering violations now build cleanly and trap on data. Keep the old recognizer as an untrusted lint.
- Exact3 returns `Vec<usize>`. Check whether the `u64`→`usize` collect is elided or a 64 KB pass.

**Rust comparison**
- `push` is a weak control. Use exact reserve plus `extend(range)` or spare-capacity writes, with identical sizing.
- Fused Rust's ASCII path (`match_indices` plus range fills) is a different algorithm from K's word loop. Add a Rust port of `guardboth`.
- Recompute the sign ranks for this trial's family size instead of inheriting 15/37.
- Sweep output sizes; labels gain little from skipped zeroing.

**K speedups, same guarantees**
- Price the guard with a never-shipped unguarded append arm. It may add two compares per store and block vectorizing the eight-store group.
- Try a checked ranged store: one `index == written` and `written + 8 ≤ capacity` test per group keeps the invariant.
- Fold ASCII runs into the general loop: `advance` on the first byte, word steps after, reseed `last` on exit. Every write stays final and the cursor stays monotone, and labels and mixed text benefit.

**Tests**
- Run edges across all 24 histories.
- Miri on the wrapper with a mock native.
- Guard firing on unchecked and Lean-approved sites.
- Return check on every `Return` arm.
- A missed write form failing C compilation.
- Stale-binding link failure.
