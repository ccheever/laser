# LLP 0047.010.003, Two live values — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/twolivecode.txt, SHA-256 b4d9b3b7b7c6da207f208e35bd84f411b8cb65de0e83de63fd17bf3656e0e1b3

**Assessment (No Ratification)**
The patch repairs the immediate `11c6b057f` defect cleanly but does not establish genuine programmable control or portable semantics.

**Patch & Guarantee Audit**
Previously, `check_rows` treated any `Op::Add` with `ins.expanded.is_some()` as a `rowaddr`, falsely locking the first source operand of every `place`-expanded or `op`/`use`-expanded `add` (including `add x.b, x.b, x.a`). Accumulating `row_bases` explicitly at `rowaddr` expansion in `Region::parse` fixes this for both named `add`s and helper-expanded `add`s. Existing guarantees hold:
- **Derived addresses & stability**: `row_address` still validates distinct registers, power-of-two scale, and anchor match; `check_rows(row_bases)` still rejects any write to `root`.
- **Named bases**: `rowaddr` still expands to raw `x{root}`, so `placements.check` still rejects mixing a named base with implicit `rowaddr` (`entry supplies root in x0`).
- **Helpers**: Because `inline.as_deref().unwrap_or(text).strip_prefix("rowaddr ")` inspects expanded `use` words, `rowaddr` inside an `op` helper still registers its `root`.

**Blockers & Test Gaps**
1. **No shipping path (blocker)**: `laser-pilot` regions are inspection/replay-only and absent from native codegen (no production switch).
2. **Not portable (blocker)**: `braid.lsrm` is hand-written ARM64 assembly separate from `braid.lsrk`, not programmable register control over portable K.
3. **Weak unit tests**: `adding_two_carried_values_does_not_request_a_row_address` replays only one vector and never asserts loop-carried residency in `report.instructions`/`required_names` or operand-only word diffs (as `relocation_changes_only_the_three_operand_sites` does).
4. **Missing helper & conflict tests**: Add tests for (a) `op`/`use` helpers containing ordinary `add` vs. `rowaddr`, and (b) placement conflicts across a loop latch when colliding names do not share an instruction.

**Challenging Shipping Rust & How K Can Beat It**
Comparing an unshipped, hand-written ARM64 `.lsrm` leaf against optimized shipping Rust is apples-to-oranges: shipping Rust produces native, memory-safe binaries from one portable source, whereas K currently duplicates logic into unshipped assembly and relies on external differential replay (3288 cases).

Yet shipping Rust cannot guarantee loop-carried register residency (`a` in `x9`, `b` in `x12`) without opaque `asm!` that abandons portability and compiler reasoning. K can beat Rust with the same safety guarantees by attaching `place` residency constraints directly to portable K IR variables, lowering them through a shipping native backend, and running `placements.check` plus `flow::inspect` as a post-regalloc verifier—delivering portable, bounds-checked, shipping code with compile-time-verified register residency.
