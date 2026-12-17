# LLP 0047.010.003, Two live values — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/crossingstudy.txt, SHA-256 d5ea0c8d921428c29e8e4dfa93aeea81e366cc029e486d99377fe85ba0127873

# Review of the six-way experiment (not approval)

## What the timing shows
- **K is fastest in every row.** Nothing here supports a K change on speed grounds.
- **K's lead over Rust looks algorithmic.** Rust/K is only derivable as a ratio of ratios, about 1.5–1.6×. Expert assembly sits within ~2% of Rust, which means the baselines share a slower algorithm rather than weaker codegen.
- **The Sprig tune confirms this.** Porting K's adjacent carry and change detection took Sprig from 1.79× to 1.13× K through clang, the same backend family as Rust. Projecting that gain onto Rust gives roughly 0.98× K, which is parity. This is a projection, not a measurement.
- **The 0.72× Rust result is a tuned-versus-untuned comparison.** Only Sprig got the tune, and the 17 pairs are post hoc.
- **Coverage gaps.** The pre-registered reverse-pass and compose timings are absent. Tuned Sprig's ~12% deficit to K clears the control band only narrowly: the lowest bound is 1.057, against a worst K/K upper bound of 1.079.

## Selection claims to challenge
- **Sprig carries a false certificate.** Its revised checker accepted the operand-duplication fault (`0xca090129`). The timed follow-up extends the original freeze, which also accepts XOR→OR. Under the brief's rule, that build is quarantined from timing.
- **Sprig's control is clang's, not its own.** Its document disclaims whole-lifetime residency, and `check.py` does not prove placement. Accepting both permutations is observed disassembly, not a guarantee. Clang also belongs in its trusted base, not just the 592 lines.
- **Rill's validator is real assurance of control, but narrow.** It is a fail-closed check relative to an all-stack baseline, with no calls, an unverified baseline translation and no performance claim. The packet never maps Rill to a row. If it is `spec` (my reading of `refine … using register`), it runs at ~19× K.
- **K broke its own freeze.** Its both-order pass came after a patch on `11c6b057f`, not on frozen `2173f85c`. Record its first failure like the others. Its placed version is a hand-written `machine` block with partial proofs, weaker evidence than a pin on compiled source.
- **Authoring is unmeasured.** Token counts and braid passes do not discriminate, and transfer results are not shown. All five designers share one model and missed the same fault.

## Retain / withdraw
- **Withdraw:** any language-level "beats Rust" claim, Sprig's timing credit, and selection on speed.
- **Retain as ideas only:**
  - Rill's baseline-relative placement check.
  - Sprig's callee-saved pins across calls, which addresses K's boundary refusal.
  - The operand-level semantic checks in `tide2`, `values` and `assembly`.
- **Retain as controls:** the slow rows as negatives and original Tide as a historical control.

## Decisive check
1. Merge each follow-up with its checker/loan branch and refreeze.
2. Gate on refusing both blind faults and the partition negative.
3. Time one algorithm four ways with identical ABI, reset and validation: K, Rust-adjacent (safe and unsafe variants), assembly-adjacent and Sprig-adjacent.

The residual K/Rust ratio from step 3 is the language effect.

## How K could beat Rust with the same guarantees
- Validate geometry once, then carry range facts so that data-dependent row loads need no bounds checks. Safe Rust must re-check them.
- Guarantee that `p`, `q` and `changed` stay in registers across the nested edge loop, with the check on ordinary code rather than a hand-written block.
- Complete `--prove-asm`. Until then, "same guarantees" is unmet on K's side.
