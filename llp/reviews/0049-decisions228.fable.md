# LLP 0049.017.012.000, Selecting values across decisions — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/decisions228.txt, SHA-256 17ee2229453d70180506ebf46b2c6358f363bc782ddfb60b53bfa9ade2767df1

**Recommendation:** revise, then run as bounded development. No ratification; selection gates untouched.

1. Use one Lean transformer for W `cmp`/`csel`, called by `machine` and `explore`. State is `none | pending diff | known b`; both walks start at `none`, including the cut.
2. Split once per predicate at its first consuming select, under the `out.isNone` guard. Z comes from `clip(a−b)` in Lean.
3. Prove `clip(x−0)=clip x`, `clip(x+0)=clip x`, `clip(clip x)=clip x`, and compare carries under `clip`. Cut carries keep arbitrary high halves.
4. Decode every fixed bit; allow `wzr` only as a select source. Mutate to `csinc`, `csinv`, X width, `cmn`, shifted immediate.
5. Rust `check_paths` carries that state per path and charges both continuations to 1,024; 256 and 45 s unchanged.
6. Helper wording: "Lean's physical flags carry soundness. The Rust frame path also refuses a select reading across a `clobber nzcv` exit, a `sets nzcv` exit on any path lacking a compare, and a flag read before the helper's own compare." `FrameCheck` accumulates by row, so check exports per path; lift the `entering()` refusal.

**Rust:** Predictable-branch K is 1.6–2.3× iterator Rust, so scalar select cannot beat vectorised Rust. The same-guarantee control is ordered volatile, where K is 6.2× slower. Pre-register parity with it and scalar branchless Rust (listing shows `csel`, no `addv`) and no regression at 0%/100%. No shipping Rust was measured. K wins only by proving one vector load as four ordered reads, which volatile Rust cannot do; that is a separate follow-up.

**Satisfied** to try once 1–6 are in the text.
