# LLP 0038, Paint windows and mask replay — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of revised evidence and the 0038.001 compiler trial. LLP 0038 and Draft 0038.001 record the outcomes.
**Input:** Laser-Paint-Windows.zqe3Aq/panel/masks.txt, SHA-256 482be723b57f4d45f0948ac87a7e7a8dd4606c9fd1bc3c1b77f66012c73e1981

## Decisions

- **Compiler trial (0038.001): revise before running, and do not merge as drafted.** The explicit `^0xffffffff` spelling already gives identical release objects and carries the per-bit proof, so the rule buys ergonomics only.
- **K mask port: keep narrowly, experimental only.** No adoption; production stays Rust.

## Compiler trial: required edits

1. **Make one decision, not two.** The predicate is shared but its `tracked` argument is not. The witness uses `vmap.local_var`, while Pilot uses `is_tracked_local`, which falls back to a name/type heuristic when there is no schedule. Old `~x` emitted one read regardless; disagreement now adds or drops an entry. Record refined sites in the schedule, have Pilot consume them, and fall back when there is no schedule.
2. **Bind traces to witnesses.** Lean checks step count only on non-trapping exits, and only when `expectedSteps?` is set. A stale trace shifts later oracle reads, so a trap exit can report the wrong site undetected. Add a witness digest with rule version to the trace and cache key, and reject before replay.
3. **State the trust change.** Opaque was sound by over-approximation; XOR is a precise claim. The writer arm and the Pilot/C/Lean complement correspondence now sit under every postcondition. Add a differential test across all three.
4. **Check the retained fallback.** `(band (band es 0) opaque)` is constant 0 if `band` is bitwise AND, not an oracle value. I cannot confirm this from the excerpt; if it holds, the fallback is not conservative for complements over trap-site operands.

**Trap sites:** the admitted shape contains no checked operations, and I found no lost site by inspection. No trial outcome data was supplied.

## Rust comparison: challenge

- **Selective citation.** "1–2% lower" cites only hidden lines. K's median is slower than the Rust mask port (`aligned`) on all 11 line workloads in both main layouts, and clearly slower on spaces (+7.7% / +5.3%). Per-row "open" hides a consistent sign.
- **Simplest control.** On hidden lines K is +7.3% / +5.2% against `isolated`, with the relink interval entirely positive. K's projection medians trail it on most workloads by up to 18%, none clear.
- **Underpowered supplement.** Its repeat floors run 5–16% against a 3% threshold.
- **No direct comparison.** No mask-port variant was measured against shipping; the inference runs through K.
- **No job-level win.** Hidden jobs against shipping are +0.0% / +0.8%.
- **Conclusion.** By method.md's "prefer simpler" rule, a Rust mask variant is the performance candidate, pending a direct, tighter comparison. K's case is the proof, not speed.

## Improvement preserving K guarantees

- **Commit the XOR spelling in the K source now.** It keeps 67/67 sites, `no_trap` and the per-bit proof on the emitted function, with no compiler change, no trace-format break and no growth in trusted code.
- **Add a diagnostic instead of a rule.** Warn when a u32 `~` serializes opaque inside a function with a result proof. That gives most of the RFC's value without new semantics.
- **Strengthen the model.** Replace two-window `compose` with an N-window theorem over arbitrary partitions against a list-based scalar reference. The 12288-partition test only samples this.
