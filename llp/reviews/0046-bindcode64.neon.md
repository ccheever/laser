# LLP 0046, Direct control in Laser K — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/bindcode64.txt, SHA-256 a2a738d1f9b29c6b9658edee029dd2cbc7ccc8cd343332fd082dec884bd9ecc6

### Correctness & Proof Validity
The Lean model in `Reverse.lean` is solid: `instruction` reconstructs complete 32-bit Arm64 words, restricts SIMD registers to caller-saved `v0–v7`/`v16–v31` (preserving `v8–v15`), checks exact `CBZ`/`B.NE`/`CBNZ` displacements, and proves `trips`/`calls` over arbitrary trip counts alongside `Extent` non-wrapping in `Nat`.

Three issues need attention before landing:
1. **Mixed-module Lean imports (`proof.rs`)**: When `fixed && reverse` are both selected, `proof.rs` strips `Reverse.lean`'s `import` lines via `split_once("namespace Laser.Reverse")`. Unless `MachineResult.lean` already imports `Lean.Meta.Reduce`, `Lean.Meta.Tactic.Replace`, and `Lean.Elab.Tactic.Basic`, mixed modules will fail Lean replay.
2. **Unenforced non-instrumented fuel (`assembly.rs`)**: `proof.rs` writes a comment asserting `"no instrumented fuel"` and the K example declares `facets no_gc, fuel`, but `standalone()`/`emit_proved_assembly()` never reject fuel-instrumented `EmitOptions`.
3. **Implicit type reliance (`portable.rs`)**: `S::Assign { dst, .. } if dst != iv` does not explicitly forbid mutating `lo` (which would break equivalence with the fixed trip count); it relies on `u64` vs `u32` IR typing. Explicitly guard `dst != *lo`.

### Compiler-to-Lean Boundaries
- `Bridge::new(spec)` hardcodes canonical indices, so `Reverse.lean`'s bridge guard only validates `Bridge::new` against itself—not against `render()`'s C codegen or AAPCS64 HVA (`q0–q3`) register assignment.
- `Frame`/`Extent` are proved over abstract `List Block`, leaving C pointer arithmetic, `portable::step` extraction, Clang/linker codegen, and K's lexical loan checker (for internal K callers) in the TCB.

### Tests Needed
- Mixed `fixed` + `reverse` module replay.
- Mutation tests: bit-flipped encodings (writeback, `imm7`, branch displacement, `v8–v15`, `sub` paired with `b.ne`), swapped state lanes, dropped range guards, and tampered `selection.lean`.
- Edge cases: `lo == hi == 0` with `NULL` slice pointers, `lo == hi == len`, unaligned spans, single trip, `--asm-only`, and a linked ABI test verifying `v8–v15` preservation and HVA marshaling.

### Residual Limitations
Scope is narrow: 1–4 `u64` columns, stride-4 reverse loops, 2–8 state lanes, pure bitwise ops, and no contracts/invariants. Emitting `_{sym}` as an opaque `extern` function forces call overhead, HVA marshaling, and duplicate range guards (`try_rows` and `sweep` both check `valid`).

### Challenging Rust & How K Can Beat It
Optimized/shipping Rust comparisons are skewed when Rust inlines the loop, drops duplicate guards, or uses `unsafe` intrinsics without machine-checked equivalence. To beat Rust under the *same* guarantees:
1. Emit the proved body inline (with explicit clobbers) and let the caller's Lean mask elide `sweep`'s redundant range check.
2. Keep the solver's outer loop inside K so C-export aliasing checks are amortized once rather than paid per sweep.
3. Extend the decoder to 8-word unrolled/pipelined schedules to saturate Arm64 load/store pipelines.
