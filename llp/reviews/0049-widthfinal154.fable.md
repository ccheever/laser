# LLP 0049.019.002, Authored register widths — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/widthfinal154.txt, SHA-256 b61b764a518667713c24d895e5fd939fea991646852e86670fac83324c972e97

**Verdict:** keep as an experimental opt-in, conditional on the pending full-suite and reversed-layout runs.

**Proof: sound for the admitted subset.** `projection`, `narrow`, `refines` and `status` hold, and the decoder masks check out. Two caveats:
- `machine` inserting `.clip` is a trusted definition, not proven against a stepped 64-bit register machine.
- Clips are unobservable except through full-x0 status, so the lemma mainly gates future operations (right shifts, flags, X tests and stores). Keep the generic `operate` so additions break `projection`.

**Stale evidence:** the negative-control log prints `actual = spec`, but the packet's `checked` says `actual.map Trace.erase = spec`. Rerun it against the current model.

**Ownership:** the store diagnostic is sound, with no false refusals, while pointers cannot move, and the proof stays the authority. Exclusivity and result-slot disjointness remain caller obligations for raw C.

**Rust performance:** word-identical code measures 0.95–1.31× with intervals excluding 1 both ways. The layout noise floor is therefore about 30%, and the intervals understate it. Inlinable Rust runs at 0.38–0.62×, so width closes an encoding gap, not the performance gap.

**Next:** direct-return or whole-loop entries, gated on an A/A band.
