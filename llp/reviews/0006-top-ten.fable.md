# Fire top-ten portfolio — Claude directional review

**Reviewer family:** Claude
**Provider / runtime:** Anthropic Claude CLI; claude-fable-5-1; xhigh
**Reported model:** claude-fable-5-1
**Date:** 2026-10-20 (Pacific); completed 2026-10-21T05:16:33.584270+00:00
**Redacted:** no; final response preserved in full
**Method:** cli-runner; mutually blind; pass 1
**Runner exit:** 0
**Launch PID:** 21668
**Input SHA-256:** `327bfc4b0efb855ef61e7ac0e5e7d5a974d256263c3e8a8da0fecdb09bf28217`
**Response SHA-256:** `c869fde8ff014e808bcac270ba855763640a8bf525af3486fe334595f973c87c` (final response without trailing newline)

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

**Direction in one line.** Fold two small contracts into the Draft now, run one library-sufficiency experiment that tests five RFCs at once, run two product experiments against Exposé, keep information-flow control as the funded moonshot, and defer the two proposals that cannot be measured until a Fire checker exists.

## Dispositions

| RFC | Disposition | Guarantee bought | New language machinery | Conf |
|---|---|---|---|---|
| 025 Protocols | Split. Fold consuming state transitions on unique resources now. Experiment with a standalone peer-duality checker and generated adapters. | Checked endpoints follow the declared order and transfer ownership once. Not liveness. | Spec clarification only. Duality checking is tooling. | 70 |
| 026 IFC | Split. Fold co-grant visibility into authority manifests now. Experiment with a restricted checker over frozen data, threat model first. Moonshot. | Noninterference for explicit and branch flows inside the island. | Eventually yes, opt-in. None now. | 50 |
| 027 Admission | Library and runtime policy. Fold one sentence: charges return at retirement, not at close. | Conservative bound on accounted classes only. | None. A budget capability plus permit resources. | 75 |
| 028 Outcomes | Fold now. | Cancellation never certifies non-execution. Unresolved effects transfer to an accountable owner. | None. Amend resources and async sections plus a standard enum. | 88 |
| 029 Guided construction | Defer the action frontier until a checker exists. Fold resource facts at a hole into the context query. | Fewer invalid constructions. Unmeasured. | None. Query API. | 65 |
| 030 Placement | Tooling. Fold a boundary-eligibility rule. Experiment on one Exposé service. | Declared contract preserved across in-process and out-of-process. | Minimal. An eligibility derive. | 65 |
| 031 Crash-safe | Split. Fold declared durable claims into evidence records as unproven claims. Defer machine-checked verification. | Callers compose declared recovery invariants that crash schedules can falsify. | None now. A separate checker later. | 68 |
| 032 Context and locks | Library plus dynamic order checker. Fold guard-as-resource composing existing restrictions. Defer interrupt vocabulary. | No sleep or allocation under a declared context. Lock order is dynamic. | None. | 72 |
| 033 Device memory | Library. Defer compiler work until a first-party adapter owns the transitions. | Checked clients obey the adapter's declared mapping protocol. | None. Same transition mechanism as 025. | 75 |
| 034 Hibernation | Experiment after 028, reusing the existing async state-machine lowering. | Resumable checked continuation with revalidated authority. | Yes if adopted. An opt-in transform plus a checkpoint eligibility check. | 58 |

Nothing is rejected outright. Each RFC already disclaims its own overreach, and I agree with those disclaimers. The rejections that matter are of specific claims: liveness from protocol duality, a total process-memory bound, whole-OS confidentiality, and transparent RPC.

**The shared mechanism.** Six of the ten proposals instantiate one pattern that the Draft already nearly supports. A unique resource exposes operations that consume the current state and return the successor state. Protocol endpoints, device-memory mappings, lock guards, budget permits, and must-resolve operations are all this. The spec already has unique moved values and methods that take ownership of self. What it does not say explicitly is three things. A consuming transition satisfies the close obligation only if the successor carries it forward. A copyable handle can observe a resource but can never advance its state. Scope exit may transfer an unresolved resource to a declared accountable owner instead of closing it. Those three sentences are the first contract to fold. They cost nothing in the compiler beyond what linearity already requires, and they convert 025, 027, 032, and 033 from compiler subsystems into libraries whose sufficiency can be tested.

The second contract is 028. The outcome triple of not committed, committed, and unknown is a standard-library enum. The rule that a must-resolve operation cannot vanish through generic cleanup is a one-paragraph amendment. It is the root of the dependency graph, so it goes first.

**The ambitious bets I keep.** Information-flow control is the proposal with the largest upside for Exposé, because agent-authored apps holding both private data and network access is exactly the mobile threat. I keep it as research despite its cost. Fire's deeply immutable frozen data makes a sound first island cheaper than the RFC assumes: labels on frozen values do not face the mutable-alias unsoundness that sinks most IFC attempts. The experiment should restrict the checked fragment to frozen values and unique moved values, exclude managed mutable objects, and deliver a threat model and small calculus before any detector. Hibernation is the second bet. The RFC underestimates how much the compiler already has. Async functions already lower to state machines with named suspension points, and the existing rule that no view is live across an await removes the hardest ineligible capture by construction. The remaining hard parts are code identity, fencing, and external outcomes, and 028 supplies the last.

