# Fire top-ten portfolio — GPT directional review

**Reviewer family:** GPT
**Provider / runtime:** OpenAI Codex CLI; gpt-6-astra; max
**Reported model:** gpt-6-astra
**Date:** 2026-10-20 (Pacific); completed 2026-10-21T05:17:37.582534+00:00
**Redacted:** no; final response preserved in full
**Method:** cli-runner; mutually blind; pass 1
**Runner exit:** 0
**Launch PID:** 21669
**Input SHA-256:** `327bfc4b0efb855ef61e7ac0e5e7d5a974d256263c3e8a8da0fecdb09bf28217`
**Response SHA-256:** `908a5a394a07b1fb4bad1f18483d5dd27a6cbca6a96d1622771f7c84ff90cf6c` (final response without trailing newline)

[observed] Actual independent review of the [frozen packet](0006-top-ten.panel-input.md):
all ten RFCs, LLPs 0006.025–0006.034, plus identical governing context and exact
spec excerpts. The authoring session is not counted as a reviewer. All seats
were launched together in separate temporary directories, with no peer response
included in their input. Muse was attempted but its requested model was
unavailable; it supplied no review. The packet records the reviewed revision;
subsequent synthesis or concurrent proposals were not reviewed by this seat.

[observed] The requested model and returned model label are recorded separately
where the runtime supplied a distinct label. The following is the unabridged
final response. It is advisory and does not ratify any Draft.

---

I recommend building around explicit operation ownership and reviewable component contracts. Fold honest cancellation outcomes into ordinary async semantics, add a narrow optional contract for finite-state endpoints, and reconcile admission accounting with the Draft’s reclamation rules. Keep most enforcement in resource libraries and generated adapters initially.

Preserve information-flow control as the strongest ambitious research option. Also investigate compiler-guided construction and restricted hibernatable workflows: they could materially improve agent authoring and mobile applications, respectively. Neither should become a prerequisite for the first compiler.

The confidence numbers below express confidence in the recommendation, not the probability that an experiment succeeds.

| RFC | Recommended disposition | Guarantee bought; necessary machinery | Confidence |
|---|---|---|---:|
| **025 — Protocol-checked components** | **Fold a minimal optional contract into the Draft now; experiment on dedicated checking.** | Checked endpoints follow declared finite-state exchanges and transfer ownership at specified acceptance/failure points. Foreign peers require monitors. Start with generated typestate bindings over unique resources; special protocol syntax or inference is unproven. No progress guarantee. | **87** |
| **026 — Information-flow control** | **Experiment before adoption; active ambitious research.** | Potentially prevents explicit and control-dependent disclosures within a stated execution model. This requires substantive flow analysis, including program-counter labels and mutable-state contracts; ordinary capabilities or labelled wrappers are insufficient. Keep it an optional checked fragment. | **86** |
| **027 — Composable resource admission** | **Keep as library/tooling; fold the observability clarification into the Draft now.** | Conservation of reservations bounds explicitly charged live resources, including capacity retained after cancellation. Existing unique resources, allocator wrappers, and trusted accounting boundaries may suffice. No total-RSS or latency guarantee. | **94** |
| **028 — Honest cancellation outcomes** | **Fold the minimal semantic contract into the Draft now.** | Local cancellation cannot certify external noncommitment. Unresolved operations retain an accountable disposition until transferred, resolved, or explicitly abandoned under policy. Enums and existing resource obligations should suffice; async, cleanup, and interop specifications need coordinated revision. | **98** |
| **029 — Compiler-guided construction** | **Experiment before adoption as tooling.** | Provides locally consistent construction choices and explicit remaining obligations, not completion or correctness guarantees. Requires incremental partial-program analysis, but no new application semantics or source representation. | **89** |
| **030 — Checked component placement** | **Keep as library/tooling; defer a language placement feature.** | Generated interfaces can enforce owned-message eligibility and expose authority and failure contracts. Actual isolation remains a host property. Use explicit IPC interfaces and qualified adapters; the incremental value of compiler-directed placement is not yet established. | **88** |
| **031 — Crash-safe durable state** | **Defer the dedicated verification system; retain library specifications.** | The novel compositional crash-safety proof is deferred. Existing transactional guarantees are the initial foundation. Stronger application recovery proofs would require a separate verifier and substrate assumptions, not a universal durable value category. | **80** |
| **032 — Execution-context and lock checking** | **Keep tokens and dynamic diagnostics as library/tooling; defer richer static machinery.** | Encapsulated context tokens can constrain access; dynamic dependency checks detect exercised inversions. Neither establishes general static lock-order safety. Add interprocedural context analysis only for demonstrated first-party paths that existing restrictions cannot express. | **85** |
| **033 — Device-memory ownership** | **Keep adapter-specific typed leases as library/tooling; defer compiler extensions.** | Checked clients obey the adapter’s declared access, mapping, and coherence transitions. Unique resources and scoped views appear sufficient initially. Hardware and driver correctness remain trusted; add machinery only for a demonstrated aliasing or transition-enforcement gap. | **93** |
| **034 — Hibernatable tasks** | **Experiment before adoption as an optional workflow transform.** | Can check persistence eligibility and generate versioned continuation states. Correct resumption also requires storage, authority revalidation, and ownership/fencing contracts. It needs transformation and eligibility checking, but ordinary async need not change. | **81** |

