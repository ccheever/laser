# LLP 0049.017.011, Composition by contract, code review — Neon

**Family:** Neon
**Provider/runtime:** Google google/gemini-4-neon via OpenRouter
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent code review of the same implementation and results before revisions.
**Input:** Laser-Ibex3.M7rKdG/panel/outer199.txt, SHA-256 79f9481033cadd669b531b7b75f9e20d4c76ce40f6673ec1c0b033c97dcbadc2

### Scope & Findings

No concrete error was found in the graph checker (`laser-pilot`/`laser-cli`), ABI layout, Lean semantics (`Outer.lean`, `Dispatch.lean`, `Window.lean`, `Resume.lean`, `Failure.lean`, `Final.lean`), binding, control flow, or register/memory permissions for the `x6` artifact.

Distinguish two layers:
- **Inspection only**: `laser query entry --compose ... --json` (`"proved":false,"selectable":false`) checks static call-graph acyclicity, exact clobber declarations, non-overlapping linked ranges, and relocation words. It proves no behavior.
- **Behavior claims**: `Native.execution` and `Native.rejection` prove that the decoded `_elm_settle` words match the exported `Compose` semantics (`sourceAt`) and preserve `Ready`/frame/memory invariants under explicit placement, initialized-prefix, and disjointness preconditions (`room r`, `r.entry s`). The K-to-Lean exporter (`compose.rs`), Lean Arm64/frame model (`ArmBlock.lean`, `Calls.lean`, `Outer.lean`), and Mach-O extraction remain trusted. Nothing here establishes semantics for default compiler-generated K code.

### Blockers & Direct Remedies

1. **Missing non-vacuity witnesses**: `Native.execution` and `Native.rejection` quantify over `room r` (`Placed` for both `Elm` and `Fir`, including `Separated`, `freeOf`, and `outsideStack`), without a concrete witness that all preconditions are simultaneously satisfiable.
   - *Remedy*: Add concrete `(r, s)` instantiations discharging `room r`, `r.entry s`, and both `accessible` and `bad` cases for `flag = 0` and `flag ≠ 0` (with dirty upper 32-bit halves).
2. **Incomplete control & `x7` coverage**: Only `x6` is evidenced; negative branch, stack-offset, and field-order controls are not yet in this packet.
   - *Remedy*: Complete the `x7` replay and negative controls verifying that mutating `settle.lsrm` (wrong branch target, stack offset, or `orr` shift) fails `conforms` or `Outer.Runs`.
3. **Unchecked `b.output` alignment in `Outer.one`**: `Outer.one` checks `off.get ... == b.output` for `.output64`, relying on `Placed.out` for 8-byte alignment and non-wrap.
   - *Remedy*: Keep `Placed.out` explicit in all client theorems, or guard alignment/range directly in `Outer.one`.

### Challenging Shipping Rust & How K Could Beat It

Comparing against two indirect Rust calls is not a shipping baseline. Optimized Rust (`-C opt-level=3`, LTO, inlining) will inline `feed`/`refill` and `fare` into `settle`, eliminating the 48B+16B frames, the stack-spilled 16-byte `Receipt` round-trip (`str [x5]` → `ldr [sp,#16/#24]`), and redundant `cap`/`used` checks, while LLVM can auto-vectorize `fare` (currently scalar in `_elm_fare`).

To beat shipping Rust with the **same guarantees**:
- **Proof-carrying fusion**: Use the writer’s proven postconditions (`j ≤ cap ≤ 1048576`, `Ready`) to fuse writer+reader, pass `live`/`price` in registers without stack `Receipt` materialization, and elide `fare`’s redundant bounds/capacity guards—without `unsafe`.
- **Verified SIMD & custom internal ABIs**: Lower `fare` to verified NEON blocks (already modeled in `ArmBlock.lean`: `loadQ`, `vectorAdd`, `sum`) and use register-only internal calling conventions (eliminating `x6` and frame spills) under the same Lean proof obligations.

No ratification.
