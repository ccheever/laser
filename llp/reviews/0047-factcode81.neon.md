# LLP 0047, Compiler alternatives — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/factcode81.txt, SHA-256 d5ca8d16270ac4898767cc1644faef9a75b79c5051f210b82f991f11672ab261

### Blockers

1. **No K-side enforcement & global adapter state (Correctness/Ownership):** `construction.py` rewrites generated Rust ABI (`_checked(` → `_quick(`) to bypass validation; `caller_bench.c` keeps `lengths`, `roots`, `budget`, `called`, and `observe` in unsynchronized globals.
   *Remedy:* Keep `quick` private, require a K-checked proof/linear token before shipping, remove global adapter state, and test `checked` from Rust on `all.cases`.

2. **Diluted timing & indirect dispatch (Comparison/Interpretation):** `prepared_rows` times `g.clear(s)` (`memset`) inside the loop, distorting the 5% solver threshold. Dispatching `ARMS` via `Method` function pointers in `start`/`prepared_rows` can inhibit LLVM inlining unlike monomorphized `live_*_facts`.
   *Remedy:* Time clear and solve separately, and make `start`/`prepared_rows`/`finish` generic over the solver so all arms inline uniformly.

3. **Biased Rust controls (Comparison):** Rust is forced into K's byte-scaled `u32` offsets, fixed 256-bit `[u64; 4]` rows, and `convert` round-trip; `inputs::solve` still zips unused `x, y` when `!S`, re-scans `g.uses`, and keeps inner bounds checks in `wide`. Comparing against `live_original` omits an optimized idiomatic Rust baseline (`num_regs`-sized bitsets, RPO/worklist, `uses`-OR folded into `prepare`).
   *Remedy:* Iterate only `g.uses` when `!S`, and add an idiomatic safe-Rust control beside the layout-matched one.

### Follow-ups

- **Link-order check:** `build_driver` verifies K symbol movement (`_both_quick`, etc.) but not Rust's `wide`/`inputs::solve`. *Remedy:* Add them to `terms`.
- **Ownership tests:** `ownership()` misses `Built`-drop-while-`Fresh`-alive and mismatched-length `State` reuse (runtime panic in `clear`). *Remedy:* Add compile-fail lifetime tests and tie `State` to `Built`.

### How K Could Beat Rust With the Same Guarantees

- **Propagate construction proofs to codegen:** Attach verified invariants (aligned in-bounds offsets, matching lengths, linear `Fresh` state) to K types to elide both prelude scans and inner bounds checks—which safe Rust cannot elide without `unsafe`.
- **Fuse `prepare` facts:** Compute `uses`-OR and register width (1-word vs 4-word SIMD) during construction to drop the `scan` pass.
- **Drop adapter re-checks:** Replace `caller_bench.c`'s per-call pointer/overlap/fuel checks with direct native K calls.
