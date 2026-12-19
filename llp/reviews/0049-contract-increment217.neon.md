# LLP 0049.017.011, incremental window proof, code review — Neon

**Family:** Neon
**Provider/runtime:** Google google/gemini-4-neon via OpenRouter
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent code review of the same implementation and results after rebinding, additional controls and independent author submission. Final timing runs were in progress.
**Input:** Laser-Ibex3.M7rKdG/panel/increment217.txt, SHA-256 5e755aba8a226b1013743dc9185f32c79914c028f82e0260637954c25cae4167

**Resolved Objections**
- **Shared-proof evidence:** Resolved. `compare.py` and `record.py` verify identical proof sources (excluding quote literals) across all five replays (`verified`, `revised`, `retest`, `baseline`, `shared`), reusing 8 inherited `.olean` objects with standard axioms only (`clamp32`, `bump`, `rebuilt`, `closed`, `runWriter`; no `sorryAx`). The independent author edited only `feed.lsrm` and `refill.lsrm` with frozen library and compiler.
- **Controls & hygiene:** Resolved. `Edges.lean` adds direct `loadWW` witnesses and tests `lostPop`, `lostPair`, `excess`, and `uncapped` mutations. `CheckMotion.lean` restores a successor-sensitive control mutation (`wrongExit`). `positions.py` now pads whichever side is shorter, and `Reschedule.lean`'s stale comment is fixed.

**What to Correct / Open Items**
- Finish the two in-progress timing runs (`baseline`, `shared`) before performance claims.
- Keep claims scoped: `Eligible.lean` remains conditional on `window` and `v.len ≤ 1048576` at `batch`.
- Minor cleanup: remove the overwritten `dest = src/"data/reopen.txt.gz"` line in `record.py`.

**Challenge to Rust Comparisons**
Trail has no shipping Rust baseline. Optimized Rust (`renew`/`matched_settle`, `tuned_settle`) uses `#[inline(always)]`, allowing LLVM to fuse `feed`+`fare`, elide packets, and combine stores. Conversely, `retained` enforces `volatile` writes, over-penalizing Rust. Neither isolates K's exact ordered-write-log guarantee or separate ABI boundary.

**How K Can Beat Rust (Same Guarantees)**
1. Cache the stack top in a register (preserved across cancellation, reloaded on pop) to eliminate `ldur [x9,#-4]` store-to-load forwarding stalls.
2. Inline the 2-instruction `clamp` into update paths to remove `b clamp`.
3. Fuse `feed`+`fare` (or accumulate fare incrementally) in one verified entry, preserving every ordered write and publication.

No ratification.
