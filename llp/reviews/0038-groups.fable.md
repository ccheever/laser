# LLP 0038, Grouped intrinsic widths — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the same grouping draft, code, protocol, measurements and first controls. See LLP 0038 for follow-up tests and dispositions.
**Input:** Laser-WidthGroups.CpT4zZ/panel/groups.txt, SHA-256 c8690467ed40f73ba4f1178e9ac323e0b7ec0885184a7d462620827ec08345f0

**Verdict:** Withdrawing the grouping is correct, and no language RFC is justified. The negative result holds, but the note's attribution, counts and assurance wording need fixing before it lands in LLP 0038.

**Blocking (note text)**
1. **Attribution.** Grouping loses in Rust too: `matched` vs `plain` segments are 1695.6 vs 1378.9 µs (captures) and 81.4 vs 53.0 (marks), unpaired. Captures walk-type calls fell 11618→6066, yet time rose 22%. Say the design failed, not K, and that call count was not the bottleneck.
2. **Headline count.** "925→397" includes 198 unrelated `previous` calls; the real change is 727→199. Order checks rose 134→199 and validated rows rose 93% (spaced) and 29% (captures), because each group revalidates the whole run.
3. **Rust comparisons.** Allocator calls differ by host (width_captures 10781/17696/31290), so wins over `ship` reflect host structure, not the kernel. Only `segments` is clean. "Open" is not parity: the adoption rule needs an equivalence margin and a named gating scope, since full-pipeline primaries are open against `initial`.
4. **Assurance.** 974/974 covers K safety sites only. The Lean model has no refinement link to `intrinsic_group`, and its axiom output isn't shown. The "independent walks" test shares `walk_window` with the group. The bit-equality assert is `cfg(test)` only, and 311 vs 312 tests is unexplained.
5. **Host invariant.** `fill` assumes each next start equals the previous cut's end and pulls filtered cuts ahead of a paint. Show that `start = end` is unconditional and the filter is pure.
6. **Plan deviation.** The stack figure breaks the plan's "no stack internals" rule; label it exploratory.

**Follow-ups**
- **Duplicated prep:** `request()` runs `intrinsic_span`, a `partition_point` and two `flow.index` round-trips per cut, then `Single` redoes the span. ASCII pays this with zero groups; captures discards 2718 of 10831.
- **Ergonomics:** two bools encode three states (Lean uses a sum), `fit` mixes u32 and u64, and `walk_window` takes 15 parameters.
- **ABI claim:** "seven arguments" is about 11 integer words against 15 if views lower to pointer plus length. Both exceed AArch64's eight registers.

**Most likely to beat optimized Rust**
- **Profile the `previous` path first.** ASCII has zero walks, yet `initial` trails `plain` by about 19% (98.0 vs 82.5, unpaired), so the gap is there and at the call boundary.
- **Run-scoped context.** Build a borrowed view once per run, validate order once when the immutable cache is built, and pass only scalars and a cursor per segment.
- **Inline the kernel into the Rust loop.** The Rust comparator is `#[inline]`; K is an ABI call. This is toolchain work and a hypothesis that needs disassembly.
- **Not prefix sums.** Widths must stay bit-identical.

**RFC:** none. Reopen only with evidence that a run context or tri-state result cannot cross `@export_abi`.
