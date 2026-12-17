# LLP 0049.012.004, Proof-only reference — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/refcheck125.txt, SHA-256 8420237cc771030ce40d523f4b026ff0f027629e223c4c5d21af1ee581a07342

**One concrete regression — compiler memory.** `Packets::new` now copies both the complete script and fixed declarations for every provider, including fixed-only solo builds that discard the second copy. Mixed proofs additionally retain the projection in `Proved`. Store the original range for fixed-only providers and materialize a separate projection only when necessary. Measure peak RSS with 32 large fixed packets, with and without an unrelated reverse operation.

**Projection.** No correctness regression apparent. Original packet indices and full-script tags survive projection. The negative `pick` test fails during signature validation, leaving the `Some(None)` rejection untested. Add a direct exporter test exercising that branch for reverse and store. Test asymmetric mixed providers with reverse present only on the frozen side, then only on the live side.

**Pin scope.** The digest binds frozen sources, ordered roots, generated declarations, bindings and Lean pin. Comparison routing remains outside it. Test swapping two equal-signature frozen targets while retaining the pin, and document that the pin cannot enforce a particular mapping.

**Rust controls.** Shipping wins for K do not establish optimized parity. Fresh intervals cross unity, and vectors lose to split Rust on both datasets. Try fusing checked record extraction with consumption, preserving bounds, ownership and failure behavior. Repeat paired integrated timings and memory measurements against both controls.

No ratification.
