# LLP 0046, Direct control in Laser K — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/graphideas65.txt, SHA-256 6c59a0f6eb46b4958b9c0bd7bf6dd55fe57dfbe547562301a9b29153bb292041

**Independent read of the packet only; nothing was run, and this is not a ratification.**

## Challenge
- **Specialization:** `unsafe asm arm64 reverse indexed incoming "…"` is still a solver form. The keyword, not the author, binds x0–x7 and implies the invariant. Skip .043 as a probe and make its listing the first input to the general checker.
- **Rust comparisons:** .042 and the unsplit-K win both point at boundary cost (foreign entry, 8-word state marshalling, re-validation, run construction), not instructions. Label each Rust baseline by guarantee, because one using `unsafe` or unchecked indexing is not the same-guarantee bar. With emission parity unresolved, the 6–7% gap is unattributable. Reproducing 472 summaries validates arithmetic, not design.
- **How K wins:** prove `valid(graph,edges)` and the extents once against immutable descriptors, then keep those facts across all of `solve`. Safe Rust re-checks `incoming.tail(a)` and `edges[k]` per row. Put the typed boundary at the pass, pin carry and differences in v0–v3 across joins and passes, and delete the call.

## Architecture
1. **Surface:** a `machine arm64` region of labeled blocks. Each label declares typed locations (`x4: cursor(graph, lo..i)`) and an invariant in ordinary K over the portable body's variables. The portable body stays the spec.
2. **Instruction table as data:** encoding fields, operand classes, bitvector transition, flags and footprint. The effect upper bound comes from the decoded class, independent of the author's model.
3. **One checker:** symbolically execute each loop-free block from its invariant. Emit one obligation per edge (target invariant), per access (footprint within a held loan) and per cycle (decreasing measure or fuel). Cost is linear in edges, and graphs compose only through entry/exit contracts.
4. **Cut-point refinement:** labels map to portable program points, and each machine path matches a K path.
5. **Trust:** the assembler encodes and an independent decoder re-checks the linked words. Lean models rule soundness and the table, not individual routines.
6. **Discharge:** an in-house bitvector/interval discharger. Anything undischarged prints as an assumption and blocks "verified".

## Migration
1. `sweep`.
2. `valid` or the exception-edge loop (forward, scalar, multi-exit), with the compiler hash frozen and new table rows counted separately.
3. The mixed pass.

## Rejection tests
Each mutation must fail at a named obligation:
- Bound off by one row.
- v0 dropped on one predecessor of `common`.
- `b.hs` retargeted.
- `after` stored before it is read.
- Wrong exit status.
- Flags clobbered between `cmp` and the branch.
- `lsr x9` substituted for `w9`.
- Missing writeback.
- Non-decreasing back edge.
- Address formed on the zero-trip path.
- Fuel exhausted at every step, compared against the committed prefix (the listing has no fuel check despite `facets fuel`).
- Undeclared flag write in a "pure" table row.
- Post-link bit flip.
- Routine (b) needing a compiler edit, which fails the generality claim.

## Assessment
- **Compositionality:** good, if contracts are the only coupling between graphs.
- **Usability:** invariant authoring is the main cost. Derive the cursor and loan invariants, and have authors write only the relational ones.
- **Verifiability:** bounded by the solver-free discharger, which is the main scaling risk; measure obligations per block.
