# LLP 0048, Language design — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/register98.txt, SHA-256 2b2ce471451737eba11f40fe6010ec23bc5abe26ea4dddb4179de0a5d656d03e

**0048.004 is checked inlining.** Any correct expander passes its decision rule (same words, extent, guards, answers), so it tests expansion, not reuse. Counterexamples:

- `narrow` fixes `.8h` and `shadd`; center mode (`shsub`) and other widths need copies. Add finite static parameters: arrangement, immediate, operation.
- `use exchange v3, v3` is architecturally valid but rejected.
- There is no scratch mode: temporaries become `out`, so callers can depend on leftovers.
- Register-only bodies cannot express `matrix`'s scalar tail. Show `pack_eight` is actually extractable.
- Op boundaries come from the host. Shift a range one word and require a specific failure.

Criteria: one definition, two sites with different registers, two listings; a body edit invalidates every site; diagnostics name the formal.

**Real calls stay untested:** `x30` as live continuation, nested saves, clobber sets, shared text, return-target mutation. Measure inlined against `bl` at 16 and 1024 frames. Call these templates.

**0048.005** adds exactly the instructions disassembled from the winning Rust control. That is task-fitted compiler work, not the author-defined test 0048.003 requested. SMULL, ZIP and TBL stay rejected. Criterion: admit an unrelated family from a declared encoding and reference semantics, independently decoded in Lean, with zero compiler edits. Still missing: the bridge from lane semantics through `Halves.lean` to loop and tail.

**Rust comparisons.** The packed control handles one vector per iteration, unrolled nowhere; it may be another weak ceiling, so tune it independently. K's time drifted from 64–72 to 84–94 ns between series, dwarfing the sub-0.1% intervals; pin, and interleave all arms in one series. Shipping Rust is unmeasured, entry contracts differ, and K reports `proved=false`.

**Beating Rust under equal guarantees** (no `unsafe`, checked footprint):

- Overlapped final vector replacing the biased scalar tail, for disjoint slices of at least four frames.
- Two-vector `ldp`/`stp` unroll.
- Validated-once facts carried across the boundary.
- A private convention keeping whole vector registers live across calls; AAPCS64 preserves only the low halves of v8–v15.
