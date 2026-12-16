# LLP 0038, Inline boxes — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the first nested box port and preliminary measurements. LLP 0038 records the revised comparisons and tests.
**Input:** Laser-Boxes.x36hn8/panel/inline.txt, SHA-256 5ea08f8529120d32e8f7d9a3f35d00074cc3f07ec73f23dac7b6ba25bbf7c487

## Disposition — accept the experiment, retain Rust

The port is coherent. I see no semantic regression under the stated input invariants. Complete the paired measurements and ownership checks, record the gaps, then proceed to the next experimental section. Reserve integrated optimization for a separate pass.

## Correctness, ownership and scheduling

- The fold preserves decoration-before-margin rounding, including cancellation. Recording bounds between those operations correctly excludes each box’s own margin while including descendant margins.
- Logical first/last and visual adjacency remain independent. RTL openers correctly permit extension followed by closure. Invisible and culled rows still propagate geometry.
- Pregathering is sound because ancestors have distinct members and publication mutates only the current member’s fragment state. Rust retains allocation and lifetime ownership. Cached indices survive inner-vector growth.
- Charging `count - 1` is correct after the caller’s initial debit. The window cannot cross the credit boundary. Updating `interval` before publication is safe while the loop cannot suspend or observe intermediate intervals. Document that dependency.

## Adoption blockers

1. **Performance.** The preliminary sample shows substantial section overhead and consistently slower primary layouts against shipping. Concurrent compilation and one link preclude definitive conclusions. Require the stated parity criteria on both links and isolated hardware.
2. **Independent equivalence.** The cut test compares two executions of the new implementation. Establish agreement with prior Rust across cuts, publication order, cancellation and scheduler traces. Run the new cut test under forced checks.
3. **Ownership and memory evidence.** Verify the generated ABI’s return-storage alias contract, normal versus forced enforcement, stack frames and peak memory across workloads. Lean safety results alone cannot establish these properties.

## Challenge the Rust controls

Aligned Rust is a useful matched calculation, but inherits K’s gather/scatter architecture. Add optimized scalar Rust that caches each member lookup once and immediately updates geometry and fragments without temporary columns. Also compare Rust through the identical external ABI. `inline(never)` alone does not reproduce ABI validation, calling convention or optimization visibility.

The synthetic probe fixes `visible` and `rtl` true and repeats predictable patterns. Replay captured flags, depths and visibility. Confirm which integrated workloads actually execute the fold.

## How K could win

Profile short paths first. Generate a verified scalar specialization returning bounds and action directly. For windows without first/last edges, all bounds equal the incoming interval. Compute packed fragment actions without materializing coordinate columns. Preserve strict floating-point ordering elsewhere, exclusive edits, fuel and checked external entry. Give Rust equivalent specializations.

## Syntax and concrete tests

Generate distinct fact/action masks from one declaration. Consider a sub-RFC for equal-length borrowed output groups if this pattern recurs. Defer broader syntax changes and uninitialized writes.

Test depths 7–9 and 15–17 with alternating culled ancestors, RTL opener extension then closure, trimmed first cells, taken hyphens, forced breaks and empty descendants. Compare fragment identities, bitwise bounds, baselines, remaining credit and cancellation at every ancestor cut.
