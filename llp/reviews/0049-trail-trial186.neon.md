# LLP 0046.048 and 0049.017.010.003, Trail and store steps — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/trial186.txt, SHA-256 767d38dcdab58aceb7c3a1c22cc7e6f05425c957be95f34adb6cd6ea7294ae25

**1) Keep the Lean proof-library repair.**
Unifying edit classification in `Path.change` with `Path.step`, `noChange`, and `covers` eliminates drift between symbolic and concrete replay. `Inputs.reserves` (`Edit.SlotFor 8`) properly enforces full 8-byte result-slot separation, catching even same-value overlap at `output+4` (`sameBits`).
*Limits:* `covers` is local single-step only; it does not establish termination, taken back-edge loops, seek fuel, or omitted opcodes. Generic `Path.step` callers still supply their own slot-width and ownership proofs.

**2) Trail evaluation and next intervention.**
Keep qualification closed. Private K failed ordinary selection and universal proof transfer while trailing rivals up to 4.2x.
*Challenges:* Both Rust rivals share an author/schedule and collapse cancelling pairs into one store—legal under the brief's final-state contract, but incompatible with K's ordered-edit-log model; `gale` also relies on host CSSC. `gold` preserves every append store and beats K via cached-top/2-input scheduling and NEON `fare`. Timing is warm with repeating irregular sequences (favoring branch predictors) and 5% control bands.
*Next intervention:* Fix **ordinary-build selection for loops** (`nzcv` clobbers, backward branches) and add a **general cut-based loop/transfer proof** to the shared library. This unlocks `gold`-style semantics-preserving schedules (cached top, unrolled fast path, vector sum) without per-workload compiler hacks.
*Acceptance test:* Ordinary-build compilation and universal Lean proof of `feed`→`fare` (with taken back edges, no private wrapper) that rejects a faulty control.
*Defer:* Vocabulary additions (`MOVI`, immediate `LSR`, `TBL`), SIMD tuning, and store-eliding optimizations.
