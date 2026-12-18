# LLP 0050.001.008, One contract through linking — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/rcontract181.txt, SHA-256 0b2d83e33657a82f28ee982d1b641f108664cdadf13911ac8ddda1627c0623ce

**Recommendation: revise before running.** Reviewed from the packet only; the countdown, mutants and oracle aren't in it.

**Commitments**
1. *One meaning* — untested: compiler frozen, same source. `portable` evaluates `worker.source.body`, so each worker supplies its own meaning.
2. *Independent implementations* — partly testable. `Computes` carries no step or stack bound; `Clamp.budget` charges source fuel only; `Leaf` seems unable to express a stack-using worker.
3. *Actual returns* — best supported. Layout clause untested, as admitted.
4. *Final image* — `combined` takes `route` as a hypothesis and returns it; `consumes`, `first`, `movesAgree` never mention `worker`. The content is `Second.branch`. 007 withdrew this claim; 008 doesn't say what changed.
5. *Repair* — no agent trial; `feeds` is one `simp`, so failures will be generic.

**Blocking**
- Rule 1 can't fail on the consumer side: `observed` is already generic in `worker`. The real risk is whether `Runs`/`Leaf.narrow` accept a backward branch unchanged. Pre-register hashes of the frozen files; any edit fails.
- The contract is one occurrence, not a procedure: `Computes` fixes 512, call one hardcodes `mainEntry`, and `slotLive` sits outside `Second` while `permitted` allows clobbering x2.
- Pin `portable` to one public definition.
- Pre-register a mutant → expected-obligation table.

**Future work:** wide client, layout relations, compiler path, agent trial.

**Rust**
- The 10.5% gap is confounded by the same builder and output differences that bar crediting K. Report it as unattributed.
- Swapping a Rust `fn` body costs zero caller edits, so the headline is parity. Add that control row.
- Win on what Rust can't state: result equality at linked words, x2 live across `bl` without a spill, stack and step bounds in the contract. A cost-bounded caller should then *refuse* the countdown, which is a stronger result than accepting it.

**Cuts and follow-ups**
- Cut the wide route (no client), the `combined` conjunction, and commitment 1 from this RFC.
- Alternative: direct refinement only; keep `Leaf.replace` as a convenience.
- Add a monolithic re-proof baseline to price the contract.
