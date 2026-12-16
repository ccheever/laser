# LLP 0038, Inline boxes — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the first nested box port and preliminary measurements. LLP 0038 records the revised comparisons and tests.
**Input:** Laser-Boxes.x36hn8/panel/inline.txt, SHA-256 5ea08f8529120d32e8f7d9a3f35d00074cc3f07ec73f23dac7b6ba25bbf7c487

**Disposition**
**Reject for adoption; keep as a diagnostic experiment (ship Rust).** Preliminary timings show `fold_boxes` is +27–79% slower than inline Rust in `section` and +5.7–21.5% slower than `ship` on all 12 primary layouts. The kernel is too small to amortize FFI, gather/scatter, and zero-initialization costs.

**Adoption Blockers**
1. **Performance:** Fails parity against `ship` and matched Rust; definitive isolated, relinked, dual-order runs are pending.
2. **Equivalence:** Lean certifies 251 safety sites, not interval/fragment equivalence or generated machine code.
3. **Forced-build gap:** `boxes_steps.rs.in` was not verified under `forced`.
4. **ABI fragility:** Bitmasks (`1..16`) are duplicated across `boxes.lsrk.in` and `boxes.rs.in` with overlapping input/output values.

**Challenging the Rust Controls**
`aligned` and `call` are not true optimized Rust: they inherit K’s adapter overhead—zero-initializing ~408 bytes (`BoxPath` + `[BoxEdge; 8]`), gathering into `BoxEdge`, scattering into three arrays, and re-looping to mutate `Piece`. Conversely, `ship` and `prior` perform up to five `HashMap` lookups (`self.indices[&index]`) per ancestor, whereas the new adapter caches `key` once, masking K’s overhead in `layout`. Also, `section.rs` hardcodes `visible=true, rtl=true`, letting LLVM constant-fold `aligned`. A fair control caches `key` once and mutates `pieces.members[key]` in place.

**How K Could Beat Optimized Rust**
To beat Rust while retaining `no_gc`/`no_alloc`/`no_trap`, K must widen the boundary beyond a ~10-op/row sequential loop:
- **Lift the boundary:** Fold whole-line box observation and placement over flat slab tables, eliminating Rust’s `HashMap` lookups and gather/scatter copies.
- **Batch across cells:** Process multiple visual cells per call to amortize ABI overhead.
- **Exploit certified invariants:** Use proven bounds/non-aliasing for branchless/SIMD codegen and cross-language LTO/inlining.

**Technical Review**
- **Correctness:** Arithmetic matches `pieces.rs` (`*0.015625` equals `/64.0`). Positive `visual` indices prevent `EXTEND` when `fragment` is `None` (`next_visual` starts at `0`). Updating `*interval` before the loop is safe because the loop only reads `*content`.
- **Ownership:** Safe Rust throughout; `alias.c` confirms forced K rejects all six overlaps before writing. However, zero-initializing 8-slot buffers on depth-1 paths is wasteful.
- **Scheduler:** Passing `*remaining + 1` and subtracting `path.count - 1` preserves exact 1-step-per-ancestor preemption without underflow.
- **Syntax & Ergonomics:** `SlabView`, `edit Slice`, `facets`, and `certify` read cleanly, but three output slices and duplicated bitmasks add error-prone boilerplate.
- **Language Changes Now:** Defer major changes until asm/profiling separates gather from call cost. Worth adding now: shared ABI bitflags/enums and `out` (write-only) or equal-length slice contracts to eliminate `valid: 0` checks and caller zero-init.

**Concrete Tests**
1. **In-place Rust control:** Cache `key` once in `EmitBox` without `BoxPath`/`BoxEdge`; rerun paired, relinked, isolated benchmarks.
2. **Forced cut test:** Run `boxes_steps.rs.in` under `forced`, adding `lookup_every_cell=true`, soft hyphens, and mid-path drop cancellation.
3. **Differential fuzz:** Compare `fold_boxes` + `BoxPath::place` against original `Pieces` methods over random depths (1–32), bidi openers, `culled`, and non-adjacent visuals.
4. **Boundary & asm check:** Debug-assert `visual > 0` in `Pieces::path` and inspect depth-1 vs. depth-8 generated asm.
