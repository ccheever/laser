# LLP 0039, verification research — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** OpenRouter (openai/gpt-6.3-astra), text only
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Outer whitespace normalized.
**Method:** Independent single-response review of identical material, no tools or other reviewers’ replies. Author responses are in the research document. Reviewers had no repository access.

## 2026-12-13, pass 1

**Input:** Laser-K-Verification.u2NM6v/panel/research/input.txt, SHA-256 a3708b02b16250bcc924aa64c0f349bc6dd00a19281ec79f820245f16ccba60b

The central research direction is right: make useful functional guarantees affordable and make their absence visible. The portfolio is too broad for the evidence. I would implement one vertical slice before drafting RFCs, with five issues to resolve in order.

1. **The proof endpoint is weaker than the proposed user-facing promise.** The theorem concerns checker executions under assumptions, not source functions or shipped artifacts. Standalone ABI emission succeeding after an unproved return makes this distinction operationally important. Implement an experiment binding the exact checked representation, obligations, assumptions and results to the emitted artifact. Test stale evidence, changed lowering and failed verification. Distinguish successful compilation from successful certification without introducing a production gate. Artifact identity establishes provenance, not semantic correspondence; explicitly identify the first unchecked translation. Withdraw any source-level or native correctness claim that crosses it.

2. **The first implementation must prove a functional property, not merely detect the demonstrated mutations.** For every admissible input length, establish on normal return that the count equals the entry length and every destination element at index `j` equals `as_u64(j)`. Specify length representability, aliasing, permitted writes and entry assumptions. Prove the initialized-prefix invariant and preservation of earlier cells through the actual checker loop semantics. Separately account for bounds, traps and termination. Test empty and singleton slices, skipped final stores, overwritten prefixes and wrong indices. A final-value guarantee does not establish that every cell was written. Reject a solution that recognizes this particular loop but cannot handle a second producer with a different value relation.

3. **Coverage accounting risks becoming another misleading success metric.** The experiment demonstrates an omitted requirement, not that a tool can infer which requirements matter. A vacuous or incomplete element clause could satisfy a superficial coverage check. Simplify the first report to distinguish declared and proved properties, unconstrained outputs, assumptions and residual checks. Compare it against ordinary diagnostics plus direct tests. Have independent reviewers identify missing behavior in held-out examples, including plausible but wrong contracts. Withdraw broader accounting work if it does not improve detection or produces enough false alarms to obscure real omissions.

4. **The Rust comparison lacks a competitive baseline.** Nothing presented establishes that K can replace Rust economically or run faster. Compare optimized idiomatic safe Rust, including iterator-based loops, against equivalent K with identical input domains, failure behavior and boundary validation. Inspect generated code before attributing gains to proofs. K might win where verified cross-call slice relationships eliminate repeated bounds checks, or proven traversal ownership eliminates repeated ticket validation that Rust retains. Neither is a gain if checks merely move into an unmeasured host or become assumptions. Measure end-to-end throughput and latency; withdraw the performance rationale where Rust already emits equivalent code.

5. **The portfolio lacks a binding proof-cost and author-effort decision.** Defer queue resources, concurrency, device ownership, native instruction proofs and general offline search. Measure proof construction separately from replay, including cold builds, warm edits, invalidation, evidence size and failures. Predeclare acceptable second-author effort and compare ordinary edits against simpler K plus tests and explicit contracts. Treat 50 ms as a hypothesis, not evidence. If the second producer requires bespoke checker work, routine edits require proof expertise, or equivalent mistakes survive at comparable cost, withdraw the generalization. Only then consider lifting the line-step result to a complete loop.

## 2026-12-13, pass 2

**Input:** Laser-K-Verification.u2NM6v/panel/refocus/input.txt, SHA-256 667d3ad648707b2f721779fac2bfe37111b18af6f0b87f20dea2efc2b1f38869

**Verdict: A staged pilot is justified; a functional-verification RFC is premature.** The revised study establishes a real specification gap, distinguishes it from checker unsoundness, and substantially improves the withdrawal criteria. The remaining blockers concern what the proposed theorem establishes, how cheaply it transfers, and whether its guarantees have operational value.

### 1. The verified artifact boundary remains underspecified

The standalone ABI path emits code for an unproved return. That is not necessarily incorrect for an emission command, but it exposes a fundamental ambiguity: what prevents a consumer from treating emitted code as carrying verified claims?

**Implement first:** characterize every relevant portable ABI entry path and require that any positive verification claim be bound to the exact implementation, contract, checker semantics, assumptions and emitted artifact. Test stale evidence, changed bodies under identical spec locks, failed verification and ordinary unverified emission. Distinguish successful compilation from successful certification without imposing a new universal build gate.

This establishes evidence provenance, not source-to-native correctness. Keep that distinction explicit even after the pilot succeeds.

### 2. The first theorem combines too many independent obligations

Final values, write coverage, confinement and normal completion are materially different proof problems. The existing checker lacks memory updates; adding trace-sensitive reasoning and derived fuel bounds simultaneously risks making the pilot a test of several new mechanisms rather than one useful guarantee.

**Simplify:** first establish count and final indexed values on normal return for the actual encoded writer, from arbitrary valid initial contents. Require a successful execution control to expose vacuity. Then add modeled completion and confinement as separately evaluated obligations. Defer write coverage unless a caller requires actual stores rather than correct final contents.

Do not infer support for uninitialized storage or native store execution from the modeled theorem.

### 3. The transfer workload may not exercise the claimed reusable guarantee

The grapheme producer's caller supplies classification, while the producer proves index mapping. This is a sensible restriction, but another affine writer could succeed without demonstrating that the resulting contract is useful to a real consumer.

**Require before expansion:** independently specify the second producer's exact input-output relation and identify the downstream obligation it satisfies before freezing the checker. Include incorrect offsets, shifted ranges and unintended outside writes among negative controls. Require the actual port to consume the guarantee without new checker rules or hidden caller assumptions. Otherwise retain the result as a specialized writer experiment.

### 4. Proof-cost controls omit the largest potential expense

Warm replay and annotation limits are useful, but a cheap edit can depend on expensive checker development, certificate generation and maintenance. Two author changes can expose friction; they cannot establish generally low author effort.

**Implement:** account separately for initial theorem and checker engineering, first certification, routine edits, failed proofs and specification review. Compare total effort against direct tests and hints on both writers. Treat the second-author trial as a feasibility screen, not productivity evidence. Withdraw the stronger mechanism if its reusable benefit cannot justify its fixed cost.

### 5. The Rust comparison needs a concrete optimization hypothesis

Matching fuel obligations can artificially burden Rust if shipping Rust provides equivalent completion guarantees differently. Conversely, removing K checks without establishing their redundancy across the actual boundary would invalidate the comparison.

**Defer performance claims.** Compare shipping Rust and guarantee-matched optimized Rust separately. Roots is principally a negative control. K might outperform Rust where a checked producer contract eliminates repeated downstream range validation or permits hoisting invariant checks outside a hot loop that optimized Rust retains. Require evidence that the fact survives the call boundary, preserves failure behavior and removes actual executable work. Give Rust the same opportunity to restructure.

**Proceed in order:** artifact provenance, diagnostic/test controls, minimal writer theorem, then held-out transfer. Reassess after each stage; authorize neither broader verification machinery nor production substitution from this evidence alone.
