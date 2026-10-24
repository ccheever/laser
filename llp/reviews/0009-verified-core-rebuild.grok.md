# LLP 0009 verified-core rebuild — xAI panel review

**Reviewer family:** xAI
**Provider / runtime:** Grok CLI; grok -p -m grok-4.7 --reasoning-effort xhigh
**Reported model:** grok-4.7
**Date:** 2026-10-24 (Pacific); started 2026-10-24T17:06:40Z, finished 2026-10-24T17:11:20Z
**Redacted:** no; final response preserved in full
**Method:** cli-runner; mutually blind; one pass on the frozen packet; no tools (the packet's first line forbids them); repository at 03893b6d9353a5eac83bcc664354dcfebaafe894
**Input SHA-256:** `f99a7af57d4c5e4ccf57482c5f4a2148311a00d5d9c3fd92cc3f6e61bdb6977a`
**Response SHA-256:** `fb9ee11931856914a17ad50df14922d7debf164a7fd49de29505f7acd554fa93`

[observed] Independent review of the [frozen packet](0009-verified-core-rebuild.panel-input.md): LLP 0009 as drafted on 2026-10-24, with excerpts of LLP 0002.003 and LLP 0002.000 for context. The seat did not see the other responses. The response below is unabridged and advisory; it ratifies nothing.

---

The framing is sound if changed. I expect the evidence, as this checkpoint is defined, to favour **A**. Confidence: **72**.

## 1. S3 cannot decide A, B, or C

The checkpoint treats the cost of LLP 0002.003's scalar milestone as the decision variable for re-founding the language. That milestone is a near-identity lowering of one no-allocation fragment to sequential Arm64 words. LLP 0009's own bet is different: whether proved elaboration stays cheap as the language grows through mutation, a whole program, the heap, and tasks (§6), on CakeML's split where each layer is proved once and later programs inherit it.

Those costs move independently. A cheap S1 can mean only that a designed identity lowering is tractable, which Vale, Jasmin, Fiat-Crypto, and CakeML already suggest. An expensive S1 can mean only that NEON bit-vector reasoning is tedious. Neither result says whether an L2 or L3 elaboration is affordable. The author's pre-evidence rule makes this worse: high S3 composition cost points at **C**, which adopts still more composition (L2 and L3) before any of it has been measured. High composition cost is evidence for staying on the separate showcase track.

The checkpoint is also earlier than the question it answers. ccheever asked what three showcases would found. §7 decides after the scalar lexer alone, before UTF-8 reuse, before the speed headline, and possibly on a scanning core narrowed away from allocation (0002.003 S2's own stop rule). The feature delta is recorded and then ignored by the decision rule.

Adopting **B** or **C** here also breaks the document's own growth rule. At S3 the only proved language is L0–L1. **B** either shrinks Laser to that fragment or declares L2–L4 to be the architecture without translations. **C** does the same for L2–L3. A construct was supposed to join only with its proof.

What I would do instead: let S3 decide only whether the scalar milestone is worth publishing and whether the fragment is a stable IR to keep extending. That decision already lives inside LLP 0002.003. Keep A/B/C parked. Before any re-founding vote, require two numbers the current evidence list omits: the marginal proof cost of a second L1 program once the lexer's lowering exists (UTF-8), and the cost of one elaboration that is not an identity (a mutable record, or an arena plus bounds-checked indices, lowered into the pinned fragment). Option **B** stays unavailable until those elaborations exist. Option **C** means "the proved fragment is a backend," not "L0–L3 are now the systems language."

## 2. This L0 is not a floor for the products or for L2

The tower draws one refinement chain from async, objects, and an OS down to the instruction semantics pinned for the lexer. That semantics is sequential user-space integer and NEON code, with a memory theorem that the image reads and writes only the contract's buffers and its own stack. Three extensions change the floor, not just the top layer:

- A call ABI and spills, which L2 needs and a single lexer function can avoid. S3's composition cost does not predict composition once the allocator spills.
- Syscalls. Step 3's command-line tool needs open, read, write, and exit. Those are a platform ABI, and they are outside the lexer's instruction set.
- Allocation. The real exact2 lexer returns owned strings. Heap programs write outside the S3 footprint unless the footprint theorem is generalized. Index arenas, reference counting, and a cycle collector are runtime code plus a different memory contract.

"Only the top layer moves, then its proof is retired" is therefore false. Upper layers impose the stack, the syscall surface, and the memory contract on the layers already proved. Retiring per-build validation at L1 on the strength of the lexer freezes the wrong ABI.

The product cut has the same shape. exact2's lexer-to-parser boundary is the heap. snapback4's index is the heap. Exposé needs traps, address spaces, and a multicore memory model. A fallback that stops below step 4 is a verified sequential fragment, and it does not serve the three products that justify replacing Rust and TypeScript. Option **C**'s trusted boundary, drawn between L3 and L4, still runs through those programs, and through two memory models maintained at once.

What I would do instead: state two floors. One is the sequential user-space ISA and a fixed buffer-and-stack contract, which is what the showcases actually pin. The other is a platform model (syscalls or a capability runtime, call ABI, address space), required before any L2 whole-program claim. Keep Exposé and the JS/Wasm front as later floors with their own semantics, not as elaborations into the lexer's L0. Treat owned strings as part of the lexer claim or narrow the claim in the checkpoint text itself, so a scanning-core proof cannot be read as the product lexer.

## 3. The ladder's first hard step does not test the thesis, and its metric cannot see the dividend

Step 2 is rung 5's B-tree with cursors, offered as the proof that L2 (mutation and data structures) has L1's economics. A cursor B-tree is an aliasing problem. The feature meant to make aliasing local, second-class views, arrives at L3, two steps later. Written with real aliases, step 2 is a per-program separation-logic proof in a language that does not yet have the safety theorem, which is the cost regime §8 fears at the heap. Written the way rung 5 actually ran, with index arenas, it is another L1 bounds proof and says nothing about elaborating L2.

The acceptance metric has the same blind spot. "Proof cost per accepted line, flat from step 1 to step 3" mixes a layer's one-time establishment cost into the first program at that layer. Every step introduces a layer, so the series never observes the dividend the bet rides on: the second program at a settled layer pays for its contracts only. A healthy tower can look like an order-of-magnitude jump at step 2 because that step builds L2. An unhealthy one can look flat because two first-of-layer programs happen to have similar overhead.

What I would do instead: make step 2 a program whose mutation is local without views (an arena of owned entries, or a buffer builder) and publish the elaboration proof as the artifact. Introduce cursors only together with the view or index theorem that is supposed to discharge them. Judge the bet by marginal cost of the second program at a layer, after establishment is paid, and keep first-of-layer cost as a separate, non-gating number. The stop rule in §6 can stay.

None of this argues against the draft posture. Not starting a rewrite, and not binding the corpus before a proof exists, is the right procedural call. The change is what S3 is allowed to decide, what must be recorded before a later vote, and what the tower is not yet a model of.
