# LLP 0010 tile compiler — GPT panel review

**Reviewer family:** GPT
**Provider / runtime:** Codex CLI; codex exec -m gpt-6-astra -c model_reasoning_effort=max -s read-only
**Reported model:** gpt-6-astra
**Date:** 2026-10-27 (Pacific); started 2026-10-28T05:12:03Z, finished 2026-10-28T05:19:18Z
**Redacted:** no; final response preserved in full
**Method:** cli-runner; mutually blind; one pass on the frozen packet; no tools (the packet's first line forbids them)
**Input SHA-256:** `bbb4fc58d4b2773bcd9949ef161c38b0255c642d0779c7a0d29dbf5fea30818b`
**Response SHA-256:** `c86b1374c7939664ed6c7ba920d0b9acff0b9597c22435748d39a5097ae9b88a`

[observed] Independent review of the [tile packet](0010-faster-than-rust-cpu-and-gpu.tile.panel-input.md): LLP 0010 §5.7 and its plan rows, as they stood after ccheever's decision 6. The seat did not see the other responses. The response below is unabridged and advisory; it ratifies nothing.

---

I would defer the full tile compiler. I see two fundamental issues.

1. **The product evidence does not control the commitment to build it.**

   §5.7 identifies decode as the likely interactive bottleneck and names four relevant kernels. But phase 5 starts once an IR is chosen and the host path exists; its gate measures matrix multiplication and fused attention. It can therefore succeed at prefill kernels while contributing little to Exposé’s actual bottleneck. Mentioning end-to-end tokens per second elsewhere does not make that a prerequisite for the investment.

   This matters because the proposed work includes a substantial GPU optimizer: layouts, staging, pipelining and matrix operations. Merely establishing that local inference uses these operations does not establish that Laser should implement their compiler.

   **Instead:** establish a working inference baseline through bound libraries, profile the chosen model, and pursue bulk operations with fused dequantization where they address measured decode costs. Start phase 5 only when profiling identifies a valuable gap that requires tile compilation—for example, a particular fusion that available library interfaces cannot express. Its acceptance gate should include that product benefit, the checked guarantees delivered and the development cost. Make §7’s tile exception conditional on this gate; authorize the bounded investigation first.

2. **The IR decision conflates the proof interface with the optimizer implementation, and one GEMM cannot resolve that choice.**

   “Lean cannot easily model MLIR” is not, under the RFC’s stated trust model, a sufficient reason to rebuild its optimization machinery. Laser can give its source tile operations and its validation IR small Lean semantics while using MLIR—or another optimizer—between them. The optimizer remains trusted for functional preservation until a refinement validator exists, exactly as the proposed custom optimizer does. Checking races and barriers alone does not establish that either optimizer preserved the matrix computation.

   Meanwhile, one regular GEMM can demonstrate a good specialized MSL implementation without demonstrating the reusable machinery needed for attention: composing matrix operations with reductions, managing intermediate layouts and reusing staged storage. Conversely, failing to approach MPS on standalone GEMM does not establish that application-specific fusion has no value. The proposed spike can therefore select or reject an architecture on the wrong evidence.

   **Instead:** define the small semantic and validation interfaces independently of the optimizer. Compare candidate implementations against those same interfaces, using GEMM plus one fused operation selected from the product profile that exercises cooperative reduction and storage reuse. Measure the actual dependency, compilation and implementation costs. Begin with a bounded set of parameterized MSL implementations; add general layout and pipeline machinery only when the selected workload requires it.

**A — First cover decode with bulk operations plus fused dequantization, and bind MLX / llama.cpp / MPS for the rest; defer the tile compiler. Confidence: 0.89.** Establish the library baseline first. Keep individual decode operations on it until Laser demonstrates competitive implementations; phase 2’s multi-pass reductions do not automatically provide an efficient inference path.

**B — If a tile compiler is built, use a small Laser tile IR emitting MSL. Confidence: 0.65.** For the restricted Metal scope described, this is a reasonable starting point with controllable dependencies. Keep the semantic interface independent of the scheduling machinery so measured needs can justify reusing another optimizer later. The supplied text does not establish an existing Metal compiler path strong enough to choose adoption now.