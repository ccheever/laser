# LLP 0049.019.004, Block facts — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/sourcecode159.txt, SHA-256 1f21e2942f707657e34816ecb5ee31d8bd325887e6090edbce2ea6e7561b34a1

### Correctness & Semantics
- **IR export (`portable.rs`)**: Clean fail-closed subset with depth/node budgets and no user strings emitted as Lean syntax. One gap: `input()` does not bound total AAPCS64 register slots (`output params`). Beyond 8 slots (`x0..x7`), Arm64 spills to the stack, whereas `portable.lean`’s `initial`/`output` assume unbounded sequential registers—add an explicit `<= 7` (or ABI-checked) cap.
- **Semantics vs. Rust**: `While` invariant timing (checked only when `cond` is true), `And`/`Or` short-circuiting, shift masking (`y % 32`), and checked arithmetic align with the Rust interpreter. Note `load` computes `base + 4*j` in unbounded `Nat` rather than `mod 2^64`; fine under `restrict`, but worth noting as a model boundary.

### Trust Boundary & Counterexamples
- `Agrees` cleanly keeps the handwritten recurrence out of the TCB, and `Frame.check` independently validates `gpr`/`simd`/`nzcv` via `decide +kernel`.
- **Missing tests**: The diff covers wrong comparison (`<` vs `<=`) and clobber drift, but omits tests for (1) a failing invariant (`.stuck` execution), (2) a rejected translation (unsupported IR construct), and (3) concrete counterexample inputs distinguishing rejected/stuck/mismatch outcomes.

### Speed (Keeping Guarantees)
- Rust’s `eval_binop` pays `i128`/tag dispatch per op, while Lean’s `tick` does `body ++ ...` list allocation and heavy `simp` unfolding (`maxHeartbeats 3000000`).
- **Faster without weakening guarantees**: Replace `++` in `Stmt.loop` with an explicit continuation stack or PC-indexed array to shrink proof terms; use `dsimp`/`rfl` lemmas per statement constructor instead of broad `simp`; reuse compiled `.olean`s (`ArmBlock`, `Frame`, `Hit`) across test cases.