## First investigations

1. **Honest outcomes and scope-exit transfer.** Amend the Draft, then run the lost-acknowledgement write under adversarial schedules with the three outcome shapes. Cheap, foundational, and it exposes the conflict in concern one. Nothing would move this out of first place.
2. **Library-sufficiency test of resource transitions.** Implement a subscription protocol endpoint, a device mapping lease, a lock guard, and a budget permit as libraries on the clarified resource rules, in a host language if Fire's checker is not ready. Seed every fault the four RFCs list. This single experiment decides whether 025, 027, 032, and 033 ever need compiler work. If handle aliasing or obligation transfer escapes the library, the language contract widens and 025 rises to a compiler item.
3. **Hibernatable continuation capture.** Prototype the checkpoint eligibility check on the async lowering, with crash-before-and-after-effect cases and a racing duplicate resume. If the generated states still require authors to write the whole state machine by hand, stop.
4. **IFC threat model and frozen-fragment calculus.** The deliverable is a document and a tiny checker, not a product feature. If the Exposé broker's user-mediated pickers turn out to cover every real contacts-plus-network case by isolation alone, this drops to defer.
5. **Placement of one Exposé service.** Run the conventional IPC baseline against the checked boundary contract with kill, revoke, and large-payload cases. If the eligibility rule catches nothing the generated adapter does not, placement stays tooling.

Two facts would reorder this list. If Exposé first-party services own dmabuf or V4L2 synchronization transitions, 033 joins investigation two as a real adapter rather than a model. If snapback defect data shows message-order bugs dominate, the duality checker from 025 moves ahead of hibernation.

**Dependencies and conflicts worth tracking.**

- 028 is consumed by 034, 030, 025, and 027. None of those can be specified honestly before it.
- 025, 027, 032, 033, and the must-resolve rule in 028 share the resource-transition contract. Adopt it once.
- 030 and 034 need the same boundary-eligible type class: frozen data, transferable resources, and explicit identity. Define it once and let both use it.
- 027 makes resource pressure observable, which conflicts with the Draft's unobservable reclamation timing and with deterministic replay across targets. The existing capability environment contract is the right place to declare it, so no new mechanism is needed, but the conflict must be written down.
- 026 and 030 must stay decoupled. Placement does not make flows trustworthy, and labels must cross a boundary only through a declared flow contract.
- 029, if ever built, must display the obligations from all of the above rather than inventing a separate authoring vocabulary.

## Fundamental concerns

1. **The current scope-exit rule breaks under honest outcomes.** The Draft says scope exit cancels, awaits, and closes every child. An operation with an unknown external outcome cannot be awaited to completion, so scope exit must either hang or discard. Every proposal built on cancellation inherits that hole. Amend scope exit so a must-resolve resource transfers to a declared supervisor, and make discarding an unknown outcome an explicit policy. This is the most consequential change in the packet and it is small.
2. **Six proposals are one mechanism.** Treating protocols, admission, locks, device memory, and must-resolve operations as separate compiler features would build five analyses where one linearity clarification suffices. Adopt the resource-transition contract and test it before any of those five gets its own machinery.
3. **032 and 033 assume first-party ownership of native transitions that may not exist.** Exposé keeps Linux and vendor drivers. First-party services run in userland, where spinlocks and interrupt contexts are not theirs to hold. The real needs are executor affinity, callback reentry, and no-allocation restrictions, which existing effect and restriction vocabulary already covers. Do not add kernel-context vocabulary until a named first-party component demonstrably owns the context. Device memory is the same shape: if Linux owns the mapping protocol, Fire needs only a coarse foreign lease.
4. **IFC's load-bearing assumption is that useful components need both authorities.** On a brokered mobile OS with user-mediated selection, many components never do, and isolation plus a visible co-grant in the manifest is the cheaper protection. Keep the research, but gate it on the threat model showing real end-to-end paths that isolation cannot cover, and build the island on frozen data where soundness is tractable.
5. **Two proposals cannot be measured before the compiler exists and compete with building it.** The construction frontier and machine-checked crash safety both need a real Fire checker to produce any evidence that transfers. Host-language prototypes measure interaction, not Fire ownership or edit-budget cost. Fold their cheap vocabulary now, and schedule the expensive parts after a measured incremental build exists. This is a sequencing constraint, not a judgment on their value.

**Chosen direction.** Amend the Draft with the resource-transition contract and the honest-outcome rule, then run the library-sufficiency experiment that decides four RFCs at once. Spend the expensive budget on hibernation and information-flow control, each gated by a concrete stop condition. Keep placement, admission, locks, and device memory as libraries and generated adapters until a product component proves a gap. Defer the construction frontier and verified crash safety until a checker can measure them. The portfolio adds roughly two paragraphs to the core spec, one opt-in transform, and one research checker, rather than ten subsystems.

Overall confidence: 72.
