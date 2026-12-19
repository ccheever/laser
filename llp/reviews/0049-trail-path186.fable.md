# LLP 0046.048 and 0049.017.010.003, Trail and store steps — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/path186.txt, SHA-256 fb0e190e95c1c33983c1429719f96ff3f07b449fdd47f61ffc33a73b73f8b1a2

**Sufficient?** Necessary, not sufficient.

- `Inputs.reads`/`Same.follow` is a third enumerator. Classification branches on `p = e.output`, so transport needs the full address known.
- A store at `output+4` classifies as an edit; only `SlotFor 8` rejects it.
- `First.split` needs `exec = some → no edit`.

**Simplify.** One lemma from an admitted edit to `Edit.Runs`; `consume`, `implies`, `pin`, `follow` become two cases. Prove implication only; the flipped Trail example covers completeness.

**Falsifiers.** Trail stays false, or acceptance with output 404, wide output 400, X2 402, post-publication store, swapped same-address log, stale read.

**Rehearsal.** The evaluator cannot see same-value stores into prior-call slots, and "original bits or last append" arguably lets baselines elide retraced appends that K's log must show. Inspect baselines too. Safe Rust's bounds panics are library calls; null empty views break `from_raw_parts`. Feed is serial, so intrinsics add little: the Rust tiers are one comparison.

**Faster K.** Mask 0, forward. Given a wide compare, cache the top in a 64-bit register with 2^32 as empty; reload only after removal. Fare: `used` plus vector low-byte sum.
