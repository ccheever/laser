# LLP 0049.017.011, Composition by contract, code review — Astra

**Family:** Astra
**Provider/runtime:** OpenAI gpt-6.3-astra via Codex CLI, high effort
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent code review of the same implementation and results before revisions.
**Input:** Laser-Ibex3.M7rKdG/panel/switch196.txt, SHA-256 1942c0e8bec27bf2fbc57c17ccccfe83770e15432502afe3f37b504a2b362ce4

**Meaningful substitution, with one important coverage gap.** The cached writer changes control flow, eliminates a dependent load after append, and requires a genuinely stronger loop invariant. `splitLoop` retains the physical PC, establishes cache validity from replayed writes, and preserves the original decreasing rank. The common `runWriter` conclusion is substantive. The linked disassembly supports the consumer-preservation claim after the disclosed shared refactor.

### Before landing

1. **Exercise the optimization in the switched theorem.** `Joint.switched` currently takes two cold pops. The original writer could replace the cached implementation on that execution without exposing the difference. Keep this witness and add a second one using `[7,42,42,9]` against the returned `[8,9,7]`. Require `pack 4 1`, price 9, the ordered append of 42 and retained storage `[8,9,42]`. This exercises cache creation, cached comparison and return to cold execution. The count-copy mutant stops at `pack 2 3`. Use the same witness for its refusal.

2. **Strengthen the wrong-target control.** `replay.sh` accepts inspection failure plus a grep for the positive proposition. That can misclassify an unrelated failure displaying the obligation. Require a computed false result for the mismatched caller and entries, alongside the positive checks.

3. **Make native dispatch observable.** All arms intentionally produce identical outputs. Accidentally routing arm 6 exclusively through `elm_charge` would pass. Assert per-arm provider invocation counts, including exactly 1,152 replacements on arm 6, and record coverage of the deterministic switched witness.

4. **Complete the refined replay.** Retain the new `revisit` statement and verify both namespaces, joint axioms and native controls on that revision. Pin the original freeze separately. `Reusable` establishes readability, while the three ID equalities establish content. Avoid claiming that this example demonstrates indispensable ownership evidence or general provider interchangeability.

### Rust comparison

The historical portable Trail and integrated Ibex3 measurements establish no performance baseline for this linked substitution. Give optimized Rust the same top cache, ordered stores, validated prefix and LTO-inlined consumer. Measure shipping Rust separately. K could try alternating cached register roles to eliminate the move and arranging append-heavy execution for fallthrough. Preserve capacity stops, rejection, vacated cells and ownership checks. Compare paired writer and consumed workloads across append-heavy, alternating and pop-heavy inputs, including uncertainty and memory costs.
