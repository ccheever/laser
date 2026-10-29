# LLP 0010 faster than Rust on CPUs and GPUs — GPT panel review, pass 2

**Reviewer family:** GPT
**Provider / runtime:** Codex CLI; codex exec -m gpt-6-astra -c model_reasoning_effort=max -s read-only
**Reported model:** gpt-6-astra
**Date:** 2026-10-27 (Pacific); started 2026-10-28T02:35:26Z, finished 2026-10-28T02:39:15Z
**Redacted:** no; final response preserved in full
**Method:** cli-runner; mutually blind; second and final pass on the frozen packet; no tools (the packet's first line forbids them); repository at 9f253a7ff94f27ed394928df701f6ae00cba17d4 plus the uncommitted revision
**Input SHA-256:** `355a926c3e09d60aff822f5b9581ca10f000bab5edecb04728f14a7bf7baba70`
**Response SHA-256:** `3f7611516f1b0c466d8bd88fab6299cc2c3a98697d499e108e8db6825d2974b3`

[observed] Independent review of the [pass-2 packet](0010-faster-than-rust-cpu-and-gpu.pass2.panel-input.md): LLP 0010 as revised after pass 1. The seat did not see the other pass-2 responses; the revision's §11 summarized pass 1. The response below is unabridged and advisory; it ratifies nothing.

---

The revised direction is sound overall. I would adopt it with one fundamental change.

1. **The GPU success criterion assumes an advantage that the strongest baseline can also use.** Section 6 requires beating Rust plus a hand-written shader, but the proposed advantage is fusion and residency. A tuned Rust host with MSL can use the same fused kernels and retain the same intermediate buffers. The reported residency gains demonstrate the value of that optimization; they do not establish an advantage over an equally optimized Rust pipeline.

   This matters because the stop rule could reject a successful implementation: Laser reaches the same performance with compiler-managed execution and checked source guarantees, yet fails because it does not run faster. The revision’s differentiated claim—competitive performance with proofs and less tuning effort—is stronger than this gate allows.

   I would compare equally fused, resident pipelines under the same numeric contract and make the acceptance criterion **competitive end-to-end performance plus demonstrably lower implementation or verification effort**. Measure agent-hours to reach that performance. Treat strict runtime superiority as an empirical result to establish on particular workloads. Preserve the CPU strategy where product sizes favor it.

I have no other fundamental objections. The bounded certificate experiment, explicit GPU trust boundary, and separation of source proofs from image certification adequately address the largest risks in the earlier direction. The experiment should authorize further investment based on its results; it cannot by itself establish that image certification will become economical throughout the fragment.

For §9:

| Decision | My choice | Confidence |
|---|---|---:|
| **1. Goal order** | Keep the existing order. Adopt §2’s two numbers: product performance and distance to hand-tuned performance with proofs attached. | 0.84 |
| **2. CPU backend** | C/clang/LLVM for whole programs; retain the existing certified fragment backend and compare equal optimization inputs. No general CPU backend of Laser’s own. | 0.97 |
| **3. First GPU target** | Metal, beginning with bulk operations and the SVG pipeline. Apply the revised success criterion above. | 0.96 |
| **4. Budget** | Stop lexer-only proof campaigns. Fund a bounded, two-kernel experiment composing reusable transformations that demonstrate benefits on both kernels. Measure proof construction, checking, execution performance, and engineering effort. | 0.90 |
| **5. Scope fence** | Allow restricted MSL emission and the primitive library. Keep a general CPU backend and a tile compiler outside the current scope. | 0.95 |