# LLP 0034 and its ten sub-RFCs — OpenAI Codex, author

**Family:** OpenAI Codex, author
**Provider/runtime:** This writing session
**Date:** 2026-12-12
**Redacted:** No substantive redactions. Line endings and trailing spaces normalized.
**Method:** Author critique written before reading the outside answers for each pass. This is not an independent review. Both rounds covered the full family. Reviewers received the same text within each round. No outside answers were supplied in either prompt.

Round one refers to provisional draft number 0033. Upstream allocated that number separately before publication. The second round uses 0034. The same three-digit suffix always refers to the same proposal. The [research document](../0034-k-systems-architecture.research.md) records author dispositions. The packet digests identify the review inputs in the companion research bundle.

## 2026-12-12 · Pass 1

Input SHA-256 `546510303f74f8d8ad139cf1847072f660e926c71b45781ded45e0b501525d95`

## Author assessment

**Revise before implementing the broader interfaces.** My confidence is 90/100 in fixing the false claim first, lower in new syntax or a new backend. I wrote this draft. This is a critical author pass on the same packet, without reading either outside response. Its strength is the ability to test a single claim from code through execution.

| Draft | Assessment |
|---|---|
| 0033 | Keep the single-writer study. Define exactly when the simulator may lose a record, how a torn page is identified and which state transitions can be retried. |
| .000 | Good first slice. Handle the case where a live foreign writer never releases ownership. The drop model must not treat a missing completion as permission to recycle the bytes. |
| .001 | Fix growth immediately. The proposed effect set confuses names for unavailable facts with proven absence. Require an explicit trust and evidence rule for each negative claim. |
| .002 | Keep a limited schema with two independently checked ends. Authenticating a build and resolving live exports happen at different times. |
| .003 | Preserve the disjointness rule. Erase shape binders to current equalities before adding a type constructor. |
| .004 | Accept mapping. Function-level object reuse and a new parser both need evidence. |
| .005 | Split the first codec experiment from collection layout changes. A valid old page is a different failure from a damaged page. |
| .006 | Positive capacity and plain elements are sensible. Test a ninth specialization in a clean build and a differently ordered incremental build to catch non-deterministic policy. |
| .007 | Precommit outcome definitions, fixed matched costs and how failures count. Make semantic queries the control for the editing arm. |
| .008 | Check the preconditions of the guard itself and state which emitted operations remain trusted. |
| .009 | Correct to keep the existing backend. Separate the worker trigger, native trigger and workflow latency metrics. |

## Highest-priority concerns

1. **High, storage durability.** A checksum and sequence alone do not specify commit. Use a durable-prefix oracle with an explicit fault model. Permit a last durable unacknowledged operation, constrain duplicates by immutable request identity and never continue blindly after an ambiguous write.
2. **High, transitive claims.** Include imported code, callbacks, implicit drops and allocator fallback paths in one conformance matrix. Distinguish source absence, adapter assumptions and observed zero calls. No inference can prove a property of a foreign implementation solely from its signature.
3. **High, activation order.** Before loading, verify bundle identity. After executing initialization in a fresh restricted session, check actual exports before publishing. If initialization may have side effects, a failed activation cannot promise rollback.
4. **Medium, generic sharing.** Decide code sharing by deterministic whole-program or explicit per-module policy. Arrival order in a parallel build cannot affect which variants get monomorphized under a cap.
5. **Medium, opportunity cost.** Define a minimum end-to-end cut through storage, verification and agent tooling. Independent benchmarks and pilot parser work can follow once the same tiny program succeeds without hidden growth.

## Next step

Use the witness as a durable regression against the exact branch being changed. Keep proof claims narrow. The remaining open issue is whether a new heap guarantee is necessary at all for the first fixed container.

## 2026-12-12 · Pass 2

Input SHA-256 `a100a7096e6575c0d6eab361fdabcfac0aa4655b5f2f9715ca806d408c1f8c9d`

## Author reassessment

Proceed with the small implementation and the staged experiments, 90/100. This is the author's second pass on the text packet, prior to reading outside pass two responses. The strongest new evidence is independent reproduction on two upstream builds. The upstream CLI correction and the shared effect analysis are distinct changes.

| Draft | Disposition |
|---|---|
| 0034 | The causal sequence is now coherent. Fix the journal oracle to state whether a late completion can carry a pre-restart buffer. |
| .000 | Ready for the lexical u32 case only. Make the example match that case. A pending operation outlives a cancel request. |
| .001 | Ready for the verifier fix. Emphasize that conservative unknown effects at the ABI must fail certification. Include a cross-module negative test built against changed dependencies. |
| .002 | Keep a shared logical profile and existing C ABI. A defensive copy protects native memory but can change observable script semantics. Distinguish a retained copy and an expiring read-only loan explicitly. |
| .003 | Ready for length equality checks and split projections. Keep emitted alias promises disabled. |
| .004 | Ready for original K spans. Preserve the relation to expansion nodes across edits even when IR hashes are unchanged. |
| .005 | Start with explicit codecs. Test stale, well-formed journal pages belonging to a different generation. |
| .006 | Report-only specialization accounting resolves order dependence. Require policies for overflow, type and operator differences in keys. |
| .007 | Ready for queries. Reserve the larger trial for actual multi-file graph support. |
| .008 | Ready for the arithmetic experiment, initially trusted. Hold independent C validation as separate evidence. |
| .009 | Use the same edit traces. Keep precompiled headers, worker and native emitter decisions separate. |

## Remaining concerns and next step

The copy-versus-loan distinction is the only substantial remaining interface concern I see. A runtime that cannot supply the declared lifetime should reject that import or require an explicit owned-copy contract. Never silently change semantics. For recovery, begin with a provider that stops all writes at the crash boundary and allow stale notifications to be replayed without access to prior backing. This avoids assuming quiescence from a timeout.

My recommendation is to implement the shared verifier fix immediately, preserve the bounded slice control and report missed claims at the original location before expanding any new language surface. A real cross-turn client is still needed before persistent allocator policy.
