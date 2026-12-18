# LLP 0050.001.008, One contract through linking — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/rcontract181.txt, SHA-256 0b2d83e33657a82f28ee982d1b641f108664cdadf13911ac8ddda1627c0623ce

**Commitments & Falsifiability**
- **C1 (One meaning):** Over-scoped. The prototype models aligned `u32` `Area`s, not loans or ownership; scalar `clamp` cannot falsify C1.
- **C2 (Independent implementations):** Sound. `Computes` and `Leaf.replace` cleanly separate direct refinement from effect transfer, falsifiable via the countdown loop.
- **C3 (Compose at returns):** Well-tested by `Cascade.observed` and `Feeds` (varying delivered values independently), though scalar handoffs cannot falsify layout generality.
- **C4 (Selection to image):** Falsifiable; `Second` and negative controls directly close Rattle’s uncalled-worker gap.
- **C5 (Small repair):** Weakly falsifiable. Negative controls check distinguishability, not actual agent repair loops or cross-build cache soundness.
- *Alternative:* Test a multi-word editing helper (exercising `Leaf.wide`) instead of a second scalar `clamp`, or explicitly scope this RFC to C2–C4.

**Blocking vs. Future Work**
- *Blocking:* (1) `portable` hardcodes `Clamp.budget`, violating C2’s fuel transparency for a countdown loop. (2) C5 lacks a concrete obligation-reporting format for agents. (3) C1’s ownership claims outrun the experiment.
- *Future work:* Production compiler unification, checked source-to-machine lowering, and multi-module ownership.

**Challenging Rust**
The ~10.5% liveness gap vs. tuned safe Rust is confounded by different graph builders and output handling. Don’t race Rust on identical abstractions; beat it with guarantees safe Rust cannot express. Use verified `Separated`/`Area` contracts to elide bounds checks, pin registers across linked calls, and specialize ABI/assembly fast paths without `unsafe` debt.

**Recommendations**
- *Cut:* Defer C1’s loan/ownership semantics to a later RFC; decouple Ibex3/Willow replays from this experiment’s gate.
- *Follow-up:* Parameterize `portable`’s fuel budget; add one minimal editing-client test to exercise `Leaf.wide`; specify a machine-readable failure schema for C5.
