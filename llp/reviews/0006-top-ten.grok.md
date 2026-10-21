# Fire top-ten portfolio — Grok directional review

**Reviewer family:** Grok
**Provider / runtime:** xAI Grok CLI; requested grok-4.7; xhigh
**Reported model:** grok-4.7-build
**Date:** 2026-10-20 (Pacific); completed 2026-10-21T05:18:09.262633+00:00
**Redacted:** no; final response preserved in full
**Method:** cli-runner; mutually blind; pass 1
**Runner exit:** 0
**Launch PID:** 21667
**Input SHA-256:** `327bfc4b0efb855ef61e7ac0e5e7d5a974d256263c3e8a8da0fecdb09bf28217`
**Response SHA-256:** `db311e61b88841aa6a92d575ae8a194b1a79b05a0b125571e0d5788d0ad8fb2e` (final response without trailing newline)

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

Fire should amend the Draft at the resource and foreign-operation boundary, and should leave the compiler alone. Fold three small contracts: honest cancellation outcomes, admission release as a host observation, and an opt-in placement rule. Keep protocols, budgets, and durable workflows as libraries until a fixture shows a guarantee escaping those libraries. Open information-flow control as a side research probe. Defer guided construction, crash-safety proofs, lock calculus, and device-coherence types.

### Dispositions

| RFC | Disposition | Guarantee bought | New language machinery | Conf |
|---|---|---|---|---|
| 028 Honest cancellation | Fold a minimal contract | Waiter cancellation, external commitment, and retirement are independent. `Unknown` stays owned. A pure wait may still end as cancelled when its contract has no external commit. | No. An outcome enum plus the existing unclosed-resource rule. | 91 |
| 025 Protocol-checked components | Experiment. Fold only acceptance-point ownership, with 028. | A finite two-party endpoint rejects illegal transitions and use-after-transfer. A monitor rejects a bad foreign peer. | Only if a unique-resource typestate library fails the fixture. | 80 |
| 027 Composable admission | Fold one environment-contract sentence. Keep the ledger as a library. | Charged reservations are conserved, children cannot mint capacity, and capacity returns on declared retirement. | No. | 84 |
| 030 Checked placement | Fold an opt-in boundary rule. Experiment the generator later. | Eligible placements agree on messages, authority, ownership, reentry, and failure. The manifest records host isolation. | No for the rule. | 73 |
| 026 Information-flow control | Experiment before adoption. This is the research slot. | In a stated model, labelled values and control flow reach a sink only through an explicit release. | A separate optional checker, and only if a real service stays inside the island. | 70 |
| 034 Hibernatable tasks | Keep as library/tooling | A named checkpoint resumes after code, grant, and resource revalidation. | No. | 78 |
| 031 Crash-safe durable state | Defer | Callers rely on a trusted transaction acknowledgement and its recovery invariant. | No. | 74 |
| 029 Compiler-guided construction | Defer | Holes, typed query context, and semantic patches remain the authoring loop. | No. | 77 |
| 032 Execution context and locks | Defer | `block`, affinity, foreign assumptions, and the host lock checker. | No. | 81 |
| 033 Device-memory ownership | Defer | Stable leases plus a trusted adapter map/sync contract. | No. | 82 |

Confidence is in the disposition. Confidence that the 026 checker will eventually be adopted is about 40, so the portfolio does not depend on it.

### What enters the Draft

Three revisions, all optional to revisit, none of them an analysis pass.

**Effectful completion (028).** An effectful operation completes as `NotCommitted`, `Committed`, or `Unknown`. `Committed` is only as strong as that operation's environment contract: a receipt is durable when the contract says so. Cancelling the waiter requests cancellation where the peer allows it. Scope exit transfers `Unknown` to a declared recovery owner, or drops it under an explicit policy that accepts uncertainty. Cleanup still does not commit. The current async text presents `Err(Cancelled)` as the await result, while §8.8 already says cancellation establishes neither retirement nor external completion. Those sections need one story. Ownership of a transferred resource moves at acknowledged acceptance, with a named owner if acceptance fails. That is the resource fact inside 025. The state graph and the peer checker stay out of the Draft.

**Admission events (027).** The capability environment contract names the events that return budget. Logical close, cancellation, and expected collection are not those events. §8.9 already makes physical reclamation unobservable; admission has to follow the events the contract lists, and those events may differ by target. The ledger is a library of unique reservations: split, merge, transfer, charge, return. Taking several resources uses an explicit order or rollback.

**Opt-in placement (030).** A component that opts into placement eligibility uses asynchronous boundary semantics in every eligible placement. In-process and separate-process deployments may differ in copies, startup, and fault domain. They agree on ownership, reentry, authority, and unknown outcomes. Service identity is not a pointer. The manifest states whether this host contains native faults; a placement that needs containment the host lacks is refused. Ordinary local objects stay local objects. This stops a later transparent-RPC design. It does not add a placer.

### Investigations

1. **028 fixtures, then the wording.** A snapback write with a lost acknowledgement, an Exposé action racing revocation, an exact2 request, and a cancellable read as the control. Cancel at each phase, duplicate the request, and remove the status service. The trichotomy stays while acknowledgements can be lost. Confidence this is first: 90.

2. **025, library against a small checker.** One subscription and one service session on one transport. Seed bad order, duplicate reply, use after transfer, close races, peer death, version skew, and buffered updates racing Stop. The illustrative graph in the RFC already fails that last case; the fixture has to drain those updates or rule them out. Adopt an analysis only when it rejects faults the library accepts, or when agents finish the same endpoint with substantially less repair. Confidence: 80.

3. **027, ledger on decode, upload, and prefetch.** Record accounted charge and retained memory separately. Include fan-out, shared buffers, partial admission failure, cancellation, and late foreign completion. If host or runtime memory outside the ledger dominates, narrow the claim to the charged classes. Confidence: 84.

