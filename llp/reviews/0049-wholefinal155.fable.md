# LLP 0049.019.003, Inspect whole procedures — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/wholefinal155.txt, SHA-256 622be8d9957c1d474cee6a45425c97acce34f76a1a61221e0e080585ae0f5e1b

**Keep — inspection only, no speed or adoption credit.**

Read-only review; nothing was run. I found no soundness hole in the decoder, flow analysis or Lean dispatch.

**Defects**
- **Tests fail open:** all four pass when llvm-mc or Lean is missing. The selection-refusal check accepts any `build` failure, not the intended diagnostic.
- **Order-dependent refusal:** `Val::join` turns unequal `Table`s into `Unset`, so a valid dispatch is accepted or refused by worklist arrival order. This is safe, but the ranges should be joined.
- **`hit` equivalence is mislabelled:** it is reported as pending, yet against `line.lsrk` it is refuted by [2,0,0,0]. `requires` must be empty, so the sortedness precondition cannot be stated.
- **Unmet test item:** the fresh author's "changed schedule" was a register rename.

**Scope limits, honestly reported:** bounds, termination, translation to K, and trust in LLVM, register flow and input ranges.

**Matched Rust**
- Identical bytes differ by up to 5% across layouts, and one identity interval excludes 1 ([1.002, 1.027]).
- Only 257-integrated (0.950) reaches that noise floor.
- The 20–30% gain over Rain comes from the schedule, not the dialect.
- "Matched" has no disassembly diff behind it.

**Speed, same guarantees**
- **`fit`:** cut the loop-carried chain from six adds to one by summing each block independently of the running width, keeping the exact pre-store check.
- **`hit`:** end with a 16- or 32-word vector count, removing one or two dependent probes.
- Prototype both in rustneon first.
