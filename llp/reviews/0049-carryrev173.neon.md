# LLP 0049.019.007, Linked callers — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/carryrev173.txt, SHA-256 a8e1000efc62a3885ba7c8e3f7095ed35d96c0beb6f6bc42737e96dda22d1fe8

**Assessment:** Solid, well-scoped development experiment. The `Frame.bank` abstraction, explicit `Mismatch.witnessed` counterexample, and error-path clobber test directly address prior review concerns without touching the frozen compiler, inspector, or leaf proofs.

**Rust fairness:** The paired harness is mostly fair—all six arms share the same indirect-call harness, buffers, and result consumption, and include split, fused, and independently tuned (`gale`) Rust. Minor asymmetry: `gale_place` and `split` branch on `status != 0` between calls, whereas `fused_place` and the K callers do not; report this if timings are close.

**Hidden constraints:** Carrying values in Arm64 IP0/IP1 (`x16`/`x17`) is strictly valid only for private, in-range direct calls with no linker veneers. Delaying `fmov x1, d17` to free `x16` also adds a dependency on the first prefix. Finally, `Supplies` generalizes pointer/upper-bit transport, but `checked` still instantiates only the four fixed leaf cases.

**Precision of claims:** Accurately scoped, except "frozen" applies only to the compiler, inspector, and leaf proofs—the shared proof library (`Carry`, `Calls`, `Demand`) changed and must be reviewed as part of the experiment delta.

**Suitability & blockers:** Suitable to keep as an opt-in development experiment, not for automatic selection or replacing production Rust. **Blockers:** Only the in-flight end-to-end tests and paired measurements; no design blockers.
