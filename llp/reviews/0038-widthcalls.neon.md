# LLP 0038, Short run searches and native calls — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the same experiment, Lean model, code, initial findings and primary timings. See LLP 0038 for decisions and follow-up checks.
**Input:** Laser-WidthCalls.UuDnrl/panel/widthcalls.txt, SHA-256 d7643c6966609a7d9b045030095cda008950264859905a964ec236d9b75ef13f

**Recommendations**
- **K short scan (`k`): Withdraw.** All nine comparisons against `initial` are `open`; 14,481 skips in `captures` yield no primary win while doubling `intrinsic_run` size (248B→508B).
- **Policy split (`split`): Withdraw.** All comparisons vs `initial` are `open` and trend slower on `captures`.
- **Inlining/link trials: Withdraw** (treat generated-C annotations as diagnostic only). `wrap`, `sum`, `plan`, `fuse`, `inline`, and `thin` remain `open` on primary workloads. `both` bloats `caller` by 1,948B and stays `open` on `captures`, `width_spaced`, and integrated runs; a shorter call graph does not guarantee speed. Keep shipping Rust—no replacement on regressions (`segments_ascii`) or unresolved section/integrated parity.

**Interpretation, Rust Comparisons & Beating Rust**
- The draft mislabels `object` vs `both`’s +11.31% result as "styled segments"; the table shows `segments_spaced`, while `segments_captures` is `open`.
- `open` is not parity. `k` loses to `matched` and `smallrust` on `segments_ascii` (+19.2%, +14.57%) and trends slower on primary segment and width runs, despite cutting allocator calls in integrated `captures`.
- Comparisons are asymmetric: `thin` and `both` use plugin-LTO/LLD without matching Rust plugin-LTO baselines, and `smallrust` only modifies `width_source`.
- High noise (3–15.78%) masks modest effects. To beat Rust without weakening guarantees, reduce measurement noise, batch multiple runs per FFI call (amortizing boundary overhead without assuming fewer calls win), and target `intrinsic_walk` and integrated layout allocations rather than a tiny ≤8-row binary search.

**Correctness & Verification Limits**
- Logic is sound for mutable/unordered public rows (full scan falls back on any out-of-range key), RTL (returns `0..len` matching swapped bounds), `f64` per-cell rounding order, invalid ranges `lo>=hi` (falls back for `len>0`, matches `0..0` for `len==0`), refusal priority (`cache_policy` first), and borrowed ownership.
- Verification stops at the model: Lean’s `allInside` (axioms and checks still pending) proves `both`, not K, C, or native code; K’s 979/979 sites certify no-trap/no-alloc, not semantic equivalence.

**Ergonomics, RFC & Test Gaps**
- Syntax is clean (+260B), but maintaining paired-predicate invariants and refusal priority raises authoring effort. **No language or compiler RFC is justified** without a primary win or clean LTO benefit.
- **Test gaps:** The unit test covers only `lo=5, hi=6`, one cell, `safe()` edges, and `len<=9`—missing `lo>=hi`, `u32::MAX`/`u64::MAX` bounds, empty/multi-cell runs, non-safe edges, `f64` tie-rounding, and `>u32::MAX` fallback. Timings omit `rtl`, `marks`, and `mixed`, plus a plugin-LTO Rust control.
