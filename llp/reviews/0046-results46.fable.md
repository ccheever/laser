# LLP 0046, Direct control in Laser K — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/results46.txt, SHA-256 92b24c7c8b15a07b8dafdf33b7ac62f5a80fca480194eee065bb1f6616a54da1

**Advisory only; nothing here ratifies.** Choose 0046.020's named-record design, amended, as a private inline-block experiment. I expect plain K to beat it on Ibex.

## Research addition
- Pinning the width measured 0.995–1.006 with identical sizes, so nothing shows register choice is the bottleneck.
- Unstated costs: opaque asm erases range facts (`n≤15`, `shape≤15`), so checks around `take(n)` and `bytes[at]` may return. Dead fields cannot be removed. Shape and opcode stay live across the truncation exit.
- Rust: "no shipping API with these outputs" means 0.896–0.931 is against a bespoke walk, whose description is cut off in my packet. Compare the shipping typed decoder with `decode_inst` under equal checks, no `unsafe` and the same LLVM flags. Add a Rust `asm!` multi-`out` control: Rust already has multi-register outputs, so K's distinction is the checked equivalence.
- Beating Rust at equal guarantees: prove table invariants and export them as ranges. Use one slack length check and one wide load, extracting fields in registers. Never materialise `Instruction` in private walks.

## Alternatives
1. Portable helper with proven `ensures` ranges: likely the real win; measure it first.
2. Results bound directly to K locals: no record boundary, but a new statement form. Reject.
3. Tuple: positional, weaker inspection. Reject.
4. Fixed x0/x1 pair or packed word: too narrow; rightly rejected.

## 0046.020
- **Parser:** `position(|t| *t=="words")` scans the outputs list, so a field named `words` misparses. `t==ty`, `ret_ty != u64_ty` and `unsigned(l.ty)` all reject records today.
- **Typing:** the two-arm selection exit is unspecified; require a full literal per arm or forbid it. Require a private record without explicit layout.
- **Constraints:** x9–x15 are caller-saved. Zero-initialise before the register declarations and capture into consecutive scalars, or a `memset` may clobber results.
- **Semantics:** differential mode must publish every field from one named side.
- **Proof:** `machine` returns one `Value`. Use `List.Forall₂` by field name, never `zip`. Renderer capture order sits outside the proof.
- **Compile time:** unshared `Value` trees times six results risk exponential reduction.
- **Source stability:** the declaration-order rule makes field reordering break every block; the diagnostic should name the block.

## Tests
1. Field `words`: field-name error, not a pin error.
2. `desc=0x0321` gives (1,2,3); a renderer mutation swapping two captures fails the linked test.
3. Lean: three results against two fields reduces to `False`.
4. Only `opcode` wrong: trap, sentinel-filled `out_ret` unchanged.
5. `-O0`: no `bl` between the asm and the last capture.
6. Unwritten scalar `outputs a x9` accepted; unwritten or offset view base rejected.
7. Sixty `add x9,x9,x9` with six results: proof within fixed time and memory.
8. Typed decoder: bounds branches with the block never exceed portable.
9. Six inputs and six outputs inline in fill: zero stack references.
