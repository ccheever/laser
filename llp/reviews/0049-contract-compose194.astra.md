# LLP 0049.017.011, Composition by contract, round 1 — Astra

**Family:** Astra
**Provider/runtime:** OpenAI gpt-6.3-astra via Codex CLI, high effort
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the same draft and evidence. Fable reviewed in a fresh session and also authored the RFC.
**Input:** Laser-Ibex3.M7rKdG/panel/compose194.txt, SHA-256 c80d4e34b16276f8ec3cf813b623a1802bc842f3ca9f636217d4241d9e4f34dc

**Revise. Ready for a small Lean experiment only.** Withdraw the proposed first success criterion. At `4f518433b` plus the working tree, `delivery` already checks only the requested low word across both exits. One bridge accepts clear-cell. Clear-reg passes structural inspection, then Lean demonstrates the wrong price and rejects forwarding before execution. The remaining opportunities are eliminating the Boolean case split, reducing handwritten transport proofs and isolating image dependencies.

**Strengthen the contract before generalizing.** A `Feed` returning zero on every valid input and doing nothing could satisfy the sketch on initialized storage. Specify consumed count, live contents, ordered edits, stopping behavior and receipt against an independent portable relation. Likewise, `DecodePcs` needs actual PC contents, `written=count` on success and error precedence. The supplied decoder checks unknown and truncated instructions before capacity. Preserve that distinction when optimizing.

Require exhaustive, disjoint arm classification over admissible executions, explicit default semantics and separate machine return status. Failed implication search must retain possible arms. Finite arm sets alone establish neither tractable joins across repeated calls nor loop induction, termination or additive fuel accounting.

**Separate ownership from publication.** `kept` preserves whatever initialization and permissions existed at entry. Neither example establishes initialization of the untouched suffix, so `scratch` overclaims. Track allocation identity, live loans, disjointness, initialization and committed contents independently. Retry must invalidate outstanding observations of overwritten spans. Trail’s own `test_twice` observes dead words 9 and 7. Explain which guarantee preserves those observations and how optional committed-read certification treats them.

**Constrain carrier authority.** An arbitrary `Prop` can bundle unrelated assumptions. Require provider evidence and arrival to share the actual invocation, returned bank, memory and value. Check width, field origin, access rights and intervening kills. Preserve independent register/cell variation in transport tests. Bind `take` to a particular call result, with explicit physical choices reserved for demanded routes.

**Discriminating negative test.** With reject-only x6 clearing, branch on `W(x6) != UINT32_MAX` before forwarding x6. Reject any proof that uses the unestablished carrier itself to exclude rejection. The corresponding guard on the independently published low cell should permit forwarding on success. Test this in Lean first.

**Smallest implementation.** Parameterize the existing bridge over delivery and transport evidence. Add a third register route without editing the bridge, then substitute only the second invocation. Recheck resolved identity, frame, clobbers, exact demands and affected arrivals even when carrier names survive. Measure proof edits and actual warm rebuilds against today’s bridge. Defer syntax, universal sequencing and decoder migration. Shared instruction semantics still need independent linked-byte checks.

**Performance.** Keep optimized single-loop and inlined Rust. The offset trial beat Rust `pair` at half capacity yet lost 2.0–3.7% to inlined one-step Rust. Shipping typed decoding warrants a separate integrated comparison. Try guarded four-ID appends with scalar fallback, preserving every ordered store, and register forwarding to avoid receipt reloads. Give Rust equivalent freedoms and retain its legal cancellation control. Measure paired writer and consumed workloads, placement uncertainty and memory costs. No parity or adoption claim.
