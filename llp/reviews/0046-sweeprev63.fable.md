# LLP 0046, Direct control in Laser K — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/sweeprev63.txt, SHA-256 5dc79f55da2cc82c8c3a816d6e59f7661de0caea6c205c18d5c39eac7db7afa3

**Unmet conditions**

1. **Guards.** The example places six early returns after `unsafe asm`, but the Revision never says the selected build runs them before the leaf. It also leaves cursor and count setup outside the checked extent. Astra's below-start write stays open until a malformed call is tested with the leaf selected.

2. **Independence.** The hand reference is the same text through the same assembler and listing reader, so equality only tests quoting. First compare the typed IR step against a symbolic step decoded independently from the assembled words at `--asm` selection, accepting only the canonical counted shape. Source proof and `--prove-asm` must refuse until independent Lean induction exists.

3. **Aliasing.** The leaf reads a whole `after` row before storing `incoming`, while K interleaves per word. Equivalence needs edit exclusivity, which `try_rows` does not check. Check disjointness there, including `state`, or name it as a theorem assumption.

4. **Fuel.** `sweep` declares `fuel`, but the leaf consumes none. Require a tested refusal in instrumented builds.

**Rust**

Tuned and compact Rust skip external validation. K's caller rescans run boundaries every pass, then pays six redundant guards, a call and up to sixteen lane moves per run. Rust can call the identical leaf through an `extern "C"` vector aggregate, so the leaf alone cannot separate them. Match validation, run split and leaf first.

K could win three ways:
- Derive run bounds once in `valid` as loan-held facts, where safe Rust re-checks per run.
- Carry state in vectors through join rows.
- Skip any run whose entry carry is unchanged since the prior pass, leaving memory and pass counts identical.
