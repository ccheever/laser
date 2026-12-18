# LLP 0049.014.001, Edit outcomes — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/editscode134.txt, SHA-256 9d0c64450e882af83d3bda9e79ed90a7a96ccdd3370d7a9b125ddc287fb9a179

**Independent Review (no ratification)**

`Window.equivalent` and `Window.verified` are sound for `advance`/`slide` under the stated ABI and logical-view abstraction: the ARM64 decoders in `EditOutcome.lean` and `RegionCredits.lean`, caller-saved register restrictions (`r < 16`, `vec`), `partialW` high-half opacity, disjoint-edit/overlapping-read heap model, and `simulate` induction hold using only standard axioms. `Prefix.routes` and `Prefix.decoded` cover only `extend`'s guard routing and `scan`'s instruction decoding, leaving `scan` equivalence open as stated.

Concrete issues:

1. **Missing `u32` element-type check on slice parameters** (`crates/laser-pilot/src/region/values/edits.rs:14-29`):
   `profile` checks `p.slice && p.bytes == 4` and skips parameter locals (`f.locals.iter().skip(params.len())`), so standalone `edit_input` accepts 4-byte `Slice[i32]`/`Slice[f32]` parameters (e.g., if only `.len` is read) and quotes them as `u32` views. `edit_caller` checks `ScalarTy::U32` on call arguments, leaving a gap in standalone queries.
   *Fix:* In `profile`, verify `f.locals[i].ty == Ty::Slice { elem: ScalarTy::U32, writable: params[i].edit }` for each parameter `i`.

2. **Loop invariants omitted on 0-iteration loops and loop exit** (`lean/LaserCheck/LaserCheck/EditOutcome.lean:99-111`; `edits.rs:126-152`):
   `K.check` wraps only the loop body of `K.counted` and `K.loop`, so invariants are never checked when a loop runs zero times or after the final iteration, weakening the RFC requirement to enforce invariants as checks.
   *Fix:* Check invariants at every loop header visit—before branching on `cond` in `K.loop`, and at entry and after each iteration in `K.counted`.

3. **Unconstrained `ForCounted` fields** (`edits.rs:126-138`):
   Unlike `While` (which explicitly requires `guard_len: 0, decreases: None`), `ForCounted` uses `..`, risking silent omission of any non-span semantic fields (e.g., step, guard, or decreases clauses).
   *Fix:* Explicitly match all non-span fields of `ForCounted` and reject unsupported values.

4. **Unchecked shift count in `K.shr`** (`EditOutcome.lean:61`):
   `K.shr` computes `x >>> (y % 32)`. If Laser's `BinOp::Shr` traps on `y ≥ 32` (as checked `add`/`sub`/`mul`/`rem` do), `K.shr` is overly permissive for non-constant shifts.
   *Fix:* Return `none` for `y ≥ 32` if Laser checks shift bounds, or explicitly align and document masking semantics.

5. **Harness checks axioms without checking theorem types** (`run.py:55-58`):
   `check()` asserts `#print axioms` output for `Window.equivalent`/`Window.verified` but not their Lean types, so a modified proof defining `Window.verified : True` would pass.
   *Fix:* Append fixed type-checking assertions (e.g., `example : Direct.AllEdits := Window.equivalent` and `example : Direct.ConnectedTo Window.spec Window.expect := Window.verified`) in `check()`, and keep the K-guard / Arm-leaf boundary of `Connected` explicit in claims.
