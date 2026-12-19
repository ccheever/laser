# LLP 0046.048 and 0049.017.010.003, Trail and store steps — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/trial186.txt, SHA-256 767d38dcdab58aceb7c3a1c22cc7e6f05425c957be95f34adb6cd6ea7294ae25

**1. Keep, privately; no Trail credit.**
- **Agreement:** `consume`/`covers` make the step exact to `Edit.Runs`, but only the plain store excludes `e.output`. Post-index and pair stores can edit the result slot; only `reserves` stops wide callers. Test both there; confirm narrow callers have a four-byte gate. `step_iff` wasn't shown.
- **Separation:** every slot negative is slot 400, edit 404. Add 396 and 408 passing, a straddling pair, misalignment-only and wrap-only failures.
- **Coverage:** `lift` transports registers over fixed memory, byte loads fail `reads`, no back edge taken. Trace transport, not a loop proof.

**2. Result stands; stay closed.**
- **Rust:** one author and schedule: one rival. Pair collapsing drops a logged write but only helps pairs; the 3–4× append/stop gap is write-preserving four-wide copying.
- **Arm64:** no ceiling; Rust beats it on most workloads. The transcription still declares `nzcv` and backward branches, so inspection isn't selection.
- **Timing:** 3× gaps solid; 0.97–1.03 unresolved; warm repeats let predictors learn irregular.

**Next:** ordinary selection of a backward-edge region with flags, discharged by one cut-invariant-plus-rank rule over `Path.wp`, universal in memory, logging every store. K gets faster through invariants (cached top, hoisted capacity, bottom-tested loop), not passes.

**Acceptance:** a fresh author lands feed plus a held-out loop with no library, tactic or vocabulary diff; concrete-trace proofs and dropped- or reordered-store mutants fail; feed-alone upper ≤1.05 against Arm64.

**Defer:** vector fare, MOVI and immediate shifts, four-wide blocks, qualification.
