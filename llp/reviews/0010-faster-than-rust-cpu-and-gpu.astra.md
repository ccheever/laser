# LLP 0010 faster than Rust on CPUs and GPUs — GPT panel review

**Reviewer family:** GPT
**Provider / runtime:** Codex CLI; codex exec -m gpt-6-astra -c model_reasoning_effort=max -s read-only
**Reported model:** gpt-6-astra
**Date:** 2026-10-27 (Pacific); started 2026-10-28T02:24:15Z, finished 2026-10-28T02:33:03Z
**Redacted:** no; final response preserved in full
**Method:** cli-runner; mutually blind; one pass on the frozen packet; no tools (the packet's first line forbids them; read-only sandbox); repository at 9f253a7ff94f27ed394928df701f6ae00cba17d4 plus the uncommitted draft
**Input SHA-256:** `cb663d9d45bdfdf3a3a00c6b8f4a2651436c5a5da00ac1c6b1d1230cd17ce282`
**Response SHA-256:** `a94f3fc0a031728313bb302f0f989542b7fccf3857436f2fed66285b13f9a294`

[observed] Independent review of the [frozen packet](0010-faster-than-rust-cpu-and-gpu.panel-input.md): LLP 0010 as drafted on 2026-10-27. The seat did not see the other responses. The response below is unabridged and advisory; it ratifies nothing.

---

1. **The proof ratchet assumes its hardest architectural result.** Designing certificate formats does not establish that certificates can be generated cheaply, checked cheaply, or composed across optimizations. A simulation relation can contain essentially the same difficult, program-specific proof work the proposal intends to eliminate. Likewise, “fraction of instructions certified” does not establish end-to-end refinement: correctness depends on control flow, state relations, and assumptions between certified regions.

   This is fundamental because the proposed transition to provable-by-default—and the reassignment of existing proof work—depends on that economics working. I would move a reusable-checker experiment ahead of broad backend development: certify interacting transformations on two substantially different kernels, compose their guarantees, and measure both certificate construction and checking. Track complete certified kernels and their trust boundaries, rather than instruction coverage.

2. **The own-backend recommendation rests on an unsupported exclusion of LLVM.** T2 requires validating the emitted image; it does not inherently require proving the compiler that produced it. Validating selected LLVM outputs for the restricted fragment might be expensive, but the draft does not establish that it is impractical. Conversely, controlling the optimizer does not by itself establish affordable certification.

   This matters because a speed-first decision otherwise commits Laser to recreating an optimizing backend before testing the route the RFC itself calls fastest. The existing comparison also does not isolate backend quality from specialization, check removal, and profile-guided layout. I would use the existing C/LLVM route for immediate performance work, retain the narrow certified backend, and compare both under equivalent optimization inputs. Use the checker experiment to determine which route actually buys affordable certification.

3. **The proposed GPU theorem covers less than the GPU programming model.** Independent iterations with disjoint writes support the stated parallel-equals-serial argument. Scan, sort, reductions, tiled implementations, and fusion additionally require reasoning about dependencies between stages, synchronization, and numerical contracts. Disjointness alone does not establish that a changed schedule preserves those properties.

   This breaks the claim that strategy changes need no new proof beyond occasional index-map checking. It also leaves Laser’s own lowering to shader source outside the explicitly named trusted boundary. I would start with a small operator set and explicit stages, prove each operator’s implementation against its numerical contract, and check the legality of scheduling transformations. Until those transformations are validated, name Laser’s GPU lowerer alongside the vendor compiler as trusted. A reusable parallelism theorem remains useful, but is one component of this design.

4. **“Failure to prove costs a check, not a build” cannot uniformly govern T1.** Bounds checks have straightforward runtime enforcement. Race freedom and barrier participation generally do not have an equivalent local check: discovering conflicting writes after execution does not undo a race, and trapping one lane can prevent other lanes from completing a barrier.

   This is a safety-model decision, not an implementation detail. I would distinguish optional proofs that remove checks from mandatory conditions for GPU execution. Establish the latter structurally, discharge them before launch, or select a safe CPU fallback. Where neither enforcement nor fallback exists, reject that GPU lowering. The universal promise should apply only to properties with a defined, sound runtime enforcement mechanism.

For §9, my choices are:

| Decision | Choice | Confidence |
|---|---|---:|
| Goal order | **Yes, provisionally:** make measured performance lead on product-relevant workloads, while tracking compilation and development cost. | 0.75 |
| Backend | **LLVM/C for the immediate speed path**, retaining the existing certified backend and testing both validation approaches before expansion. | 0.90 |
| First GPU target | **Metal**, given the products, hardware, and existing consumer evidence. | 0.98 |
| Budget | **Stop further lexer-only proof campaigns**, but fund the reusable-checker experiment before committing to the full phase-1 backend program. | 0.85 |
| Scope fence | **Permit restricted Laser-to-MSL compilation; defer a broader own-CPU-backend commitment** until the comparative experiments justify it. | 0.90 |