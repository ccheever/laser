# LLP 0038, Revisiting inline boxes — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the proposed direct traversal and preview timings. LLP 0038 records subsequent changes and tests.
**Input:** Laser-Revisit.9Ruh3G/panel/revisit.txt, SHA-256 7b750e5e6edfc1c8f1e38275392bdd9bfa317e2a136916d8733d6433656f240e

**Disposition: Hold (keep experimental; do not adopt).**
Preview timings show K slower than shipping Rust on 10/12 layouts, full paired measurements are pending, and the design trades phase safety for a narrow per-cell FFI call (~6.5 visits/call).

**Correctness, Ownership & Resumption**
- **Unguarded dual-purpose columns:** Overloading `LineBox.last` (opening cell during observe, visual end after attach) and `adjacent` (visual end, then paint adjacency) creates an unenforced phase invariant. `attachment()` uses destructive `mem::take(&mut self.adjacent[i])` with no phase guard; a second call silently zeroes `row.last`. Enforce phase separation via typestate or distinct phase storage.
- **Ambiguous sentinel & partial writes:** `revisit_boxes` returns `count == 0` for both malformed inputs/cycles and an inactive `start` (`row.last == u64::MAX`), while mid-loop failures leave partial writes in `ends`. Poisoning `Phase::ObserveBox.index = usize::MAX` prevents resumption after panic, but `revisit_boxes` should separate error status from a normal empty stop. Using `u64::MAX` as an inactive sentinel also collides with a hypothetical `begin == u64::MAX`.
- **Missing native proof:** Lean approves 268 portable sites, but there is no native equivalence or ownership proof connecting K's `SlabView`/`Slice` semantics to Rust's ABI and aliasing guarantees.

**Ergonomics & Syntax**
- `revisit.lsrk.in` is concise (`certify no_alloc, no_trap` and `Revisit(count:, ...)` read well), but `0xffffffffffffffff` should be a named `u64::MAX` constant.
- The redundant `key >= nodes.len or key >= ends.len` check after `nodes.len != ends.len` exposes weak relational length propagation.

**Rust Comparison & Study Plan**
- **`fused.rs` is handicapped:** It caps at `BOX_WINDOW` (8) while K caps at 128, making `fused` an uneven direct-Rust baseline. `aligned` (`matched.rs` inline) is the true apples-to-apples control and will likely match or beat K by eliminating FFI call and return-slot overhead.
- **Statistical rigor:** Evaluating ~300+ arm/workload pairs with no multiple-comparison correction invites false calls despite the 3% / repeat-spread floor. Calibrating iteration counts solely on `k` also skews wall-clock duration across arms.

**Beating Optimized Rust & Language Changes**
- Per-cell FFI over wide AoS `LineBox` rows (touching only `index`, `parent`, `last`, `culled`, and `ends`) cannot beat inlined Rust.
- **Actionable path:** (1) Lift the entire `Observe` cell loop into K to amortize FFI across the whole line while respecting fuel. (2) Split hot revisit columns from cold edge geometry (SoA) to cut cache footprint. (3) Use K's verified proofs to erase per-iteration bounds checks and emit `noalias` to codegen—beating safe Rust without `unsafe`.
- **Justified language/compiler change:** Add relational length preconditions (`nodes.len == ends.len`) and proof-erased bounds checks for Lean-verified sites; no other syntax changes are justified yet.
