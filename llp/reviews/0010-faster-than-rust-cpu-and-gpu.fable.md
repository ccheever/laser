# LLP 0010 faster than Rust on CPUs and GPUs — Claude panel review

**Reviewer family:** Claude
**Provider / runtime:** Claude Code CLI; claude -p --model claude-fable-5-1 --effort xhigh, all tools disallowed
**Reported model:** claude-fable-5-1
**Date:** 2026-10-27 (Pacific); started 2026-10-28T02:24:17Z, finished 2026-10-28T02:28:19Z
**Redacted:** no; final response preserved in full
**Method:** cli-runner; mutually blind; one pass on the frozen packet; no tools (the packet's first line forbids them); repository at 9f253a7ff94f27ed394928df701f6ae00cba17d4 plus the uncommitted draft
**Input SHA-256:** `cb663d9d45bdfdf3a3a00c6b8f4a2651436c5a5da00ac1c6b1d1230cd17ce282`
**Response SHA-256:** `5e2433476edfc4673941805b0be44f42fc77873da5fe47f6f6efd66280fc844f`

[observed] Independent review of the [frozen packet](0010-faster-than-rust-cpu-and-gpu.panel-input.md): LLP 0010 as drafted on 2026-10-27. The seat did not see the other responses. The response below is unabridged and advisory; it ratifies nothing.

---

Four fundamental concerns. None says "don't do this." All four say the RFC has the right mechanisms wrapped in the wrong framing. The T1 tiering and the GPU fragment argument are the strongest parts of the draft and I would keep them as written.

**1. The headline metric measures build flags and agent effort, not the language.**

**The issue.** §2 makes the claim "geometric mean against idiomatic Rust on a seven-program suite." Three of the five levers in §3 are available to Rust by flags. No-alias is already in rustc through mutable references. Closed world is link-time optimization with one codegen unit. Profile-guided optimization is one cargo flag. An idiomatic arm built without those measures defaults, not languages. The two levers that are genuinely Laser's, deleted checks and agent search against a checkable reference, apply only to fragment-shaped code. Four of the seven suite programs are not fragment-shaped. JSON, hash tables and a decompressor need pointers, allocation and recursion, which §4.5 puts behind a boundary with no own-backend path. So the promised number would be produced mostly by code the thesis does not cover.

The evidence in §1.1 is also thinner than stated. The figure that "beats idiomatic Rust" is one file, measured against clang on Laser's own C output, after the S4 search spent tens of agent-hours on one loop. Projected onto the per-file geometric mean, Rust is still ahead:

| Relative to hand-written NEON | Dev file | Per-file geomean |
|---|---:|---:|
| Idiomatic Rust | 1.85× | 2.02× |
| Best unproved Laser image, implied from 0.95× arm (c) | 1.80× | ~2.18× |

**Why it is fundamental.** Goal 2 in LLP 0000.000 is a high performance ceiling. The RFC quietly replaces it with a typical-case mean and then proposes reordering the goals to chase that mean. Agent search against a spec works on Rust too. Arm (b) is the proof, since agents can already write NEON that runs well ahead of idiomatic Rust. What only Laser can offer is a fast kernel that arrives with a proof it is correct. A speed-first headline competes on the one axis where Laser is least differentiated and makes it a smaller Mojo.

**Instead.** Keep the goal order. Make the headline "distance to the hand-tuned arm, with T1 proofs, on fragment-shaped kernels," with agent-hours to reach it as the cost axis. The UTF-8 validator already scores 1.0 on that metric. Keep a secondary floor: the whole-program suite through the C path must not be slower than Rust built with LTO and PGO. Build every Rust arm with those flags or the comparison is not of languages.

**2. The ratchet cannot close where the speed comes from, unless search is over strategies rather than code.**

**The issue.** §4.3 says certificate coverage reaches 100% without a rewrite. §3 lever 4 says the speed comes from agents reshaping hot loops. §4.5 admits those reshapings need one-off proofs. The three cannot all hold. The certified-instruction fraction will rise on cold code and stall on exactly the kernels the headline depends on. That is the tension ccheever asked about directly, and the RFC's answer hides it in a bullet.

**Why it is fundamental.** This is the load-bearing claim behind "provable by default follows from provable when you need it." If agents search over machine code, the gap between unproved and certified is permanent and every hot kernel exists as two artifacts forever. If agents search over the parameters of certified transformations, the gap closes by construction.

**Instead.** The RFC already has the right design, but only for the GPU. §5.7 says strategy changes do not change meaning and need no new proof. Make the CPU identical: a schedule layer over certified passes, in the Halide sense. Tiling, unrolling, register-state promotion, inlining decisions and block layout become parameters to passes whose certificate kinds are checked once. Route (b)'s layers and the 128-bit lane surface were already converging on this. Agents then search schedules, the frozen IR and Pilot remain the reference, and the only uncertified residue is what the schedule language cannot express. That residue is the honest, measurable tension, and the 5 to 20% residual in §4.5 becomes the cost of extending the schedule language rather than a permanent tax.

**3. On the GPU, bulk operations are a template library and tile kernels are a compiler. Build only the first.**

**The issue.** §5.2 puts three levels into phase 2. Level 1 lowers to parametrized Metal Shading Language kernel templates, fusion between adjacent operations, and the host contracts LLP 0001.013 already designed. That is cheap, and it is what the one known product consumer needs, since the SVG filter pipeline is stencils, elementwise maps and reductions. Level 2 is the Triton middle end: threadgroup memory management, software pipelining, layout selection and matrix-unit targeting. That is a GPU compiler, which is what NOT-DOING excludes, and no product in the goals is stated to need matrix hardware.

The theorem claim is also broader than what it covers. "Parallel equals serial, proved once" holds for map, stencil, gather and disjoint scatter. Scan, sort and compaction are not interleavings of a serial loop. They are algorithms whose correctness rests on associativity and a particular tree, and each needs its own proof.

**Why it is fundamental.** Scope and trusted base. Phase 2 as written is the largest engineering item in the RFC, and its stop rule drops tile kernels only after they fail to beat a hand shader. That is the wrong default given the product evidence.

**Instead.** Phase 2 is bulk operations as MSL templates, fusion across them, and the generic theorem for the independent subset. Scan, sort and compaction become a verified-once primitive library, which is still the "prove a layer once" economics of LLP 0009 and is honest about coverage. Tile kernels enter only when a product kernel needs matrix units, and the MLIR-versus-own-tile-IR question is decided then. Name the win mechanism against the Rust plus hand-shader arm explicitly: fusion and residency across kernel boundaries, which LLP 0001.013 already measured at 1.6 to 2.2×. A single kernel through the same vendor compiler can at best match the hand shader.

**4. The backend decision is a false choice. The hybrid already exists.**

**The issue.** §4.4 poses own backend or LLVM. Phase 1 then says "general passes over the fragment," and §4.5 says pointers, concurrency and foreign calls sit behind a boundary. So the actual design is an own certified backend for the fragment and C through clang for everything else. That is the status quo plus generalization, not a new backend. As posed, the decision reads as "write a general-purpose compiler," which NOT-DOING protects against and which issue 1 shows the suite would then depend on.

**Why it is fundamental.** It decides what the NOT-DOING movement in §7 means, and whether "T2 by default" is 100% of fragment instructions, which is reachable, or 100% of all instructions, which requires the general backend and never arrives.

**Instead.** Decide "own backend for the fragment, C or LLVM for the rest, until the fragment grows." Define the T2 metric over fragment instructions. Keep LLVM IR emission as a comparator only. The ratchet then has a concrete reading: code moves from the C path into the certified fragment path as the fragment grows, and that movement is what gets measured.

**Decisions for §9.**

1. **Goal order.** Do not reorder. Adopt T1 by default and the image-proof ratchet. Measure the ceiling on fragment kernels against hand-tuned arms, not a mean against idiomatic Rust. Confidence 0.75.
2. **Backend.** Own certified backend for the fragment, C through clang for the rest, LLVM IR as a comparator only. Confidence 0.8.
3. **First GPU target.** Metal, bulk operations only, emitted as MSL templates. Confidence 0.9.
4. **Budget.** Yes, stop route (b)'s lexer-specific layers, on the condition that phase 1 passes are built as schedule-parametrized certified passes rather than general passes with certificate formats "designed but not yet checked." Without that condition the move trades proved work for unproved work. Confidence 0.65.
5. **Scope fence.** Move "own backend for the fragment" off NOT-DOING. Keep "general-purpose compiler backend" and "GPU compiler" on it. Add "GPU bulk-operation emitter" as explicitly allowed. Confidence 0.7.
