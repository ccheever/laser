# LLP 0014 Phase 2+ Plan (Pass 1) — GPT panel review

**Reviewer family:** GPT
**Provider / runtime:** Codex CLI; `codex exec -m gpt-6-astra -c model_reasoning_effort="max" -s read-only`
**Reported model:** gpt-6-astra
**Date:** 2026-12-11 (UTC); started 2026-12-11T09:15:50Z, finished 2026-12-11T09:21:37Z
**Redacted:** no; final response preserved in full
**Method:** cli-runner; mutually blind; Pass 1 on the frozen packet; no tools; read-only sandbox
**Input SHA-256:** `6a57246382acb08c51047820a07fa68a01a1b4a6a68b3cc7cd6cc0255dfcab7d`
**Response SHA-256:** `a42d2d1f3b7e7f8ecbfabe358f495d0e1e1f60ec40aa76f7713cdb85ee11e2d4`

[observed] Independent Pass 1 review of the [frozen Pass 1 packet](0014-laser-v2-phase-2-and-beyond.pass1.panel-input.md): LLP 0014 as drafted on 2026-12-11 before revision. The seat did not see the other responses. The response below is unabridged and advisory; it ratifies nothing.

---

**Overall verdict: not ready.** Based solely on the supplied text, these are [inferred] architectural findings, not independently verified implementation findings.

1. **Generated FFI needs a cross-language ownership contract.**

   Converting slices and status codes does not establish safety for buffers retained across VM turns, fuel pauses, or callbacks. Laser’s must-consume guarantee also stops at the Rust boundary: safe Rust permits forgetting a value. A lease protecting borrowed memory cannot rely solely on its destructor to prevent the VM from accessing that memory after the borrow ends.

   This is fundamental because A1–A3 depend on this boundary, and failures here invalidate the safety guarantees on either side.

   **Do instead:** Specify borrowing duration, retention, ownership transfer, callback/reentrancy rules, and `may_gc` effects for each exported operation. Start with synchronous, non-retaining exports. Retained buffers need owned storage or a protocol whose memory safety survives a forgotten handle. Generate safe wrappers only for contracts the generator can enforce.

2. **Target B needs an explicit VM–host execution and resource protocol before its scheduler architecture is settled.**

   One Laser event loop and interchangeable `os`/`sim` implementations do not automatically control `ibex3`’s promises, allocations, clock/RNG access, or native host calls. Likewise, abandoning a realm does not establish that outstanding host operations have relinquished its memory and leases. A Laser allocation sub-budget does not necessarily constrain allocations inside the linked VM.

   These are prerequisites for tenant isolation, deterministic replay, and safe cancellation—the central Target B claims.

   **Do instead:** Define one authoritative scheduling protocol covering VM completion, fuel pause, host-operation suspension, resumption, and cancellation. Specify which allocator and capability govern every VM/host effect. Before the full router, build one live request that suspends on a host operation, resumes, and survives cancellation and OOM under both platforms. Make that the architecture gate.

3. **Phase 4’s verifier-removal claim exceeds the described certificate coverage.**

   Octagon invariants and Farkas certificates cover a linear arithmetic fragment. They do not, as described, certify all proposed uninterpreted-function reasoning, quantified instantiation, ownership/effect obligations, or the correspondence between the seam model and the executing VM. Hash binding establishes artifact identity; it does not establish those semantic connections.

   This is fundamental because removing checks using an unchecked part of the proof pipeline leaves that component in the TCB. A natively compiled Lean checker also has a compilation/runtime trust path; the explicitly bounded Alive2 work leaves the native compiler/backend trusted.

   **Do instead:** Enumerate the obligations and remaining trusted components at each edge. Independently validate every certificate used to justify check elimination, including its connection to the actual `TypedIR`. Retain trust in components whose results lack that coverage. Define the supported Core-C semantics early and validate one real function end to end before committing to broad Lean/lift-back closure or its LOC estimate.

The directional calls are:

| Fork | Call | Confidence |
|---|---|---:|
| **1 — A3 dispatch** | **Make computed-goto the sole required Phase-2 backend.** It matches the supplied live target. Keep `musttail`/`preserve_none` as a later experiment justified by measured benefit; dual backend support should not block A3. | **95/100** |
| **2 — Linking boundary** | **Both, with live Cargo integration as the acceptance gate.** Standalone harnesses support iteration. A1/A2 fit `.a` libraries; A3’s computed-goto integration needs generated code inside the dispatcher’s translation unit/function. Separately compiled handlers cannot share that function’s labels. | **97/100** |
| **3 — Linear versus affine** | **Keep the split.** Make ownership compositional: an automatically dropped container cannot silently discard live protocol obligations in its elements. Represent cleanup explicitly in IR; end projections before cleanup, and permit `tailcall` only after obligations are discharged or transferred. | **94/100** |
| **4 — Ordering** | **A2 first, after a minimal live ABI smoke test.** Begin with a real verifier slice exercising CFG joins, allocation failure, and early-exit cleanup. Complete A2 before full SIMD A1, then A3. This tests the least-established language capabilities earliest. | **95/100** |
| **5 — Phase 3/4 sequencing** | **Settle the VM–host protocol and proof-boundary contracts early; deliver B before broad Phase-4 formalization.** Run a small witness/lift-back pilot alongside A2 to expose representation problems. Keep initial HTTP/TLS scope explicit so transport expansion does not become an accidental prerequisite. | **93/100** |
