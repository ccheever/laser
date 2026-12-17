# LLP 0049.005, Placement across disjoint views — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/jointcode112.txt, SHA-256 b5028709c423ded24915953a0b3ce984b2fa1b1a850333607b6ecd23fc3f2ecc

**Projector & Ownership**
No silent miscompilation appears in the accepted subset: `Bounds` tracks exact length-minimum sets by `LocalId`, `scalar.rs` evaluates operands into scratch before writing `dst`, and `stream.rs` enforces one forward advance per view, `!v.writable`, and `module.has_errors()`. Two gaps remain:
1. `Bank(u16)` shifts `1 << r` for pinned registers; unless `register()` guarantees `r < 16`, high X-registers will overflow/panic.
2. `ValueModel.lean`'s `allowed` does not model slice disjointness. For `offsets`/`layout` (`@export_abi`, no caller theorem), `starts[i] = next` precedes `second[i]`, so external aliasing is an unchecked precondition.

**Budget Heuristic (`credit.rs`)**
Units match (`Source::Length(arg, 1)` × `g.params[arg].bytes`, `stride == 1`, `mask == 0`, unshifted `Address(arg, None)`). No admission regression: `margin[0] == 0` yields `demand == len * bytes == available` for all valid lengths, falls back otherwise, and remains Lean-checked. However, `cs.iter().position(...)` only tries the first matching clock (missing a copied length if an unused copy precedes it), and `preserve_affine_entry_for_every_pair_of_counts` passes `None`, leaving `own_length` untested by unit tests outside `offsets`.

**Proof Overclaims**
`Block.lean` (`simulate`, `transfer`, `connected`) is sound, though `checks` hardcodes 0/1-step skew rather than general existential steps. `Guard.quiet` is specific to `pair_edit`'s PCs 4 and 15 and is disconnected from entry PC 0 and `ClaimWhere` (no general read-trace semantics). Only 3/240 `pair_edit` placements are Lean-proved; `single_count` relies on brittle string-replacement of saved listings; `offsets` has replay only (`proved: false`).

**Rust Comparison & K's Path**
Comparing against shipping `rustc -O3` exposes current gaps: LLVM already folds `min`-bounded `zip` loops into one counter without per-iteration `cbz`/dual `subs`, avoids `mov #0; add` copies, and auto-vectorizes. K can beat Rust with the same guarantees by propagating checked caller length relations and disjoint loans directly into lowering—automatically dropping redundant guards without `unsafe` or manual listing edits—and certifying register/SIMD schedules where LLVM's unverified alias/SCEV heuristics conservatively keep checks.

**Essential Fixes Before Keeping Test-Only**
1. Guard `index < 16` explicitly before `1 << r` in `choices`/`Bank`.
2. Add direct `credit.rs` unit tests for `own_length` (success, non-zero-margin fallback, and multi-clock/copied-length cases).
3. Scope `Guard.quiet` as a `pair_edit`-specific suffix check (or connect it from PC 0) and keep `offsets` explicitly unproved with external disjointness noted.

No ratification; no production or speed claim.
