# LLP 0038, Visual cells — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the first visual cell port, the proposed clipping revision and Rust comparisons. See LLP 0038 for the final changes and measurements.
**Input:** Laser-Cells.bFeIfa/panel/cells.txt, SHA-256 3af8c62266f9da3754c70709c10929eb9e36fa3f76e4553d4a035aaaccd34b6d

**Disposition: Revise.** Batching cuts `emit_glyphs` calls ~75% and beats `prior`/`solo` on general-painter cases (`justify`, `preserve`, `refit`, `tabs`), so keep iterating—do not adopt. Exact3 shipping stays Rust.

### Adoption Blockers
1. **Parity rule fails:** K loses to `ship` on 6/12 `layout`, 7/12 `one`, 4/12 `full`, and `hyphen` (+17–19%). Against `aligned`, rank-14 upper bounds exceed 0% across all 12 primary cases and `boxes` (`tabs` +4.0%, `breaks` +4.2%, `nested` +3.0%).
2. **`final/` unmeasured:** Dropping `hyphen_end.is_none()` from `single` targets the +11% `hyphen` regression but lacks timings, coverage, and traces.
3. **Stack bloat & noise:** Inlining `[VisualCell;8]` (768 B) doubled `step_batch` (736→1,472 B); shared-host repeat floors reach 9.6%.
4. **No arithmetic proof:** Lean approves `no_trap` safety, not placement math.

### Correctness (`reviewed/` & `final/`)
- **Scheduler:** Charging 3 steps/singleton and 1 for tail (`steps=*remaining+1`) preserves exact 1-credit equivalence, including `steps<3` fallback. Fragility: `visual_cell` relies on pre-incremented `visual_cursor` for `justification_end(i)`.
- **Ownership:** K loans expire before mutating `slots`/`glyphs`; singleton `Vec<Glyph>` buffers drop in the same credit. On `valid==0`, panics precede publishing earlier window cells (minor unwind divergence).
- **Numerical:** IEEE rounding, no-contraction, and saturating `i32` subtraction (exact in `f64`) match. Subtleties: `start<lo` hanging bounds can disagree with ARM64 `f64::min` on `-0.0`/`+0.0`; batching reorders `offset` vs `start` NaN failures.
- **`final/` critique:** Calling `slot.clip_source` in the singleton loop is sound but recomputes `p.flow.index(end)-1` and calls FFI `clip_hyphen` per singleton on hyphenated lines; hoist `h`/byte/source outside.

### Syntax, Ergonomics & Language Changes Now
Six `u32` flags, three length-checked output slices, `x!=x` NaN checks, and missing `elif` (`c.text==0 and c.empty!=0`) clutter `cells.lsrk.in`. Propose now:
1. **Saturating float-to-int intrinsic** (`f64_to_i32_sat`→ARM64 `fcvtzs`) replacing `raw_trunc` branches/`f64_to_js_i32`.
2. **`elif`** to eliminate redundant predicates.
3. **Compact ABI flags** (`bool`/`u8`/bitflags) shrinking `VisualCell` (96→≤72 B).
4. **Shared-length slice contracts** to discharge length checks statically.

### Rust Comparisons & Beating Both Controls
`section` shows K is 44–58% slower than `#[inline(never)]` Rust (`call`) on expanded/snapped rows (`ordinary`, `rtl`, `tabs`), isolating `raw_trunc` codegen. Conversely, `section` hides gather cost (hurting short-window `boxes`: `straight` +11%, `nested` +10%), 6/12 primary texts use the cached painter (`windows=0`), and `aligned` shares K's 96 B adapter rather than idiomatic `ship`.

Beating both controls (K guarantees intact):
1. Lower `raw_trunc` to `fcvtzs`.
2. Split `place_cells` into a branch-light `0..<n-1` singleton loop plus a tail block.
3. Pack flags, write `0..n` via `MaybeUninit` (no 768 B zero-fill), and bypass `place_cells` when `n==1 && single==0`.
4. Mark `start_emit` `#[inline(never)]` to restore `step_batch`'s 736 B frame.
5. Hoist `final/`'s hyphen lookup.

### Concrete Tests
1. **`final/` hyphen singletons:** Merged soft hyphen in LTR/RTL (cells visually before hyphen with `at>=hyphen` stay unclipped), budgets `1..=4`.
2. **Numerical edges:** Hanging `-0.0`/`+0.0`/NaN; `expansion=-0.0`; `limit` at `±2^31/64`; cell with `text=1` and non-empty glyphs.
3. **Boundaries:** `justification_end` at index 7 of an 8-cell window.
4. **Benchmarks:** Measure `final/` on isolated hardware (repeat floor <1%), separate cached-painter cases, and measure stack high-water.
