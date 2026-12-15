# LLP 0038, Line-local box paths — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the proposed line-local walk and preliminary measurements. LLP 0038 records the subsequent fixes, controls and results.
**Input:** Laser-Paths.TmLhQ4/panel/paths.txt, SHA-256 f3bcda4fb7cee6d14587b30b053cd9aa7b5bcdf16e8c92a59ded8b4a292624c4

**Disposition:** **Retain as an experiment; keep Rust in production.** Eliminating per-cell hash lookups and path packing is architecturally sound, but preliminary data shows layout regressions of +4.6% to +20.3% vs `ship` and kernel losses vs `aligned` Rust on 9/12 workloads.

**Correctness, Ownership & Scheduling:**
Logic is sound for well-formed inputs: `outer.index >= row.index` enforces acyclicity and termination; `i32 * 0.015625` is exact in IEEE-754 and preserves border-before-margin rounding; `member()` keeps valid keys strictly below `BOX_ROOT`. Ownership is clean—only integer `member` keys cross suspension, so fragment-vector resizes cannot invalidate table indices. Step accounting (`*remaining -= path.count - 1`) preserves 1-step-per-ancestor budgets across yields. Caveat: a mid-walk failure leaves mutated prefixes in `adjacent`, relying on panic-and-drop; `PaintJob` must never be reused across `catch_unwind`.

**Adoption Blockers:**
1. **Regressions:** Layout is 4.6%–20.3% slower than `ship`; `section` lags `aligned` by up to +77.2% (`single`) and +38.5% (`deep`).
2. **Allocation overhead:** Two new `Vec`s (`nodes`, `adjacent`) add 2–192 allocations/layout and +48B to `PaintJob`.
3. **Pending evidence:** Isolated hardware, reverse-link, `direct`/`abi`, and `capture`/`boxes` runs remain incomplete.
4. **Proof gap:** Lean certifies 256 safety sites, not traversal/fragment equivalence or lowered code.

**Concrete Tests:**
1. Test `u32::MAX` box-count and `visual`/`opening_box` boundaries through `Pieces::observe`/`attachment`, not just `member()`.
2. Add a drop/poison test ensuring a panicked `PaintJob` cannot resume after partial `adjacent` edits.
3. Benchmark reused or inline-buffered `nodes`/`adjacent` against `ship` to separate allocation cost from kernel cost.
4. Profile `walk_boxes` vs `aligned`/`call` on `single` and `deep` to isolate FFI vs loop-check overhead.

**Challenging Rust Controls & Beating Safe Rust:**
`aligned` is a weak Rust control: it copies K’s 4-slice SoA staging (`keys`, `actions`, `lefts`, `rights`) instead of fusing dense-key walks directly into `place()`. Yet `aligned` beats K on most `section` cases, and `single` (+77.2% vs `aligned`, +15.2% vs `call`) exposes FFI/inlining cost; `section` also times `copy_from_slice`, diluting kernel signal.

To beat idiomatic safe Rust while preserving safety:
- **Validate once, run unchecked:** Certify `adjacent.len == nodes.len` and acyclic parent links in `Attach`, returning a validated table view so `walk_boxes` drops per-iteration bounds/cycle checks that safe Rust must keep.
- **Amortize storage:** Use an inline small-buffer or reused slab for `nodes`/`adjacent`.
- **Reduce ABI traffic:** Return a compact AoS `PathStep` slice or fuse box walks with `place_cells` across multi-cell batches.

**Syntax, Ergonomics & Language Proposals:**
Effect annotations (`facets`, `certify`, `edit`) are clear, but the 14-argument signature, 5 parallel mutable slices, duplicated `BOX_*`/`BOX_ROOT` constants, and redundant in-loop `key >= adjacent.len` check hurt ergonomics and codegen. Worth proposing now:
1. **Exported constants/bitflags and sentinel-backed option types** to remove Rust/K duplication.
2. **Length-coupled slices and validated index types** (`Idx[nodes]`) so the verifier elides redundant bounds checks.
3. **Compact AoS output structs** for narrow FFI boundaries. Defer broader syntax sugar until columns stabilize.
