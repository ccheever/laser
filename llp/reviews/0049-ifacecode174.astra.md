# LLP 0049.017.010, Composing verified programs — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/ifacecode174.txt, SHA-256 42104e87197f18d7b0442461654912102102358a16329b5f0f7134e20e56cbff

## Blockers for stronger claims

1. **Publication and retry — `Publish.lean`.** `MayRead` has no current heap, generation, or returned permission. `MayRead prior 1 prior.dst 1` remains provable after either failed retry. `authorized` establishes a fact about a historical heap. Moreover, `retry` requires neither identical destinations nor a positive partial write. Introduce a current-view relation indexed by the latest edit, then prove the same-storage retry with a nonempty failed prefix and both unchanged and changed stale bits. The actual Ibex3 export refusal remains correctly classified.

2. **Second-use demand — `Route.lean`, `Use.lean`.** `usesSecond` is vacuously true whenever the tested segment fails. `Cascade.feeds` supplies substantial nonvacuity evidence for these positive images, but the reusable demand lacks it. Require successful continuation for every admissible perturbed return. Include the selected `direct` or `via` predicate in `combined`. The negative probe establishes failure of universal dependence. Add a reachable wrong-answer witness using inputs `(5,9,6)`, where the ignored cell changes parity.

3. **Grouped replay — `cascade.rs`.** Removing imports and concatenating declarations changes visibility and dependency checking. Sections do not restore module isolation. A missing import can silently succeed through an earlier group member. Require a clean individual-module replay of these same claims, compare statements and axioms, and exercise a removed dependency and false premise in both modes.

## Remaining interfaces

- **Quotation and binding.** The arbitrary-hook equality and ordinal mutation are valuable. Isolation starts from an export generated with the provider present. Claim independent consumer elaboration only. `twice` demonstrates distinguishable abstract hooks, while qualified second-target replacement remains open. Document why `supplies` requires termination even at zero fuel.
- **Continuation.** `nextCall` genuinely factors arbitrary remaining operations and retains the actual leaf witness. `Continues` is existential. Universal return coverage comes from the application-specific `Feeds` argument. Count that specialization and test nonzero machine status explicitly.
- **Action projection.** MOV and immediate ADD share semantics successfully. `projects` itself imposes no register legality. Package legality and decoder agreement with projection for reuse. Shifted OR and conditional select remain unsupported.

## Performance

Rust `direct::<false>` reads one byte at a doubled index, whereas K requests a little-endian halfword. Inspect generated instructions before calling this matched. Add equivalent ABI-boundary Rust alongside inlined Rust, and report `guard/guard2` noise directly. Shipping decode remains separate.

Try bounding the fused K loop by `min(code.len, pcs.len)`, using its induction index for stores and checking final PC completeness. Preserve the sentinel, scratch, suffix and ownership guarantees. Retain full error precedence for record-returning operations.

**Decision:** Continue opt-in development. No adoption or performance conclusion.
