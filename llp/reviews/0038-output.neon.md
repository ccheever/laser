# LLP 0038, Returning to paragraph bytes — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the first output port and its measurements. LLP 0038 records the revisions and reruns.
**Input:** Laser-Line-Output.hFu0Lf/panel/output.txt, SHA-256 1a67ddbf2ec37add1c7601b4f3d2624cc0d26ab16deeea4dae04a1f47a286aad

**Verdict: Keep as experiment; revise before further comparison. No language sub-RFC is justified yet.**

**1. Speed trails equivalent Rust across primary workloads; wins over `ship` are algorithmic, not K.**
K loses to `aligned` on 7/8 `output` (tie on `hidden`) and 8/8 `lines` workloads (up to +77% `output`, +35% `lines`), and trails `ship` on `hidden lines` (+43%), `churn lines` (+3%), and 6/8 `output` cases. K's `indexed`/`long output` gains over `ship` (-56%/-59%) come from `due_chunk` batching, not K: `aligned` still beats K by +38–58% there. Comparing `k` to `wire` (+67% `compact`, +50% `churn`) isolates K's branching binary search and FFI cost; `wire` to `direct` (+9% vs +58% on `indexed`) isolates the 256-byte `usize`↔`u64` scratch copy. Heap peaks are neutral-to-better, but the `output` future grew 176→208B, K text grew +336B, and stack high-water (including scratch) is unmeasured.

**2. Ergonomics and verifier limits leak into hot-path code.**
Lean proves `no_alloc`, `no_trap`, and weak range/length clauses on 23/26 functions (`assembly_verified: false`), not functional correctness—as fault probes confirmed. Because the checker rejected four natural midpoint expressions, `projected_cell` uses a manual wrapping-add `u64` workaround plus redundant runtime guards (`mid>=rows.len`, double `dense.len` checks) inside hot loops. Positional-integer ABIs and `u32` slice lengths force boilerplate wrappers (`terminal` pays an FFI call for two comparisons) and scratch copying.

**3. Correctness, ownership, and scheduling are sound, with minor coverage gaps.**
Ownership and cancellation semantics are clean: the host owns all buffers, no slice crosses a suspension, and 512 schedules/1,608 cancellations verify exact poll and budget parity. However, `Positions::restore` lacks a `bytes.len() <= OUTPUT_WINDOW` assertion, omits `Flow::index`'s O(1) ASCII fast path, and leaves its `u32::MAX` fallback untested (unlike `scan_parts`, which parameterizes `limit`).

**4. Measurement and control hygiene have minor gaps.**
`aligned` and `rust` are fair controls, but `blocks.py` omits the min/max process-group medians required by `method.md`, while `repeat` shows non-zero drift (e.g., `relink long output` +3.0% [+0.6, +9.0]). Timing the `copy_from_slice` reset inside `output` also dilutes K's true kernel overhead.

**How K can run faster (guarantees intact) & roadmap:**
- **Required fixes now:** Report group medians in `blocks.py` and diagnose `repeat` drift; test `Positions::restore`'s fallback via an injectable limit; assert `OUTPUT_WINDOW` bounds.
- **Later local/integrated trials:** Branchless lower bound in K (matching `partition_point`), cross-record paid batching for `churn` (respecting `uninterrupted()`), ASCII fast path, cross-language LTO/inlining for tiny leaves (`terminal`), and fixing the pre-existing `hidden lines` paint regression. Defer any sub-RFC (native-width views, typed ABIs, verifier interval propagation) until local optimizations establish what remains ABI-bound.
