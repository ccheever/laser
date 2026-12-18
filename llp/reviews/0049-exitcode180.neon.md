# LLP 0049.017.010.002, Passing exits to machine helpers — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/exitcode180.txt, SHA-256 13c8b4d21ecca53a69d7406a8cedd15182354c303619e791b8d26262ec3f8865

**Design assessment**
The design meets the stated requirements: label parameters are entry-scoped and forwarded only in direct branch positions, no interior labels exist, unused label ports are refused per expansion, `flow.rs` unwinds NZCV inner-to-outer after branch refinement, `result.rs` rejects taken-edge result bypasses by edge ordinal, and the Lean/linked checks and unselectable inspector status remain intact.

**Material issues and concrete fixes**

1. **False acceptance of missing `sets nzcv` on early exit in the production scalar parser (`crates/laser-pilot/src/region/entry/expand/inline/effect.rs`)**
   In `FrameCheck::step`, the `if escape` block verifies `frame.outputs` and `frame.required`, but omits `frame.flags == Flags::Set`. While `inspect/flow.rs` catches this (clearing `flags` at `site.entering()` and checking `site.exports(escape)`), `entry.rs` does not run `flow.rs`. Consequently, a `sets nzcv` helper that exits early via `cbz`/`cbnz` before writing NZCV—and only sets NZCV on fallthrough—is falsely accepted by `Entry::parse`.
   - **Fix:** Inside `if escape` in `effect.rs`, reject `frame.flags == Flags::Set && seen.writes & NZCV == 0` with an error, and add an `Entry::parse` refusal test in `inline/tests.rs`.

2. **Asymmetric bounds checks in the Rust control (`twice.rs`)**
   `advance` uses `code.get(old as usize)?` and `pcs.get_mut(i)?` on both unrolled steps, whereas `twice.lsrm`/`pair.lsrm` rely on hoisted `cap`/`len` checks. Because `pc` is a mutating `u32`, LLVM may retain `code.get` bounds checks on the second step, skewing any structural comparison to `twice_walk`/`pair_walk`.
   - **Fix:** Inspect `twice.o` disassembly to confirm whether bounds checks are elided and note any retained checks when interpreting `twice_u32`.
