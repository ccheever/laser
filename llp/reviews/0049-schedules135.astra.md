# LLP 0049.014.002, Schedule proofs — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/schedules135.txt, SHA-256 020e372b73f59e90d2dbf3a15f7aa1779739322c2fa9a2ff0422ae23f5d4ed9f

**Verdict — revise before trial.** The stepping rule looks feasible. The harder question is whether the application proof survives changes to what must be true at a loop boundary.

### Proof reuse

`Prefix.groupRel` requires `v1` to contain zeros even when no group remains. Move its initialization inside the group, immediately before `ext`. The scan should still work, including a tail entered directly from the prologue, since `lastPixel` tolerates arbitrary upper lanes. The existing invariant fails. No register renaming repairs it.

Make this a positive control. Distinguish scratch renaming, instruction reordering, changes to live state, and changes to the recurrence. Report reuse separately for each. Freeze the application proof, arithmetic lemmas, automation and hint schema before revealing the independent implementation. Count handwritten hints and any subsequent library changes against author effort.

### Simpler sound approach

Start with a Lean tactic that repeatedly applies `tick` to instructions fetched from the decoded image. Retain shared intermediate expressions, stop at control transfers, and discharge both successors against named boundary relations. Reuse `simulate` for termination. Introduce a separate fragment evaluator only if measured replay costs justify it.

Require successful steps explicitly. Equality of two `run` results can hold when both fail. Test a second `subs` that preserves the countdown register but overwrites the branch flags, alongside a legal early countdown. Keep exact-image binding independent of semantic equivalence.

### Performance

The frozen HD deficit of 56–59% against tuned Rust stands. Those timings cover the original compiler-selected bodies. They cannot establish the speed of the privately proved `tree` schedule. The integrated library control also includes first-row zeroing and reload, so it provides limited evidence about optimal construction.

Test issuing `ext` and widening before completing previous-row loads, then overlapping the next group’s local prefixes with current stores. Preserve the single carry update, prove narrow intermediates fit, and retain modular u32 accumulation, access permissions and tail checks.

Measure the exact selected image against frozen and equivalently retuned Rust, separately for rows and construction plus queries. Retain paired uncertainty, placement controls and memory accounting, including spills. Keep Rust in production.
