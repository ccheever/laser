# LLP 0046, Direct control in Laser K — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/importcopy53.txt, SHA-256 fc989f08f1f3829006c7da3dd5916b80dde3c59d6e507c9ae7c2c3f0d40f77aa

**Remaining blockers**

1. **Linkage.** Redirecting `ImportAbi::Native` to the private prefix still emits an `extern` prototype in §2b. A subsequent `static` definition conflicts. `emit_fn_sig` also gives exported inline records external linkage. Add an explicit copied-function linkage mode for declarations and definitions. Suppress the selected external prototype or emit a matching private declaration.

2. **Prefix scope.** Keep the caller’s `opts.symbol_prefix` unchanged. Override only the resolved imported binding. Give the provider emitter a separate prefix covering copied definitions, helper references and ROM references. Check collisions against final C identifiers, including user prefixes and generated declarations. Test two imports from the same provider with only one selected.

3. **Emitter integration.** Use a separate provider emitter and a shared translation-unit finalization step. Merge runtime feature requirements before inserting the prelude. Validate both modules’ record slots and ensure `c_ty` resolves to the same declared C type. Equal layouts alone cannot establish C type compatibility. Propagate both emitters’ errors.

4. **Verification.** The deferred API returns masks but does not demonstrate their application during copied emission. Test provider-only proof changes, forced checks, and overlapping module-local IDs. Separate standalone eligibility from `apply_named`’s local-call requirement. Bound total helper IR and ROM duplication across importers.

**Performance evidence**

The merged Lean confidence intervals cross parity. Shipping Rust includes fresh allocation, while ready rows represent the actual initializer opportunity cost. Neither establishes a win for this mechanism. Measure optimized Rust with equivalent cross-module visibility, shipping Rust, and integrated initialization across multiple linked layouts.

To beat Rust, exploit verified field liveness to eliminate unused operand decoding and record materialization while retaining every observable trap. Check linked code and compare against equally specialized Rust, particularly on late repeats where K currently loses substantially.
