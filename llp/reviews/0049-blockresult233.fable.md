# LLP 0049.017.012.000, Independently checked labels — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent implementation assessment. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/blockresult233.txt, SHA-256 af59027d9921e4880c4aa58318e22d9fcf231201b75cc03c264d02ef2e76c389

**Verdict: keep the mechanism, revise the evidence.** Advisory, not ratification.

**Blockers.** None found in `Blocks`: the measure, prefix check and edge intervals hold as written. This is conditional on unseen `check`, `fits`, `explore`, `headerEnv`, the frontend, the `#print axioms` output and the unfinished joint replays.

**Limitations.**
- Wrong-target tests refuse through "undefined operands", never reaching the relation, and that catch-all carries no PC. Stair and Tones have no mutations shown.
- Proof time and memory were promised and are absent.
- Alternate differs from Stride in schedule, so transfer cost is unisolated.

**Rust comparison.** Labels beat Duo and Ramp, not Rust.
- Inlineable Rust wins the Dispatch reader 21/21, by 1.15–1.77× through 17 words.
- Against the equal-ABI iterator, Dispatch is 4 faster and 5 slower as reader, 3 against 11 in chain.
- K loses 37% at 7 words to the iterator and 13% at 8 to intrinsic.
- Chain wins over `rust` and `fused` appear only at ≥257, where those arms use Rust `advance`, not Stride.
- The three links translate K blocks by 0x140–0x380 in unchanged order. Rust exports never move and aren't 64-aligned.

**Beating Rust, same guarantees.**
- Status is proved zero: return the result in `w0`, drop the out store and caller check.
- Add a `4..<8` label for sub-8 inputs.
- Add `keep` facts for derived addresses and broadcasts: post-index `ldp`, hoist Tones' `dup`, drop index updates.
- Build the index vector without GPR inserts.

**Next step.** Sequence several folds in one entry, with measure `(fold, remaining, phase)` and register handoff. This discharges the caller assumption and removes the call boundary that inline Rust exploits.
