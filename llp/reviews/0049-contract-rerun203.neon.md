# LLP 0049.017.011, four-input writers, second review, code review — Neon

**Family:** Neon
**Provider/runtime:** Google google/gemini-4-neon via OpenRouter
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent code review of the same implementation and results of the revised four-input trial.
**Input:** Laser-Ibex3.M7rKdG/panel/rerun203.txt, SHA-256 30ec2dcb95b43ccb8c82a47c4d0a12d1b9d743fa7f7e6e4528b0b8d421844e6f

**Corrections & Method**
- **New control**: `unchecked`/`uncheckedAgain` (`cmp top,third` → `cmp top,first`) are rejected by the linked image and verified in `Controls.lean` (`overlap`/`overlapAgain`, `[propext]` only) on `[1,2,3,4,7,7,4,4]`, isolating the vacated-slot history bug.
- **Arm rotations**: `paired.py` (`orders()`, `verify_order()`) and `paired.c` (`TRAIL_ORDER`) decouple arm order from source alignment via three balanced 8-rotation groups, matched across crossover pairs. No substantive harness bugs found.
- **Placement**: `positions.py` confirms 1,690 identical words across all ten comparator symbols on all four images. However, `x6`/`x7` still confound register choice with procedure order, and only `previous` K is compared at matched addresses.

**Rust Comparisons**
- Replacing the degenerate `Ordered` control with `Retained` (Gale + two volatile double-cancellation stores) is a genuine improvement; disassembly confirms both `str`s at `0x100005354`/`58` and `0x100005674`/`78`.
- With balanced rotations, K now narrowly beats `Tuned` and `Retained` on 4,096 `append`/`capacity` (0.985–0.996) and `pairs` (0.819–0.833), but still loses on `mixed` (1.006–1.031) and `n=17` integrated `pairs`/`mixed` (1.075–1.169). Notably, K also loses to `Four` on 4,096 `pairs` (1.094–1.100). Neither Gale variant proves full-procedure edit order, and shipping Rust remains unassessed.

**Language & Speedups**
- The shared induction (`NextGroup`) cleanly abstracts private register state (`w15`), though per-schedule proofs (`Four.lean`) remain manual.
- To beat optimized Rust with identical ordered-edit guarantees: (1) consume three inputs when `second == third` after an append (keeping the `stp`, advancing by one, caching `first`) to cut `mixed` reloads; (2) fuse comparison chains with `ccmp`; (3) inline `feed`+`fare` into `settle` to eliminate `n=17` call overhead.
