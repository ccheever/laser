# LLP 0008 improvement loop — GPT directional review, pass 1

**Reviewer family:** GPT
**Provider / runtime:** Codex CLI; `codex exec -m gpt-6-astra -c model_reasoning_effort="max" -s read-only --skip-git-repo-check`
**Reported model:** gpt-6-astra
**Date:** 2026-10-23 (Pacific); started 2026-10-23T09:15:28Z, finished 2026-10-23T09:21:05Z
**Redacted:** no; final response preserved in full
**Method:** cli-runner; mutually blind; pass 1 on the first draft; read-only sandbox in the repository at af5aebc92941552c2bb82a2fa6b0bb588ebfe5d6
**Runner exit:** 0
**Launch PID:** not recorded (foreground child of a harness-tracked background shell)
**Input SHA-256:** `447df30cd62c570068ab59149d3aa8f4d89b64944dcf3f6583927d92e3c4a2ea`
**Response SHA-256:** `31349f891272897a44931345465273366148d172894c341b38efd04b05edf2f0`

[observed] Independent first-pass review of the [frozen packet](0008-improvement-loop.panel-input.md): LLP 0008 as first drafted, with read access to the corpus. The seat did not see the other responses. Grok (signed out) and Muse (subscription quota exhausted until 2026-10-26) could not sit, so this pass had two seats. The response below is unabridged and advisory; it ratifies nothing.

---

1. **The primary experiment measures fresh construction, while the targets depend on maintenance and composition (§§3.2, 4).** Time to green on a new program can improve while changing an existing application becomes harder. The ladder postpones actual product modules until rung 10+, and its earlier successes need not demonstrate that ownership, callbacks, generic APIs, persistence, and host boundaries work conveniently together. This misses the central risk identified by LLP 0001.017. LLP 0001 §8.3 already calls for matched feature changes and bug fixes.

   **Instead:** keep a few cumulative, target-derived programs and make representative changes to them across rungs. Bring an actual application boundary and a systems boundary into the early rungs. Measure schema evolution, seeded bug repair, interface changes, and integration alongside initial authoring. Fresh authors can still work blind on existing code.

2. **Differential agreement is too weak to serve as the correctness oracle (§3.3).** Blind authors using the same model can independently make the same mistaken interpretation. Expected-output fixtures provide a useful anchor, but agreement on the same published fixtures cannot establish behavior those fixtures omit. For these targets, identical successful outputs can conceal different retention, cancellation, allocation, or crash-recovery behavior. Turning discovered defects into fixtures preserves knowledge; it does not supply an independent way to discover shared errors.

   **Instead:** establish correctness from target contracts, existing incumbent behavior where applicable, and independently designed properties and fault schedules. Include lifecycle and resource observations in those contracts, with some evaluation cases withheld from authors. Keep differential testing as additional evidence and a defect-finding tool. The same-model comparison remains useful for measuring authoring cost.

3. **The proposed score trends cannot reliably identify language improvement (§§6–7, 9).** A Laser/Rust ratio for a lexer written by one model is not directly comparable to a ratio for a B-tree written by another. Task choice, model familiarity, and individual authoring outcomes all move the score. Re-running previous programs provides useful runtime controls, but does not establish an authoring trend. Consequently, the three-rung rule can demand a process change despite real progress—or reward an easier selection of tasks. Allowing the loop to revise its metrics makes that ambiguity more consequential.

   **Instead:** separate capability progress from comparative improvement. Track newly supported target behavior as capability evidence. Measure improvement using a small, stable set of runtime and maintenance tasks across toolchain revisions, with matched models and repeated authoring trials when an authoring claim drives adoption. Let the loop revise its exploratory ladder freely, while retaining those reference tasks and their acceptance criteria. Cross-rung ratios should describe workloads, not determine whether the process is succeeding.

**Confidence: 78/100** that this loop, run competently for ten rungs as written, would leave Laser measurably closer to the six targets than ten further ad hoc iterations of the kind LLP 0007 records.