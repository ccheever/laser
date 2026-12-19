# LLP 0049.017.011, Composition by contract, round 2 — Astra

**Family:** Astra
**Provider/runtime:** OpenAI gpt-6.3-astra via Codex CLI, high effort
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the same draft and evidence. Fable reviewed in a fresh session and also authored the RFC.
**Input:** Laser-Ibex3.M7rKdG/panel/contract195.txt, SHA-256 0c3a038623c91af5901a27d9f070d23ab760115ed3545ec6b120e28fad303d10

**Verdict — Revise once, then run the library experiment.** The narrowed question is worthwhile. The baseline establishes correct forwarding. It leaves open whether a new transport can be added without reopening the shared proof.

**One remaining blocker.** `Carrier` contains predicates but no proof connecting `exits` to `base` and `value`. Set `base := fun _ _ => False`. The resumption obligation in `Supplies` becomes vacuous. Require a carrier-specific theorem deriving both predicates from the actual invocation’s checked exit, frame and publication facts, on the exact bank and memory passed to `Link.resume`. Make the impossible carrier a negative test. Preserve `otherChannel` with independently varied register and memory values.

**Correct the guard tests.** Empty input with `used = 0` produces a valid zero packet and price zero. The modified rejection path also returns x6 zero, but requires price `4294967295`. Proving `x6 == 0` on rejection licenses narrowing on the taken edge of `x6 != 0`. It cannot establish that the untaken edge means rejection. Require the model to retain both arms there. State explicitly whether acceptance concerns only forwarding on the taken edge.

**Use x7 as the third route.** The preflight already passed inspection and recovered the leaf proof after removing a literal PC dependency. Clearing x6 makes accidental reuse detectable. A spill/reload exercises another client sequence over the same provider evidence. Count the label repair separately. For x5, inject the kill in the caller too, since early provider rejection cannot demonstrate arrival checking.

**Stop** if the impossible carrier passes end to end, either existing channel counterexample disappears, or x7 requires changing the frozen shared theorem. Report proof and rebuild costs separately from extensibility.

**Rust challenge.** Update the evidence to `562cbce6f`. Shipping Rust already has integrated Ibex comparisons. K walk medians were 13.3–15.0% slower and disassembly 4.6–6.0% slower. Trail replay supplies no timing evidence. Give optimized Rust an inlined consumer and a private return carrying the validated live prefix. Keep ordered-append and final-slot comparisons separate.

For K, try retaining the new top ID in a register after each append, reloading only when a pop exposes an older top. Preserve every ordered store, capacity stop and rejection. Give Rust the same optimization and measure paired writer and consumed workloads with uncertainty and memory costs. No adoption inference follows from this experiment.
