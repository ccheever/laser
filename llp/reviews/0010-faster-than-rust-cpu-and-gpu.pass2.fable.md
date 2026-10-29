# LLP 0010 faster than Rust on CPUs and GPUs — Claude panel review, pass 2

**Reviewer family:** Claude
**Provider / runtime:** Claude Code CLI; claude -p --model claude-fable-5-1 --effort xhigh, all tools disallowed
**Reported model:** claude-fable-5-1
**Date:** 2026-10-27 (Pacific); started 2026-10-28T02:35:28Z, finished 2026-10-28T02:41:57Z
**Redacted:** no; final response preserved in full
**Method:** cli-runner; mutually blind; second and final pass on the frozen packet; no tools (the packet's first line forbids them); repository at 9f253a7ff94f27ed394928df701f6ae00cba17d4 plus the uncommitted revision
**Input SHA-256:** `355a926c3e09d60aff822f5b9581ca10f000bab5edecb04728f14a7bf7baba70`
**Response SHA-256:** `7bc5927a90138a87b297e376d05e2ca08c492974a3208e4e70d1c1e4d255e970`

[observed] Independent review of the [pass-2 packet](0010-faster-than-rust-cpu-and-gpu.pass2.panel-input.md): LLP 0010 as revised after pass 1. The seat did not see the other pass-2 responses; the revision's §11 summarized pass 1. The response below is unabridged and advisory; it ratifies nothing.

---

**Verdict:** the revised mechanics are sound. No general backend, two CPU paths on equal inputs, Metal bulk operations first, and pricing T2 before promising it are all the right calls. The problems that remain are in what the document claims and what its stop rules measure, not in what it builds. Four of them are load-bearing.

## Fundamental issues

**1. Under its own measurement rule, "faster than Rust" is not an outcome Laser can reach. The sound thesis is parity with proofs at lower cost.**

- **Issue.** Section 2 scores every arm against the strongest Rust: LTO, PGO, best crate, hand-tuned intrinsics. Against that arm, every CPU lever in §3 is already spent. Hand-tuned Rust deletes bounds checks with unsafe code, so "checks deleted by proof" is a safety lever against the mandated comparator, not a speed lever. On the GPU the strongest arm is a hand-fused, resident Metal pipeline, which is exactly what the LLP 0001.013 demonstrator was. Generated MSL through the same vendor compiler can tie it and cannot beat it. The Summary admits this for one kernel and then claims a pipeline win from fusion and residency. That win exists only against an unfused comparator, which §2 forbids. The lexer evidence agrees: the best unproved image is still about as far from hand-written NEON as idiomatic Rust is.
- **Why fundamental.** This is the answer to ccheever's first question, it decides decision 1, and phase 2's stop rule as written fails a correct result. A proved pipeline that ties the hand-fused arm is "not faster than Rust plus a hand-written shader" and gets cut.
- **Instead.** Answer the first question in one sentence: there is no structural path to beating the strongest Rust on CPU or GPU. The path is reaching the hand-tuned ceiling with proofs attached, in far fewer agent-hours, which is what §2's thesis number already measures. Retitle the RFC to match. Make phase 2's evidence the thesis number against the hand-fused resident arm. Report speed against unfused Rust plus shader as a secondary product number, since that is what ships today.

**2. The ratchet's premise that the gap "closes by construction" is not measured by phase 3.**

- **Issue.** Phase 3 measures certificate construction and checking cost. It does not measure whether schedule-expressible images reach the free-search ceiling. The only measured win came from free search, and §4.3 itself labels part of it an uncertifiable one-off. If the schedule language captures half the win, phase 3 can succeed on cost while certified images stay far behind, and by the document's own rule T2 stays optional forever. Halide is the warning: its schedule language took years to reach hand-written speed, and its autoschedulers still trail it.
- **Why fundamental.** This is the mechanism behind "provable by default," ccheever's second question. Without a second number the experiment cannot fail for the reason most likely to kill it.
- **Instead.** Add an expressiveness gap to phase 3's evidence. On both kernels, compare the best schedule-expressible image to the best free-search image at equal inputs. Let free search feed the schedule language: a one-off win becomes a candidate pass, and the two-program rule decides promotion. T2 becomes default only when both the certification tax and the expressiveness gap are small and falling.

**3. T1 automation is the plan's critical path and is scheduled last.**

- **Issue.** Phase 1 extends the C emitter with proved bounds. Phase 4 builds the automation that produces them, and it has no place in the schedule. Section 4.2 says T1 is the default from the start, but the document does not say whether check-removing proofs are produced automatically today. The existing proofs were Lean campaigns measured in agent-hours. If the snapback4 and Exposé paths need the same, phase 1 is per-program proof work, which §8 rejects. Phase 4's own stop rule, "automation leaves most hot checks," is the one outcome that would invalidate "proof funds speed" and the T1 default together.
- **Why fundamental.** Every speed claim that is Laser's rather than LLVM's depends on checks being deleted without a human or a campaign. The plan treats that as a late add-on.
- **Instead.** Move the T1 residual-check measurement into phase 0. Run the automated prover on the lexer, UTF-8 and the chosen product paths and report what fraction of hot checks it removes unaided. That number decides whether phase 1 is "emit facts to clang" or "build the prover first."

**4. The "proved once" primitive library has nothing to prove in phase 2.**

- **Issue.** Scan, sort, compaction and tree reductions on a GPU need threadgroup memory and barriers, or several passes over global memory. Phase 2 excludes the threadgroup and barrier surface, and Lean models Laser's IR, not MSL. So in phase 2 the primitives are hand-written MSL with a Lean-proved specification. That is a trusted implementation larger than the lowerer. The mandatory barrier condition in §4.2 then has nothing in Laser to check for the only operations that have barriers. It is vacuous for bulk operations, which have none. The SVG pipeline's reductions fall into this hole.
- **Why fundamental.** Section 3 says the proofs are what separate Laser from a smaller Mojo. On the GPU in phase 2, the proofs cover maps and stencils and trust everything with synchronization.
- **Instead.** Pick one of two honest designs and name it. First: build the phase 2 primitives as multi-pass compositions of bulk operations over global memory, a pairwise tree reduction over logarithmically many passes and a Hillis-Steele scan. The generic parallel-equals-serial theorem plus a Lean proof of the composition covers them with no barriers and no new trust. The speed cost is real, and the SVG pipeline's reductions are small enough to pay it. Second: admit a minimal threadgroup-and-barrier IR for the library only, check the barrier condition on it, and call it the first slice of the tile surface. Until either lands, list the primitives in the trusted-base report.

**5. The GPU answer covers the GPU work the products have, not necessarily the work ccheever expects to move.**

- **Issue.** The document answers for bulk-shaped work, where the fragment's restrictions are the hardware's and "more naturally than Rust" holds. Much of the work moving to GPUs now is matrix-shaped, where the hard part is tiling, layout and pipelining. There Laser has nothing and Mojo and Triton have years. Deferring tile kernels until a product kernel needs matrix hardware is a fine rule, but it leaves the question as asked unanswered.
- **Why fundamental.** If the expected migration is matrix-shaped, the NOT-DOING fence on a GPU compiler is the constraint that breaks "first class," and ccheever should decide that now rather than discover it.
- **Instead.** Split the answer. Bulk-parallel product work: yes, and phase 2 builds it. Matrix-shaped work: not without a tile compiler, which NOT-DOING excludes. Ask ccheever which kind they expect. If matrix-shaped, make the MLIR-versus-own-tile-IR choice a phase 2 deliverable.

## Decisions in §9

Note on decision 1: LLP 0000.000 already places the performance ceiling at goal 2 above cheap verification at goal 5, so the decision as phrased reorders nothing. The real choice is the headline. Under §2's own rule, speed against the strongest Rust is a floor, and a floor cannot lead.

| # | Decision | My choice | Confidence |
|---|---|---|---|
| 1 | Goal order | Keep the order. Headline the thesis number: distance to the hand-tuned arm with proofs attached and agent-hours, on fragment kernels and the GPU pipeline. Parity on product paths is the floor. | 0.80 |
| 2 | CPU backend | Both paths, compared on equal inputs. Be ready to let the certified path become validation of clang output if the comparison shows clang with PGO and facts ties the fragment lowering. | 0.85 |
| 3 | First GPU target | Metal, bulk operations only. | 0.90 |
| 4 | Budget | Stop the lexer-only layers. Fund phase 3 with the expressiveness gap added, gated on the second fragment kernel. | 0.80 |
| 5 | Scope fence | Allow restricted MSL emission for bulk operations and the library. No general backend. Name the primitive library's trust status until issue 4 is resolved. | 0.85 |

The direction holds if the headline, the phase 2 stop rule, and phase 3's evidence are brought into line with §2's measurement rule, and if T1 automation and the primitive library's proof artifact are made explicit before phases 1 and 2 depend on them.
