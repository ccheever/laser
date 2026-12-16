# LLP 0040, Flex line packing and placement — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review of the port research, examples and measurements. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/placement141.txt, SHA-256 cb18a3d1ac5c0cd8eb3daf92d7934f10061d793c1550c18e772289807699bebd

**Verdicts**
- **Experiment:** **Revise** (keep shipping Rust; no production change or ratification).
- **Language change:** **Withdraw** the proposed host-field view feature. Current data does not justify new language syntax before fixing compiler inlining, ABI granularity, and proof coverage.

**Correctness & Contract Problems**
1. **Error conflation:** `Layout::pack` and `Layout::place` map all `LaserError` variants—including `ContractViolation`—to `UnitDiagnostic::Saturated`, disguising host invariant bugs as CSS numeric saturation. `simple_inline.rs` turns both into `None`, silently falling back to `Layout`, where they still become `Saturated`. `ContractViolation` should panic like `alignment.rs` does.
2. **Spurious trap on `single` lines:** `flex_pack` computes `free = as_i64(inner) - total` before `if single:`, trapping on extreme `total` even when `free` is unused.
3. **Incomplete preconditions:** `flex_pack` and `flex_flow` omit `axis_before`'s `PACK_EVENLY`/`count < u64::MAX` precondition, relying on an internal trap.
4. **Tag drift risk:** CSS enums are manually lowered to magic `u32` values (`0..=8`) across `alignment.rs` and `flex_axes.lsrk` without shared ABI definitions.

**Ownership Tests**
`flex_placement_failure.rs` solidly verifies owned vs. borrowed child release and preserved prior publication when `flex_flow` or `relative_offset` fails on sibling 2. Three gaps remain:
1. No test for `Layout::pack` failing on line 2+ after earlier lines populated `self.placed` (verifying `finish_return!` drains placed children).
2. No test for `simple_inline.rs` returning `None` mid-Pass-4 after allocating/attaching earlier children.
3. Production `Layout::place` embeds `#[cfg(test)]` thread-local hooks (`observe`/`reject_inset`); use an explicit test seam or extreme-input fixture instead.

**Benchmark Challenges**
- **Vs. `compact.rs` (optimized equivalent Rust):** Unfair control. `compact.rs` marks every function `#[inline(always)]`, letting rustc SROA-erase the 168-byte record marshaling and hoist invariant `FlowLine`/`FlowAxes` fields out of the loop. K pays an opaque C-ABI call per item plus uninlined internal calls (`cross_delta`, `axis_before`, `coordinate`).
- **Vs. shipping Rust:** Conflates safety with K overhead—shipping Rust wraps silently on release `i64` overflow, whereas K checks and refuses. `FlowSample::run` also clones `BoxStyle` each iteration.
- **Whole-job runs:** Inconclusive. Duplicate-stock bands of 22%–52.5% on a shared host obscure real regressions (e.g., combined `many256` at +17.2% vs. `compact.rs`). Re-run on an isolated machine.

**How K Can Beat Both (Preserving Guarantees)**
1. **Inlining & LTO:** Inline K's internal helpers and enable cross-language LTO to eliminate per-item call and marshaling overhead.
2. **Coarser granularity:** Batch a full line or container (trivially in non-yielding `simple_inline.rs`) over borrowed slices, hoisting `free`, `justify`, and `axes`—beating even stock Rust, which recomputes `Packing::justify` per item in `Layout::place`.
3. **Proof-driven check elision:** Discharge the remaining 21/59 Lean obligations so K drops runtime checks `compact.rs` must retain.

**Ergonomics**
Packing 41 fields into three flat records per child (with dummy `last_descent`/`last` in `simple_inline.rs`) is verbose and brittle. Line-level batching and ABI-exported enums solve this without host-view syntax.
