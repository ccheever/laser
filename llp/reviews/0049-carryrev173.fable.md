# LLP 0049.019.007, Linked callers — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/carryrev173.txt, SHA-256 a8e1000efc62a3885ba7c8e3f7095ed35d96c0beb6f6bc42737e96dda22d1fe8

**Verdict:** keep it as a development experiment; I see no design blocker. Three things block the claims as worded. I reviewed the pasted text only, so `compile`, `replay` and `Wide.*` are unseen.

1. **Axiom checks may be vacuous.** `log.contains("'…' depends on axioms")` also passes with `sorryAx` or `Lean.ofReduceBool` in the list. Unless `compile` rejects those, pin the exact axiom list for `bank`, `swapped`, `shortFrame`, `lost`, `witnessed` and `refused`.

2. **`Mismatch.witnessed` is narrower than a linked-pair counterexample.** It joins two leaf runs through a posited memory (`marked 0 (view .exact 0).env.read`), not the producer's replayed writes. It never states `Run`, and spec = 0 appears only in `lost`. Either prove `∃ t, Run … ∧ t.mem 10008 = some 48` using `commute` as `through` does, or call it a leaf-level witness.

3. **Timing cannot resolve carry versus spill.** Only the K objects are permuted; Rust and C are always linked first. Two layouts cannot separate a two-store difference from alignment. Sweep more placements or report that comparison as inconclusive.

**Rust fairness:** confirm by disassembly that `fused` and `gale` actually inlined, and pin `-C opt-level=3`, since `-O` has not meant the same level across rustc versions.

**Precision:** the timed inputs (n = 8, 48, 512, always `used = 0`) lie outside the four proved cases (cap ≤ 52). Correctness there rests on the C reference assertions, so say so.