My five fundamental concerns, most serious first, are:

1. **The current cancellation contract can preserve memory safety while losing the meaning of an operation.** Returning `Err(Cancelled)` and safely retaining buffers does not tell the caller whether retrying duplicates a write or service action. This is a present semantic gap, rather than a speculative enhancement. Adopt 028’s distinction between waiter state, commitment knowledge, and retirement. Require an accountable operation obligation wherever cancellation could otherwise discard an unresolved effect. Scope exit may transfer that obligation to a supervisor with an explicit policy; it must not implicitly claim rollback or promise eventual resolution. Do not require every read or pure wait to use the richer contract.

2. **IFC’s value depends on protecting a useful end-to-end path, not merely a sound isolated fragment.** A checker could be sound yet practically ineffective if logging, serialization, callbacks, or foreign adapters repeatedly require broad declassification. The decisive question is whether a useful service can retain both sensitive access and communication while permitting only narrow releases. Define observable traces, including asynchronous outputs and failures, before claiming noninterference. Then require one realistic protected path with a small, reviewable trusted boundary. This concern supports a serious research investment: it is precisely where capabilities alone leave a substantial gap.

3. **Admission conflicts with the Draft’s blanket unobservability of physical reclamation.** If capacity becomes available only after actual release, admission success can expose release behavior. The RFC recognizes this, but selecting it requires changing the governing language text. Permit declared capacity and retirement events to be observable under target-specific environment contracts. Preserve the distinction between deterministic logical close and host-dependent capacity return. Otherwise an implementation must either violate the stated semantics or release accounting credit before the backing resource is safely reusable. The guarantee should remain conservative accounting over named categories.

4. **Exposé does not establish that Fire owns kernel or device protocols.** A driver-shaped model can validate a mechanism while demonstrating little benefit for first-party services using Linux and vendor substrates. That weakens the immediate case for new interrupt-context, lock, and physical-memory machinery. Select an actual owned boundary before expanding these proposals. If the existing platform API completely handles mapping and coherence, a coarse lease is the useful Fire abstraction. If a first-party media or native service genuinely owns synchronization transitions, elevate the corresponding narrow checks. This is a question of where the guarantee applies, not an objection to high implementation cost.

5. **The portfolio must not become a universal obligation calculus before individual mechanisms earn it.** Protocol state, reservation conservation, confidentiality, execution context, and crash recovery are different judgments. Combining their inference would create substantial coupling and threaten the shared edit budget without demonstrated benefit. Reuse unique resources, explicit signatures, revision-bound facts, and query presentation; keep specialized analyses separate. Mandatory local checks must fit the aggregate warm-edit budget. Expensive proofs can run asynchronously, with unknown results remaining unproved. The rationale for this restraint is architectural independence and useful feedback, not cheapness.

I would rank the first five investigations as follows:

