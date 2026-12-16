# LLP 0038, Observing inline boxes — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the proposed observation port and preview timings. LLP 0038 records subsequent changes and tests.
**Input:** Laser-Observation.SF0vIK/panel/observe.txt, SHA-256 c5229608e1af7c99a1909c12af367a85e033d6d03371243432cea393e70f59d1

**Disposition: Do not adopt; retain shipping Rust.**
Preview medians show K trailing shipping Rust on nearly every primary layout (`nested` +31%, `single` +27%, `tabs` +20%, `hyphen` +14%) and flat-to-slower against `prior`. Final 18-pair dual-link-order runs and matched-control results are not yet present.

**Correctness, Ownership & Resumption**
- Semantics match Exact3, including outermost `opening_box` overwrite across windows and `0..0` saturating end behavior.
- Ownership and resumption are sound: `SlabView`/`edit Slice` borrows retire before any allocation, and `core::mem::replace(index, usize::MAX)` poisons the cursor so a panic mid-batch cannot be resumed.
- **Actionable:** `observe.lsrk.in` tests `i32_to_f64(r.end_decoration) + i32_to_f64(r.end_margin) != 0.0`. Replace this with exact widening integer (`i64`) addition `!= 0` to eliminate unnecessary FP conversions while remaining exact for all `i32`.
- **Actionable:** `coverage.csv` shows **0 `removed` visits** across all 12 primary and `boxes` workloads. Add benchmark coverage exercising removed-space and `CollapsedBox` paths.
- **Actionable:** Verify `boxes_observe_words.rs.in` bitmask constants are build-generated or statically checked against K so flag layouts cannot silently drift.

**K Syntax & Ergonomics**
- The `SlabView[BoxVisit]` / `edit Slice[u32]` boundary is clean and readable. **No language extension is justified.**
- Guarding `stop - 1` with `let zero: u64 = 0` to satisfy Lean is minor boilerplate and does not warrant syntax changes.
- Note that `observe_boxes` partially writes `actions[..i]` before returning `false` on non-decreasing `index` at `i > 0`; callers depend strictly on the "only read on success" contract.

**Rust Comparison & Beating Optimized Rust**
- Shipping Rust runs a single pass and skips edge/boundary work on ~90% of visits (`fresh` is 175/1,775 in `deep`, 21/219 in `nested`). The K adapter unconditionally gathers up to 8 `BoxVisit` structs, packs/unpacks bitflags, crosses the ABI for shallow 1–8 row windows, then runs a second Rust scatter loop.
- **Actionable:** Run the full `controls.py` matrix (`matched` inline/out-of-line, `uncached`, `single`) and 18-pair protocol to separate ABI, packing, and parent-caching costs before redesigning.
- **Actionable (to beat shipping Rust while keeping `no_alloc`/`no_trap`):**
  1. Move the ancestor walk and `LineBox` state updates into K over read-only box slices, eliminating `BoxVisit` materialization and the second scatter loop.
  2. Batch across multiple cells per K call rather than stopping at each cell's shallow (1–4) ancestor depth.
  3. Replace the `HashMap` fallback with a line-local epoch-stamped flat index to cut uncached lookup overhead.
