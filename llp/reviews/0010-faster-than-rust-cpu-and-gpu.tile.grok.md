# LLP 0010 tile compiler — xAI panel review

**Reviewer family:** xAI
**Provider / runtime:** Grok CLI; grok -p -m grok-4.7 --reasoning-effort xhigh --sandbox read-only --no-subagents --no-plan
**Reported model:** grok-4.7
**Date:** 2026-10-27 (Pacific); started 2026-10-28T05:12:08Z, finished 2026-10-28T05:16:24Z
**Redacted:** no; final response preserved in full
**Method:** cli-runner; mutually blind; one pass on the frozen packet; no tools (the packet's first line forbids them)
**Input SHA-256:** `bbb4fc58d4b2773bcd9949ef161c38b0255c642d0779c7a0d29dbf5fea30818b`
**Response SHA-256:** `1b4f01accdd9aac66ef1535f2697e2c0efc65f52dbc69361bf842789b917cea1`

[observed] Independent review of the [tile packet](0010-faster-than-rust-cpu-and-gpu.tile.panel-input.md): LLP 0010 §5.7 and its plan rows, as they stood after ccheever's decision 6. The seat did not see the other responses. The response below is unabridged and advisory; it ratifies nothing.

---

The tile addition should not proceed as written. It spends a compiler-backend budget on prefill kernels, while the proof attaches only to the part that does not create the speed. Exposé’s stated consumer does not force that.

### 1. This rebuilds a ceiling the thesis says to bind, for the regime that is not the product

The panel’s CPU decision was that a backend of our own worsens the build-and-verification goals, and that owning the scheduler does not make certificates cheap. §5.7 is that backend for matrix kernels. T2 still does not exist on the GPU. The vendor compiler, matrix-unit rounding, and the layout and pipelining passes stay trusted. What is proved is source bounds, an injective output-tile map, and a barrier check on a minimal IR. The speed sits in the trusted part. That is the same trust shape as binding MLX or llama.cpp behind a Lean-stated numerical spec, which §8 already lists, and which reaches the ceiling in the cost of a binding.

The consumer does not overturn that. §5.7 says interactive latency is usually decode, decode is bandwidth-bound quantized matrix-vector work, matrix units barely matter, and much of it is reachable with bulk operations plus fused dequantization. Phase 0 is the measurement of that split. §6 lets phase 2b run beside phase 0, so the IR spike starts before the measurement. Phase 5 then stops on matrix multiplication and fused attention against MLX and MPS — the prefill kernels — scored as tokens per second. Tile kernels are forbidden from the strict float contract. A schedule can therefore hit the gate with a different token stream, and the plan can succeed or fail without moving Exposé’s interactive number.

ccheever’s line is a hedge (“might need”), not a finding that a bound kernel cannot serve the product. Moving “GPU compiler” off NOT-DOING now spends the agent-hours the thesis said were the thing to minimize.

**Instead:** Make the phase 0 split a hard gate, and leave the tile compiler on NOT-DOING until it fires. In phase 2, cover decode as a bulk operation with fused dequantization, checked disjointness, and a device envelope, and require token agreement on a fixed prompt corpus. Bind MLX or llama.cpp for prefill and attention. Open a tile compiler only for a kernel that is on the measured critical path and that loses a required fusion if it stays a foreign call.

### 2. The source model cannot express the kernels phase 5 is scored on

A tile program is one output tile, written by exactly one program, using load, store, elementwise ops, an axis reduction, and a matrix product. Disjointness is true by construction. Pilot runs the body as plain array arithmetic. The shared theorem in §5.4 covers independent iterations and no barriers.

Fused attention is not in that set. Online softmax walks KV tiles with a carried max and sum and rescales the accumulator. That loop is ordered. Equivalence to mathematical attention is a per-kernel functional proof, not a consequence of an injective tile map. Phase 5’s evidence kernel is exactly this one.

Schedules that actually approach MLX also leave the model. Split-K has several programs accumulate into one output tile. Persistent programs own many tiles. Batch-1 decode attention is parallel over the reduction, because the output is a single row. A compiler that is forbidden those mappings has a structural gap to the hand-tuned arm, which a later tuning box cannot close.

Extending the model with carried tile state and multi-writer combines removes the by-construction proof. What remains is a kernel language whose threads are spelled as tiles. §5.2 already rejected a SIMT surface as the hardest thing to check and the easiest thing to race.

**Instead:** Keep output-stationary tiles for programs whose meaning really is plain array arithmetic, and do not promise fused attention or MLX parity inside that model. If one algorithm needs a K loop or a combine, add it as a named primitive with its own proof against the reference, the same route §5.4 used for scan, and keep it out of a general scheduler.

### 3. The race check does not see the code that can race

The new proof, beyond a bound kernel, is a checker that barriers are uniform and threadgroup accesses are race-free, on the minimal threadgroup-and-barrier IR, before that IR is printed as MSL. The same paragraph leaves the tile compiler’s own optimizations trusted until later checks cover them. Multi-stage threadgroup buffers and software pipelining are those optimizations. They are also where non-uniform barriers and shared-memory races are introduced. A pipelined schedule is a different barrier structure from the straight-line tile program.

Checking and then optimizing leaves the shipped MSL unchecked, so the mandatory barrier condition in §4.2 is not enforced on the fast path. Optimizing and then checking requires race-freedom on pipelined, multi-buffered threadgroup memory. That is a different tool from the minimal IR §5.4 anticipated, and it is past what an injective affine map gives you. The GPU checkers this document already cites get decidability by staying inside a restricted kernel shape that pipelining leaves.

Phase 5 will have to take the unchecked patterns if it wants to get near MLX. The translation-validation claim then does not apply to the artifact that runs.

**Instead:** Freeze one structured pattern — fixed pipeline depth, uniform barriers, affine threadgroup indices — and emit only code in that pattern, checked. A kernel that needs a pattern outside the checker stays a trusted, named MSL primitive with a stated spec, which §5.4 already allows.

### 4. The phase 2b spike cannot choose an IR

The spike builds one matrix multiplication two ways, both emitting MSL, and compares dependency cost, speed against MPS, and how much of the IR Lean would have to model.

MLIR does not emit MSL. §5.7 says its GPU lowering targets SPIR-V, NVVM, or ROCDL. An “MLIR emits MSL” arm is a Metal backend built in order to decide whether to build a Metal backend. Its cost and its Lean surface are the backend, not `linalg`.

One dense matmul is already a template in both stacks. It does not exercise quantized layouts, online softmax, partial edge tiles, or pipelining. The Lean surface of that matmul understates the threadgroup IR the checker would own. Speed against MPS on one shape can be a single hand-written MSL template with no scheduler in either IR. The author’s preference for an owned IR also decides the spike in advance, so that Lean can model the IR, while layout and pipelining — the part that sets the speed — stay trusted.

**Instead:** Drop the two-compiler race. After the phase 0 gate, pin the Metal matrix operations the target OS actually exposes (this document marks that knowledge uninspected) and emit parameterized MSL templates for the shapes that passed the gate. Check the structured pattern from issue 3. Open a general IR only when those templates grow a scheduler.

### Decisions

**A. First cover decode with bulk operations plus fused dequantization, and bind MLX / llama.cpp / MPS for the rest, deferring the tile compiler.** Confidence: **0.81**.

Decode is the regime §5.7 says dominates interactive latency, and it fits the bulk path already in phase 2. Binding the prefill and attention kernels takes the hand-tuned ceiling immediately and keeps “GPU compiler” on NOT-DOING. Binding vendor kernels only would push the dequantization fusion, which is the checkable part of decode, back across a foreign boundary.

**B. If a tile compiler is built anyway: a small tile IR of Laser’s own, emitting MSL.** Confidence: **0.68**.

Metal is the only target this RFC commits to. MLIR’s GPU path does not produce it, and taking MLIR pays goal 3’s dependency cost for an IR Lean still cannot model. Adopting Triton, or another existing tile compiler, still requires a Metal backend written here, plus a second semantics for heuristics that remain unproved. An owned IR is the only option that keeps one semantic object aimed at MSL. Confidence stays limited because an IR that can really host fused attention and pipelining will not stay small, and decision A is to not build it until a measured kernel forces the issue.
