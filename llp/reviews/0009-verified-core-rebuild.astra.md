# LLP 0009 verified-core rebuild — GPT panel review

**Reviewer family:** GPT
**Provider / runtime:** Codex CLI; codex exec -m gpt-6-astra -c model_reasoning_effort="max" -s read-only --skip-git-repo-check
**Reported model:** gpt-6-astra
**Date:** 2026-10-24 (Pacific); started 2026-10-24T17:06:36Z, finished 2026-10-24T17:13:44Z
**Redacted:** no; final response preserved in full (the CLI's stderr transcript is not reproduced)
**Method:** cli-runner; mutually blind; one pass on the frozen packet; read-only sandbox; repository at 03893b6d9353a5eac83bcc664354dcfebaafe894
**Input SHA-256:** `f99a7af57d4c5e4ccf57482c5f4a2148311a00d5d9c3fd92cc3f6e61bdb6977a`
**Response SHA-256:** `5c91dcff983e2b2532c32267fd4470265ff02c256c8b5c731528be5b2a5c0a3a`

[observed] Independent review of the [frozen packet](0009-verified-core-rebuild.panel-input.md): LLP 0009 as drafted on 2026-10-24, with excerpts of LLP 0002.003 and LLP 0002.000 for context. The seat did not see the other responses. The response below is unabridged and advisory; it ratifies nothing.

---

**Framing: yes, changed.** I currently expect the evidence to favor **C**, with adoption limited initially to demonstrated layers. Successful lexer proofs would justify extending the verified core; they would not yet justify freezing the existing language and toolchain. **Confidence: 80/100.**

1. **The S3 checkpoint does not establish the premises needed to choose B.**

   S3 proves a particular scalar lexer’s frozen IR against particular machine words. It does not yet demonstrate the source link, reusable compilation proofs across materially different programs, or the economics of heap programs. In particular, inexpensive proofs for individual artifacts do not establish §2’s promised transition to translation correctness proved once for all programs.

   More fundamentally, success would not show that the existing language design obstructs verification. The successful backend could also serve the existing front end. Option A unnecessarily keeps the showcases separate, while B bundles adopting verified translations with freezing the current toolchain and demoting its specifications.

   **Instead:** make S3 a checkpoint for adopting and generalizing the verified backend. Keep the existing front end as an explicitly trusted producer, close the source-to-IR link, and redesign constructs when measured proof difficulties warrant it. Reconsider B after a reusable translation theorem, another substantially different client, and representative product changes demonstrate the benefit. S1’s vector-proof failure should likewise not automatically select A when the scalar route remains viable.

2. **“Only the top layer moves” is not supported by the proposed lower-layer contract.**

   The showcase’s theorem concerns a closed, sequential computation over supplied buffers and its stack. Whole-system guarantees need additional semantic structure: allocation and reclamation, observable interaction with an environment, foreign calls and callbacks, and interference between concurrent computations. Multicore execution also introduces memory-ordering obligations.

   These are not automatically higher-level elaborations preserving the existing theorem. A proof of sequential input/output behavior does not, by itself, preserve capability confinement or safety under interaction with other code. The relevant invariants and environmental assumptions must participate in the refinement relations. Adding them can require changes below the current top layer. Wasm and JS similarly require alternative target paths, rather than merely application constructs above an Arm64 foundation.

   **Instead:** keep the showcase’s closed theorem, but make the larger architecture a set of explicit semantic interfaces with conservative extensions and separate target backends. State how runtime state, external interactions, and interference enter those interfaces, and which properties each translation preserves. Freeze proved interfaces where possible; do not make lower-layer immutability a premise of the cost model. This does not require implementing concurrency now, but it does require acknowledging and testing the architectural extension before B.

3. **Proof cost per accepted line cannot carry the economic decision assigned to it.**

   The denominator changes meaning across this ladder. Explicit buffer code, generic source, runtime implementations, and generated instances have very different semantic density. A costly general theorem might make thousands of subsequent programs cheap; many inexpensive bespoke proofs might provide little reusable infrastructure. The proposed flat-cost and tenfold-jump rules can therefore accept the wrong approach or reject the right one.

   The evidence also needs to exercise the claimed difficulty. An AST with spans can naturally use an arena, so its inclusion does not establish that step 4 has tested the lifetime and sharing problems that motivate a general heap.

   **Instead:** separately measure fixed compiler/runtime proof investment, ordinary incremental build and certification latency, application-contract proof effort, and maintenance effort when programs or language features change. Use total cost for comparable product changes, with held-out clients that reuse the infrastructure; retain line counts as descriptive data. For the heap step, specify the required sharing, independent lifetimes, and reclamation behavior rather than assuming a named application forces them. Set budgeted continuation gates around those measurements, rather than an order-of-magnitude threshold across unlike programs.