4. **026, threat model, calculus, then one service.** Explicit flows, joins, and a program-counter label on observable actions. Invariant labels on mutable cells. Declassification is a named authority, and a network grant is not one. Then a contacts or photo service with a real user-mediated export, plus seeded direct, derived, branch, error, and alias leaks. Compare with sink review and with withholding one of the two authorities. Continue only if a useful path remains inside the fragment. Timing, caches, and native reads stay outside the claim. Confidence the probe is worth opening: 70.

5. **030, one component in two placements.** Run this after the outcome vocabulary exists. Compare ordinary IPC with a checked boundary. Kill the callee mid-request, revoke a grant, retain a callback, and send a large payload. Credit the host for isolation and the contract for preserved meaning. Drop the generator if migration edits and boundary bugs stay flat. Confidence: 70.

What changes the list: if Exposé's broker already splits private data from the network, replace 026 with a library checkpoint of one transfer workflow (034). If a first-party component owns spinlocks or noncoherent mappings outside Linux lockdep and the DMA API, reopen 032 or 033 for that component. If the 025 library matches the checker, that track adds no language surface. If no component will actually move placement, keep the 030 paragraph and skip the generator.

### Dependencies and conflicts

028 sits upstream of the rest of the boundary work. Protocol terminals need committed and unknown replies. Placement has to preserve them. A hibernating workflow stores the recovery identity before the process disappears, then rebinds under current grants. Admission keeps the charge until retirement or until that recovery owner releases it. A storage receipt discharges `Unknown` only at the strength of the storage contract.

Session types are not a prerequisite for a request/reply boundary. Flow labels can be added to messages later. Placement does not create confidentiality, and confidentiality does not create isolation. Protocols, labels, locks, and placement stay separate opt-ins. Joining them into one component calculus would become a mandatory subsystem by accumulation.

The placement rule conflicts with the performance ceiling if it spreads past opted-in components. Copy removal stays legal when the contract's observable results stay the same.

Hibernation conflicts with treating every `await` as a checkpoint. Storage and scheduling remain capabilities. A checkpoint that captures a view, a lock, a device lease, or a raw foreign handle is ineligible. An explicit state machine can enforce that as a library check. Two resumers require a fencing generation from the substrate. A saved continuation does not provide that by itself.

Flow checking conflicts with agent repair if the repair path widens declassification to silence an error. A policy change is a grant review.

The warm-edit budget conflicts with 025's general checker, 026, 029, and 031. Any later analysis that misses its budget returns unknown, and unknown is not a pass. No Fire compiler timing exists, so none of these designs may assume the 15-second incremental budget has room.

034 can be written against 028 and a transactional store. It does not need 031. 027 charges foreign and device memory at a declared upper bound, so it does not need 033.

### Fundamental concerns

**1. The Draft's cancellation result already certifies the wrong fact.** `Err(Cancelled)` will be read as "the external effect did not happen." The resource section says the opposite about retirement and in-flight operations. Snapback retries, Exposé revocation handling, and exact2 error reports will be written against the await result. Replace that result for effectful operations with the three-way outcome, and require an owner for `Unknown`. A distributed commit protocol is the wrong repair.

**2. Exposé is being used to pull kernel context into a single-threaded language.** Sleeping under a spinlock, reentrant callbacks, and CPU access during device ownership are real defects. They live in drivers that this program has decided to leave on Linux and vendor code, with lockdep and the DMA API already there. The portable profile is one event loop per instance. Interrupt state and cache maintenance in Fire's type system would be complexity spent beside the code that owns the hazard. Record a coarse foreign lease and a trusted context assumption on the adapter. Reopen 032 or 033 only for a first-party component whose locks or mappings sit outside those host APIs.

**3. A crash-safety verifier repeats a split the storage contract already makes.** Snapback and exact2 can publish through a substrate whose environment contract states the acknowledgement, the legal torn write, flush order, process loss versus power loss, and whether corruption is in scope. Application recovery invariants sit on that boundary. Existing crash schedules can falsify a model. Hibernation and cancellation receipts can consume those acknowledgements. A Perennial-style checker is a second compiler, off the edit path, with a large ongoing proof burden. Reopen it only if callers of a real store still have to re-prove flush order after that contract is written. Any run on a mock substrate is model evidence.

**4. Information-flow checking holds only while the sensitive path stays in the island.** A component that may read contacts and also touch the network is the case worth the cost. Logs, error text, lengths, serializers, callbacks, and foreign calls are exits, and Exposé's broker is a trusted boundary. If every useful operation declassifies or steps outside the fragment, the checker guards code the product does not run. Withholding one authority remains the right design wherever the product can live with it. The calculus and the service come first. A detector that catches seeded tests has not shown noninterference.

**5. Guided construction aims at a cost the Draft's own measurement places in documentation.** The exact2 note in the toolchain spec says about two thirds of re-sent context was documentation. Typed tasks, queries on holes, and revision-checked patches are already the proposed loop. An action frontier is a second interface over ownership facts no compiler yet produces, and a narrow frontier excludes programs that must revise an earlier choice. Build the query and the patch path. Consider the frontier only after those exist and failed constructions, under an equal token budget, dominate repair cost.

### Direction

Amend the Draft with honest effectful outcomes, admission events tied to declared retirement, and an opt-in same-meaning placement boundary. Prove protocols and budgets as libraries. Keep hibernation as explicit checkpoint records with rebinding and fencing. Run the information-flow probe off the core, with a pre-committed stop if the island does not cover a real service. Leave construction frontiers, crash proofs, lock orders, and DMA typestate for the conditions above. None of the ten is rejected. Four are not this round's language work.

Overall confidence: **76**.