1. **Cancellation plus admission on one external-operation lifecycle — 028 and 027.** Use a write with lost acknowledgement and an operation retaining a large buffer after cancellation. Exercise fan-out, transfer to a recovery owner, delayed retirement, and unavailable status. Compare ordinary outcome/resource libraries with any additional enforcement. Independently measure retained resources as well as accounted capacity. Success means callers cannot silently convert uncertainty into “did not happen,” and cancellation cannot prematurely return credit. This comes first because it tests contracts reused by several other proposals. If libraries enforce both properties cleanly, stop adding language machinery while retaining the semantic corrections.

2. **Finite-state endpoints on a subscription and one service — 025.** Generate ordinary typestate bindings first, preserving the incumbent transport and legitimate traffic. Test stop/update races, peer death, duplicate replies, and transfer failure. Then determine whether a dedicated checker catches additional mistakes or materially simplifies construction and review. Prioritize local conformance and explicit failure ownership; leave multiparty reasoning and progress outside the investigation. I would lower its priority if ordinary generated bindings provide the complete useful guarantee with low maintenance cost, and raise it if protocol evolution repeatedly breaks ownership or cancellation behavior.

3. **Construction frontiers against strong existing tooling — 029.** Fire’s agent-native goal makes this unusually consequential even though it introduces no application semantics. Compare typed context plus good diagnostics, checked structural patches, and guided construction using matched tasks and total token/time accounting. Include branch revision and resource cleanup, where a locally admissible choice may later need reversal. Advance only for meaningful improvement in completed correct tasks or total task cost. A prototype can test interaction quality before Fire exists; it cannot establish Fire ownership-analysis latency. If the frontier merely restates available context at greater cost, drop it.

4. **A sound, useful confidentiality fragment — 026.** Use the proposed contacts/photo scenario with legitimate logging, networking, and user-selected exports. Establish the small calculus and policy first, then compare meaningful paths against capability separation and library taint. The question is whether legitimate dual-authority code can stay checked without routine broad releases. This could move above 029 if the fragment achieves useful end-to-end protection with manageable boundary contracts. Stop or narrow it if protected information exits the checked fragment before almost every interesting operation. High implementation cost alone would not change my selection.

5. **Generated durable continuations against explicit durable jobs — 034.** Test one transfer/sync workflow across crashes, revoked permissions, incompatible upgrades, and competing resumptions. The differentiating evidence is reduced continuation bookkeeping and fewer capture or migration errors while preserving explicit recovery obligations. Reclaimed process memory alone is insufficient: an explicit state-machine library can also release it. Advance if generation removes substantial work that authors otherwise repeat. Lower its priority if authors still specify nearly every continuation and migration manually. Keep its storage foundation conventional initially; it should not wait for 031’s verification research.

These are investigations to select mechanisms, not five mandatory compiler subsystems. I would reopen 031 sooner if useful application invariants span multiple transactions and ordinary transactional boundaries fail to make their recovery reasoning manageable. I would elevate 032 or 033 upon evidence of a first-party component owning the relevant native transitions. For 030, repeated costly migration between actual placements would justify reconsideration; speculative placement flexibility would not.

The consequential dependencies are narrow. Protocols can carry cancellation outcomes and reservations, but neither requires protocol syntax. Admission and device leases share a retirement boundary; returning a permit at logical close would break both. Hibernation must durably preserve unresolved-operation identity and resume ownership, but it can use a conventional transaction system without crash-proof research. Placement must preserve outcome semantics and authority, while IFC additionally constrains what crossing that boundary may disclose. Context checking concerns whether synchronization calls are legal; device protocols concern whether memory access is valid. Neither substitutes for the other.

Construction tooling should display these obligations through the existing revision-bound query model. It should consume their results without making its own success depend on every optional analysis being available.

I recommend a small Draft core of honest operation outcomes and optional endpoint contracts, supported by libraries for accounting and adapters. Fund bounded research in construction guidance, IFC, and durable continuations; defer general placement, crash-proof, lock, and device compiler systems until their distinct value is demonstrated. **Overall confidence: 88/100.**
