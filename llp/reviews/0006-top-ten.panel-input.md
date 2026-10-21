You are one independent reviewer on a directional panel. Do not spawn agents, clone anything, run remote commands, browse, inspect other files, or edit files. Read only the complete frozen packet below. Other reviewers have the identical packet and do not see your response. Do not use tools; everything necessary is included.

USER'S REQUEST: Write up the top ten new Fire ideas and have the panel consider all of them and pick which to try to fold into the language. Targets are exact2, snapback4, and Exposé (https://github.com/ccheever/expose), a Linux-based mobile OS with first-party native services and existing vendor/kernel substrates. The user is open to HIGH implementation costs for interesting properties or large benefits. Do not reject a high-upside mechanism just because it is expensive. Also do not turn ten proposals into ten mandatory compiler subsystems.

DECISION: Choose a coherent portfolio. For EACH of the ten RFCs give a disposition: fold a minimal contract into the Draft design now; experiment before adoption; keep as library/tooling; defer; or reject. Split a proposal into a small adoptable contract and a larger experiment if that is the right answer. State the guarantee bought and whether new language machinery is actually necessary. Give confidence 0-100 for each recommendation. Then pick and rank the first 3-5 investigations, explaining what would change your selection. Preserve at least one ambitious research option if its upside warrants it, without imposing an artificial quota. Identify consequential dependencies and conflicts between proposals. Existing Draft plans are revisable, not sacred.

Report at most FIVE fundamental concerns across the portfolio, most serious first: wrong problem, wrong approach, a load-bearing assumption that does not hold, materially simpler design, or a constraint that breaks the proposal. Explain what to do instead. Naming, detailed APIs, and implementation edge cases are out of scope unless they defeat a claimed guarantee. If there are no fundamental concerns, say so. We need a choice, not ten generic invitations to research more. End with the coherent direction you choose and overall confidence as a number. Aim for 1200-2000 words; a compact table covering all ten is useful. You recommend; you do not ratify the author's Drafts.

GOVERNING CONTEXT (author's summary, not a reviewer conclusion):
- Fire has no runnable compiler. Four goals: agent-native authoring/review; high performance ceiling; fast economical compilation and short feedback; ability to build these three targets. Humans review specs, behavior, grants, and evidence rather than Fire source.
- All language/toolchain documents remain Draft, no assigned implementer/date. This task authorizes design and independent reviews, not implementation or new CI gates. User accepts expensive features with substantial upside. Do not confuse a design-phase tool budget with a prohibition on research.
- The portable draft has managed thread-confined objects, unique moved values, deeply immutable frozen data, scoped views, structured tasks, explicit resources, effects/capabilities, and trusted foreign adapters. Resource state and sharing are explicit in public signatures; a body cannot silently widen its interface or grant.
- Existing ideas already include schemas, stable I/O leases and physical retirement, bounded phases, GPU storage/layout, typed implementation tasks, source semantic patches, authority manifests, hot reload, frozen heaps, durable jobs, storage environment contracts, and crash testing. Each RFC states its delta. Do not count those existing mechanisms as new benefits.
- Libraries and generated adapters are legitimate wins. Opt-in mechanisms can be valuable without burdening the portable core. Proposed checks must respect a shared incremental edit budget (15s warm incremental build / 30s affected tests), with expensive evidence asynchronous and unknown never recorded as pass. No measured Fire compiler timing exists.
- Foreign code and real host isolation/coherence/durability are trusted boundaries unless actually established. Exposé scope does not mean rewriting Linux or vendor drivers.

EXACT CURRENT SPEC EXCERPTS follow, then all ten proposed RFCs in full. These are the same revision for every seat. They are intentionally pre-panel; no other review or preferred selection is included.


---
## Current draft excerpt: llp/0001.002-fire-language.spec.md, lines 565-656

### 8.8 Resources

```
pub resource Subscription { fn close(own self) ! {io} }
using sub = client.watch(query, on_change)?            // closed at block end, or on `sub.close()`
let h: Handle<Subscription> = sub.handle()             // storable in objects; valid until the owner closes
```

[inferred] A `resource` type is unique, must be closed exactly once, and
cannot be dropped silently: a resource that reaches scope end without `using`
or an explicit `close` is a compile error (`E_RESOURCE_UNCLOSED`), not a
finalizer. Tasks, subscriptions, files, sockets, timers, and foreign handles
are resources. A `Handle<R>` is a copyable, storable reference to a resource
whose owner remains accountable; after the owner closes it, every operation
through any handle returns `Err(Closed)` and never traps. Close is a logical
state transition observable on every target at the same point in program
order; physical reclamation time is unobservable. A resource owned by a task is
closed on orderly task-scope exit, including cooperative cancellation (§11);
fatal traps follow the declared boundary's policy rather than promising cleanup.

[inferred] Logical close prevents new use; it does not prove an external I/O,
GPU, or foreign callback operation has retired. A submitted stable buffer lease
transfers ownership to the operation until an acknowledged completion/drain;
callers cannot access, recycle, or free it in flight. Cancellation requests and
deadlines do not establish retirement. Completion metadata, slot generations,
and callback code stay valid until the host can no longer access them. Late
completions may release operation-owned state but cannot revive a closed
application handle. This is the shared resource contract for
[LLP 0001.008 §2.2](0001.008-tigerbeetle-systems-fit.rfc.md#22-stable-buffer-leases-and-explicit-completions).

[inferred] A refusing or fallible close cannot consume ownership and lose a
live resource. `try_close` returns either a closed outcome (possibly with a
reported close error) or the still-owned resource plus its refusal reason.
`using` requires a declared total cleanup policy that closes or transfers to
an accountable drain owner; it cannot silently discard a refusal. Cleanup
failure is recorded alongside an already propagating error, never silently
replacing it. Commit is explicit and fallible; scope cleanup never commits.
The database experiment must test this policy under persistent failure before
the library API is settled.

### 8.9 Unspecified and target-dependent behavior

[inferred] Unspecified by this document: physical reclamation timing, heap
layout outside `#[layout]`, allocation count for a given program, stack depth
limits (a trap `E_STACK_OVERFLOW` with a target-reported limit), and the
representation of managed boxes. Everything observable through the program's
values, errors, traps, effect traces, and resource states is specified.

## 9. Effects and capabilities

| Effect | Meaning | Carried by |
|---|---|---|
| `alloc` | May allocate owned or managed storage | `List.push`, `Frozen.new`, object construction, `clone` |
| `io` | May use a capability to observe or affect the world | Any call taking `Fs`, `Net`, `Clock`, `Random`, `Env`, `Process`, `Dom`, or a foreign function |
| `async` | May suspend | `await`, `async fn` |
| `block` | May wait synchronously | Sync file and lock operations in systems code |
| `nondet` | Result may differ between runs with the same inputs and capability observations | Hash seeds, pointer identity, unspecified foreign behavior |
| `trap` | May terminate abruptly | Arithmetic, indexing, `assert`, `unwrap` |

[inferred] Effects are inferred inside bodies and required on `pub`
signatures; a `pub fn` with a row smaller than its body is an error, not an
automatically widened contract. Higher-order functions propagate the callback's effects
(`fn map<T, U, E>(xs: []T, f: fn(T) -> U ! E) -> List<U> ! {alloc, trap} + E`). An
empty row alone establishes neither equational purity nor memoization safety:
an `inout` place or object handle can expose mutable state. Deterministic replay
also fixes reachable input state and permitted environment observations.
Mutation/access obligations are in signatures and derived summaries, separate
from the effect row.

### 9.1 Capabilities as values

[inferred] Capabilities are ordinary values with no constructor outside the
runtime: `main(caps: Caps)` receives the root authority. There are no global
mutable variables and no ambient I/O in checked Fire code. A foreign function
declares its effects in its `extern` block; the compiler treats that
declaration as a trusted assumption, mirrored in the package manifest and
audit report where humans look
([LLP 0001.004 §5](0001.004-fire-targets-interop-and-migration.spec.md#5-foreign-functions-and-the-c-abi)).
Deterministic fakes implement the same capability traits for tests.

[inferred] Each capability trait also states its **environment contract**:
which completions the host may deliver out of order, duplicate, or delay past
a `close` or scope end; which failure variants each operation may produce;
and, for storage capabilities, which writes are durable when they return and
what a torn write may look like on recovery. A fake implements exactly that
contract and nothing stronger, and `fire test --schedules` drives the choices
the contract permits ([LLP 0001.003 §3.4](0001.003-fire-toolchain.spec.md#34-adversarial-schedules-and-lockstep)).
A contract looser than the host reports schedules the product will never see;
one tighter than the host hides defects; so the contract is mirrored in the
manifest where humans review it ([LLP 0006.007](0006.007-effect-derived-adversarial-schedules.rfc.md),
[LLP 0006.024](0006.024-novel-ideas-triage.decision.md)).



---
## Current draft excerpt: llp/0001.002-fire-language.spec.md, lines 714-747

extend its lifetime and yields a closed handle, never a live client.

[inferred] `async fn` compiles to a state machine; `await` is the only
suspension point; no view is live across it (§8.3). Tasks exist only inside a
`Scope`; when a scope's block ends by return, `?`, or cooperative cancellation,
every child task is cancelled, awaited, and its resources closed, in that
order, before the block's value is produced. Cancellation is cooperative at
`await` points and delivered as `Err(Cancelled)` from the awaited operation.
Without bounded task work and a host retirement guarantee, cancellation has no
finite latency promise. Fatal traps follow §10's boundary and do not promise
orderly Fire cleanup; an embedding must establish isolation and cleanup before
advertising a recoverable task boundary.
A completion that arrives after logical close cannot deliver to the application;
its operation owner still processes retirement (§8.8). No new listener
invocation begins after `unsubscribe` or `close` returns; an invocation already
on the stack may finish. Pending host operations retain only their owned
buffers, required code, and completion metadata, never the application graph
([LLP 0001 §8.2](0001-fire-language-design.rfc.md#82-milestones-and-falsifiers)).

[inferred] Delivery snapshots registration identifiers and order, not a
deeply frozen graph of mutable listeners. It checks each registration's open
state and generation immediately before invocation. New subscriptions enter
the next delivery; closing listener B from listener A prevents B's invocation
even in the current snapshot. A stale snapshot cannot keep a closed callback's
application captures alive. A notification raised while the notifying object
is mid-operation is queued until that operation returns, on the same turn,
in registration order. Other synchronous callbacks may reenter only under their
declared contract and the access reservations in §8.3; callbacks that must
return a value cannot be silently changed into queued notifications.
Deadlines and backpressure are library
operations on `Scope`. The portable profile is single-threaded: one event loop
per program instance, with the same task ordering rules in Pilot and on every
target.



---
## Current draft excerpt: llp/0001.003-fire-toolchain.spec.md, lines 116-176

### 2.3 Queries

| Query | Returns |
|---|---|
| `fire query symbols <file>` | Items, spans, visibility, signatures |
| `fire query type <file:line:col>` | Resolved type, storage, sharing form |
| `fire query effects <path>` | Declared and inferred effect row, with the calls that contribute each effect |
| `fire query storage <path>` | Allocation sites, regions, promotions, managed boxes, backing growth/release, pool/scratch bounds, and cleanup costs; declared versus inferred and unknown obligations |
| `fire query access <path>` | Views and reservations, invalidating operations, callback escape/reentry, recursive transfer eligibility, resource close versus retirement obligations |
| `fire query unsafe [package]` | Every `unsafe` block with its invariant comment |
| `fire query expand <path>` | Code generated by a `derive` |
| `fire query layout <Type> --target <t>` | Size, alignment, field offsets on that target |
| `fire query codegen <path> --target <t>` | Whether a call was specialized, inlined, or dictionary-passed; the emitted JS or IR |
| `fire query schema <Type>` | Wire shape, TS API shape, JSON Schema coverage, decoder limits ([LLP 0001.000 §D.6](0001.000-types-as-schemas.rfc.md#d6-query-api)) |
| `fire query deps <package>` | Package graph, declared capabilities, foreign assumptions |
| `fire query context <item-id>` | The task for editing or filling one item: its revision, signature, and item state (§2.5); the ownership, storage, and resource obligations its signature imposes; the effects and capabilities it may use; the in-scope interfaces and types it depends on; examples from the example bank ranked by signature and effect similarity; its current diagnostics; the evidence record of the tests that name it (§4.4); and the list of context omitted by the stated token budget. Byte-stable across turns for an unchanged revision, because an agent re-sends it every step ([LLP 0006.002](0006.002-typed-implementation-tasks.rfc.md)) |
| `fire query checks <path>` | Residual runtime checks, known blockers or sufficient facts for elision, and analysis-budget/unknown results |
| `fire query capabilities <path>` | Which `provide` supplies each capability a function `uses` |
| `fire query cache <artifact>` | The key inputs that produced an artifact and why a rebuild happened |
| `fire query evidence <item or package>` | The evidence record (§4.4): every claim currently valid for the item's revision, what established it, over which inputs, and which claims are stale |

[inferred] Queries use the compiler's incremental parse, declaration, and
checked-body results. On an invalid edit they still return declared interfaces
and unaffected checked facts, with diagnostics and unknown fields. Each fact
names its revision, dependencies, and origin (`declared`, `inferred`, or
`checked`); unavailable or stale results cannot masquerade as current facts.
Codegen facts require successful lowering; a syntax error must not erase a
known neighboring signature. Token-budget truncation names omitted information.

[inferred] Semantic edits (`fire edit rename`, `fire edit apply-rewrite`)
carry expected revisions for their read dependencies and update all affected
items atomically or refuse. Identity is independent of file layout. Formatting
does not widen public contracts, accepted tests, grants, or foreign assumptions
([LLP 0001.002 §3.1](0001.002-fire-language.spec.md#31-tool-owned-annotations)).

### 2.4 Checked examples

[inferred] Every `///` doc comment's `fire` fenced block compiles and runs
under `fire test`; a reference page is generated from the same source, so the
docs an agent reads are the version it has. The standard library reference is
budgeted to fit in context: one page per module, examples before prose,
measured by the tokens an agent fetched per task in the M1 comparison
([LLP 0003.016](0003.016-exact2-contract.research.md#diagnostics-and-the-agent-loop-measured)
found two thirds of exact2's re-sent context was documentation).

### 2.5 Item states and holes

[inferred] Every item is **complete**, **incomplete**, or **invalid**. A
function whose body is the token `todo` is a **hole**: an incomplete item with
a complete signature ([LLP 0001.002 §3.3](0001.002-fire-language.spec.md#33-item-states-and-holes)).
Queries work on a file with holes and label what they do not know; they never
invent effects or ownership facts for a missing body. `fire query context` on
a hole returns the implementation task. A package containing a hole stays
incomplete, while complete test closures and translated modules can earn scoped
results. A test reaching a hole is incomplete, never passed or an ordinary
catchable trap. Release exports require complete reachable closures. The translator's unmapped
constructs are holes. A task never widens an item's effects, capabilities, or
acceptance tests to admit a candidate body; a candidate that needs more is a
failed fill with the diagnostic ([LLP 0006.002](0006.002-typed-implementation-tasks.rfc.md),
[LLP 0006.024](0006.024-novel-ideas-triage.decision.md)).



---
## Current draft excerpt: llp/0001.004-fire-targets-interop-and-migration.spec.md, lines 166-210

## 5. Foreign functions and the C ABI

```
extern "C" sqlite3 ! {io, block} trusted {
  fn sqlite3_open(path: *u8, out: *mut *Db) -> i32
  fn sqlite3_close(db: *Db) -> i32
}
```

[inferred] An `extern` block names the library, the effects every function
in it is **assumed** to have, and `trusted` to mark that the compiler cannot
check the assumption. Each function's ownership is declared with the same
`own`/`inout`/default vocabulary as Fire functions, so a callee that frees its
argument is spelled `own`. Callbacks passed to C are `extern "C" fn` items with
no captures; a closure crosses only as an opaque handle plus a trampoline the
compiler generates, and the handle's lifetime is a resource the Fire side owns.
Callback retention/release, thread affinity, synchronous reentry, error
conventions (return code, out-parameter, or errno), and unwind policy are
declared per function; a block default is allowed only when every member meets
it. Missing callback behavior is unknown and prevents a safe generated wrapper.
C headers supply declarations, not these behavioral guarantees; the block and
reviewable manifest record trusted assumptions
([LLP 0001 Part 6](0001-fire-language-design.rfc.md#part-6-keep-what-people-like-about-rust)).

[inferred] In the sketch, the raw close call does not express unconditional
ownership consumption: the resource wrapper retains ownership on refusal and
records the actual closed outcome before invalidating handles
([LLP 0001.002 §8.8](0001.002-fire-language.spec.md#88-resources)). Foreign
unwinding must never cross the ABI; a supported adapter translates failures at
the boundary or uses a declared fatal policy. Do not promise recovery from an
arbitrary trap or partially mutated foreign state.

[inferred] A call-only callback may borrow only under an established
no-retention, synchronous, affinity/reentry contract. A retained callback owns
a registration resource, captures, and code until the host acknowledges
retirement. Submit/close/cancel do not free retained pointers early. Foreign
code that can resize, detach, or mutate borrowed memory must participate in the
access protocol or be excluded during the borrow; otherwise use copying or an
unsafe interface. Count boundary calls, copies, guards, and retained bytes;
batch operations before considering a more elaborate ABI.

[inferred] Because humans do not read Fire source
([LLP 0000.000 §1](0000.000-fire-goals.principles.md#1-extremely-agent-native)),
the `extern` block is not the review surface. Its library, effect row, trust
flag, ownership conventions, and every `unsafe` invariant are mirrored in the


---
## Proposal file: llp/0006.025-protocol-checked-components.rfc.md

# LLP 0006.025: Protocol-checked components

**Type:** RFC
**Status:** Draft
**Systems:** Language, Compiler, Interop, Pilot
**Author:** Codex, requested by ccheever
**Date:** 2026-10-20
**Related:** LLP 0006, LLP 0001.000, LLP 0001.002, LLP 0001.004, LLP 0003.024
**Parent:** LLP 0006

## Summary and provenance

[confirmed] ccheever, 2026-10-20: requested proposals and a panel selection for
the top ten of the 250-candidate study, including Exposé as a target and allowing
high implementation cost for substantial benefits. This is ranked idea 1,
candidate 011 in [the study](0006-novel-ideas.research.md#ranked-top-ten).

[inferred] Check the conversation between components, including legal message
order and ownership transfer. A well-typed message payload is insufficient when
it arrives in the wrong state. The useful property is **protocol conformance
of checked endpoints**, not eventual response or general deadlock freedom.

## Existing design and new contribution

[observed] [Schemas](0001.000-types-as-schemas.rfc.md) describe payloads;
[resources](0001.002-fire-language.spec.md#88-resources) establish close ownership.
Neither currently checks a pair of evolving endpoint states. The
[Singularity research](0003.024-singularity-and-midori.research.md) identifies
the same opportunity and the limits of channel contracts.

[inferred] Snapback subscriptions, Exposé service sessions, and exact2 host
protocols supply plausible boundaries. Start with one client and one service
and a finite-state protocol. Existing wire formats and transports remain usable.

## Candidate design

[inferred] A declaration describes states, labelled send/receive transitions,
message types, transferred resources, and termination/failure transitions.
A checked endpoint owns its current state; an operation consumes that state and
returns its successor. Branching on a received tag refines the successor.
The compiler checks that the peer declarations agree on the allowed exchanges.
Separately compiled implementations are checked against their own declaration.

[inferred] An illustrative state graph, **not accepted Fire syntax**:

```text
Client: Idle --send Subscribe--> Live
Live --receive Update--> Live
Live --send Stop--> Closing --receive Stopped--> Closed
Idle | Live | Closing --peer failure--> Failed
```

[inferred] The transport declaration must account for buffered updates racing
Stop; the graph above is inadequate unless Closing also accepts/drains those
updates or the transport guarantees their absence. Sending is not delivery.
Ownership of a transferred handle moves at an explicit transport acceptance
point, with a defined failure owner. Shared access to an endpoint needs a
serialized owner or monitor; copyable aliases cannot independently advance it.

[inferred] Generated adapters monitor untrusted/foreign peers and preserve
the incumbent wire contract. A malformed peer produces a boundary failure;
static checking does not make the peer trustworthy. Start with exact protocol
version matches or explicit version adapters. Arbitrary protocol subtyping,
multiparty protocols, global progress, and unbounded queue proofs are deferred.

## Alternatives, cost, and interactions

[inferred] First compare ordinary typestate/resource libraries and generated
bindings. If those encode the guarantee cleanly, the language addition may be
only reusable state transitions on unique resources. Protocol syntax is not
the prize. General endpoint compatibility could justify a bounded compiler
analysis; state explosion must yield an explicit unsupported/unknown result.

[inferred] Cancellation outcomes add meaning to terminal replies; admission
permits can travel with messages. Placement may later reuse this contract.
None is a prerequisite. Do not assemble an all-or-nothing component calculus.
Human review should show the state graph, transferred authority, and failure
behavior rather than require reading generated source.

## Experiment and decision

[inferred] Model a subscription and an Exposé-style resource service, then
implement ordinary-library and checked-protocol versions using the same
transport. Seed wrong order, duplicate reply, use after transfer, close races,
peer death, and incompatible versions. Record which faults are rejected before
running, which require monitors, adapter complexity, protocol edit fanout,
checking time, and agent repair turns. Correct existing traffic must remain valid.

[inferred] Retain compiler support only if it adds meaningful enforcement or
substantially simpler construction than the library baseline. Reject any claim
of liveness derived only from endpoint compatibility. A standalone checker can
test expressibility before Fire exists; it cannot establish Fire compile costs.
If selected, amend language resources and interop contracts first; keep syntax
and general protocol inference experimental. No implementation is assigned.

## Sources and confidence

[observed] Primary precedents are [Singularity channel contracts](https://www.microsoft.com/en-us/research/wp-content/uploads/2016/02/osr2007_rethinkingsoftwarestack.pdf)
and [FIDL](https://fuchsia.dev/fuchsia-src/concepts/fidl/overview). They support
the design space, not a measured Fire benefit. [inferred] Confidence is high
in the underlying hazard, moderate in the minimal mechanism, and unmeasured
in agent-loop benefit.


---
## Proposal file: llp/0006.026-information-flow-control.rfc.md

# LLP 0006.026: Information-flow control

**Type:** RFC
**Status:** Draft
**Systems:** Language, Compiler, Interop
**Author:** Codex, requested by ccheever
**Date:** 2026-10-20
**Related:** LLP 0006, LLP 0001.002, LLP 0001.004, LLP 0006.011
**Parent:** LLP 0006

## Summary and provenance

[confirmed] ccheever, 2026-10-20: requested proposals and panel selection for
the ten finalists, accepting expensive mechanisms with important properties.
This is ranked idea 2, candidate 041 in [the study](0006-novel-ideas.research.md#ranked-top-ten).

[inferred] Track where information may flow, including information revealed
by control flow. A component allowed to read contacts and use the network
must not automatically be allowed to send contacts to every network sink.
This could be a substantial safety improvement for agent-authored software.

## Existing design and new contribution

[observed] [Capabilities](0001.002-fire-language.spec.md#9-effects-and-capabilities)
and [derived authority](0006.011-derived-authority-manifests.rfc.md) constrain
operations and grants. They do not establish confidentiality of values used
by an otherwise permitted operation. Exposé's [broker proposal](https://github.com/ccheever/expose/blob/354f968b0d51069be631cf817b408ee545c716a0/llp/0021-capability-broker-and-system-service-model.rfc.md)
already distinguishes approved grants and runtime leases; data-flow checking
would complement that authority model.

## Candidate design

[inferred] Begin with one opt-in confidentiality policy, a small finite label
lattice, labelled ingress, and typed sinks. Combining values joins their labels.
Branching on protected data raises the program-counter label for observable
actions under that branch. Error values, discriminants, lengths, callbacks,
and writes to shared state participate; a string wrapper alone is insufficient.

[inferred] Illustrative policy, **not accepted Fire syntax**:

```text
contacts : Private
count(contacts) : Private
if count(contacts) > 0: send(public_network, "present")  // prohibited flow
release(contact_picker_authority, selected_contact)    // explicit policy action
```

[inferred] Declassification is a named, narrow operation requiring authority
and recording which information and destination it permits. Network permission
alone cannot declassify. A user-mediated selection can release a chosen value
without releasing the entire source collection. Policy/grant changes are
reviewable changes, never automatic repairs of type errors.

[inferred] Start with invariant labels on mutable cells and labelled function
contracts, avoiding an inference scheme that becomes unsound when aliases
write differently classified data. Every route out of the checked island,
including exceptions/failures, logs, serialization, and foreign calls, needs a
declared flow contract. Foreign code implementing such a contract is trusted;
unannotated foreign code cannot silently launder protected data.

[inferred] State the threat model before claiming noninterference. The first
research fragment covers explicit values and control-dependent observable
actions under its abstract execution model. Timing, caches, resource exhaustion,
termination channels, compromised runtimes, and native memory reads are outside
that initial guarantee. This is not a whole-OS confidentiality proof.

## Alternatives, cost, and interactions

[inferred] Compare sink reviews, taint tracking, and isolation that simply
withholds network access. Isolation is simpler when a component never needs
both kinds of authority. Information-flow checking earns its cost where useful
code needs both and a precise release policy. It may begin as a restricted
module checker rather than changing every Fire function.

[inferred] Effects, mutable sharing, generics, callbacks, serialization, and
target adapters make this a research-scale feature. Protocol checking can
carry labels but is not required. Checked placement must preserve the trust
and flow policy; placement alone establishes neither. High implementation cost
is acceptable if the protection survives realistic interfaces.

## Experiment and decision

[inferred] Use a small contacts/photo service that legitimately logs and sends
network requests. Include legitimate user-selected exports and seeded direct,
derived, branch-based, error, and mutable-alias leaks. Compare the same tasks
under library taint, sink review, and a restricted static checker. Measure
missed leaks within the stated threat model, rejected legitimate programs,
trusted boundary size, annotation/declassification burden, and agent repair.

[inferred] Advance only if the checker protects meaningful end-to-end paths
without broad declassification. If the useful service must exit the checked
fragment before every sensitive operation, narrow the claim or stop. First
deliver a threat model and sound small calculus; a detector passing seeded
tests alone is not a proof. If selected, reserve an optional analysis and
explicit flow contracts, not universal labels in the core spec yet.

## Sources and confidence

[observed] [Jif](https://www.cs.cornell.edu/jif/doc/jif-3.1.1/overview.html)
provides prior art for information-flow types and controlled declassification.
[inferred] Potential benefit is high; compatibility with Fire's mutable
application model and realistic trusted boundaries remains uncertain.


---
## Proposal file: llp/0006.027-composable-resource-admission.rfc.md

# LLP 0006.027: Composable resource admission

**Type:** RFC
**Status:** Draft
**Systems:** Language, Compiler, Interop, Pilot
**Author:** Codex, requested by ccheever
**Date:** 2026-10-20
**Related:** LLP 0006, LLP 0001.002, LLP 0001.008, LLP 0006.013, LLP 0006.023
**Parent:** LLP 0006

## Summary and provenance

[confirmed] ccheever, 2026-10-20: requested proposals and panel selection for
the ten finalists with Exposé in scope and implementation cost subordinate to
valuable properties. This is ranked idea 3, candidate 061 in
[the study](0006-novel-ideas.research.md#ranked-top-ten).

[inferred] Reserve capacity before work expands, and make reservations compose
across tasks. A decode, upload, and prefetch may each be bounded while their
combined live resources exhaust a phone. The target property is a conservative
bound on explicitly accounted resource classes, not total process RSS or time.

## Existing design and new contribution

[observed] Fire proposes [resource ownership and physical retirement](0001.002-fire-language.spec.md#88-resources),
[fixed-memory phases](0001.008-tigerbeetle-systems-fit.rfc.md#21-fixed-memory-with-explicit-operating-phases),
and [derived cost reports](0006.023-derived-cost-shapes.rfc.md). Exposé already
proposes [shared admission for memory pressure](https://github.com/ccheever/expose/blob/354f968b0d51069be631cf817b408ee545c716a0/llp/0050-memory-pressure-and-anti-jank-policy.rfc.md).
The delta is checked ownership and composition of live reservations, not another
local loop bound or a new OS policy.

## Candidate design

[inferred] A budget authority mints unique reservations from a resource vector,
such as charged bytes, operation slots, and handles. Reservations split, merge,
and transfer without duplication. A child draws from its parent or receives a
transferred reservation; it cannot conjure capacity. A charged allocation or
operation consumes reservation capacity and retains its accounting owner.

```text
available + reserved_unused + charged_live = accounted_capacity
```

[inferred] This is an accounting invariant, not Fire syntax. Admission is an
explicit fallible/waiting action. Expansion beyond the reservation first acquires
more capacity or fails before doing the work. Vector acquisition is atomic or
uses an explicit order/rollback protocol; holding one reservation while waiting
for another must not introduce an unexamined deadlock policy.

[inferred] Return charges at actual release/retirement. Cancellation, logical
close, or dropping one shared handle does not return capacity still retained by
the device, a sibling, or the runtime. Shared payloads have one accounting owner
until their final retained use ends. Foreign adapters charge a declared upper
bound or report their allocation outside the guarantee. Managed cycles and
unbounded host allocations are excluded initially unless conservatively charged.

[inferred] Budget availability makes resource pressure observable. It therefore
needs an explicit environment contract instead of assuming Fire's currently
unobservable physical reclamation timing determines an identical cross-target
admission trace. Each target may have different capacities and release events.
The runtime must never recycle a permit because collection is merely expected.

## Alternatives, cost, and interactions

[inferred] Implement the first version with resource types, allocator wrappers,
and semaphores. Only propose compiler extensions if existing unique resources
cannot prevent accounting escape or express transfers safely. The budget manager
is a runtime policy; syntax and whole-program cost inference are unnecessary.

[inferred] Device leases and cancellation obligations consume reservations until
retired. Protocols can transfer them explicitly. Admission neither guarantees
completion nor enforces hard deadlines. This does not revive withdrawn identical
logical-step metering across native, JavaScript, and Wasm targets.

## Experiment and decision

[inferred] Run a decode/upload/prefetch fixture against an ordinary budget
library and a resource-checked variant. Include fan-out, shared buffers, partial
admission failure, cancellation, delayed completion, and foreign allocation.
Independently measure peak accounted live capacity and real retained memory so
an incomplete accounting model cannot appear successful by definition.

[inferred] Record oversubscription, leaks, admission stalls, useful throughput,
unaccounted resource categories, and agent repair effort. Fault injection must
show that omitted charge paths are rejected or visible in the guarantee's scope.
Retain the library if it provides the property; add language machinery only for
a demonstrated enforcement gap. Narrow or reject a claimed global bound if
unaccounted host/runtime memory dominates. No scheduler or allocator is assigned.

## Sources and confidence

[observed] [seL4 scheduling contexts](https://docs.sel4.systems/Tutorials/mcs.html)
provide prior art for explicit CPU budgets and donation, not evidence for Fire's
multidimensional accounting. [inferred] Confidence is high that admission is
useful, moderate that ordinary resources suffice, and low that a total managed
process-memory guarantee is practical at the proposed scope.


---
## Proposal file: llp/0006.028-honest-cancellation-outcomes.rfc.md

# LLP 0006.028: Honest cancellation outcomes

**Type:** RFC
**Status:** Draft
**Systems:** Language, Interop, Pilot, Compiler
**Author:** Codex, requested by ccheever
**Date:** 2026-10-20
**Related:** LLP 0006, LLP 0001.002, LLP 0001.004, LLP 0001.008, LLP 0001.009
**Parent:** LLP 0006

## Summary and provenance

[confirmed] ccheever, 2026-10-20: requested proposals and panel selection for
the ten finalists, including expensive ideas with substantial benefits. This is
ranked idea 4, candidate 021 in [the study](0006-novel-ideas.research.md#ranked-top-ten).

[inferred] Cancelling a wait must never falsely certify that an external action
did not happen. Distinguish local task state, knowledge of external commitment,
and physical resource retirement. This applies to a snapback write, an Exposé
service action, and exact2 application requests.

## Existing design and new contribution

[observed] [Async semantics](0001.002-fire-language.spec.md#11-async-tasks-and-cancellation)
currently describe cancellation as `Err(Cancelled)` from an await. The same
spec's [resource rules](0001.002-fire-language.spec.md#88-resources) already
keep buffers alive until physical retirement. Neither alone communicates whether
a side effect committed. This proposal sharpens the result contract rather
than changing cooperative task cancellation into rollback.

## Candidate design

[inferred] Model three independent facts: the waiter may be cancelled, the
external operation has a commitment outcome, and the adapter may still own
resources. For effectful operations, expose an explicit outcome such as:

```text
NotCommitted(reason, evidence)  // includes a certified not-started operation
Committed(receipt_or_result)   // only as strong as this operation's contract
Unknown(recovery_identity)     // external outcome cannot currently be established
```

[inferred] This is a semantic sketch, not accepted Fire syntax. The original
candidate's “not started” is one sufficient reason for NotCommitted; a rejected
transaction can also certify no commit after starting. Partial external changes
require an operation-specific outcome or Unknown, not a fabricated rollback.
Commitment is relative to the declared operation, not a universal distributed
commit point. A receipt does not imply disk durability unless stated.

[inferred] Cancelling the waiter requests cancellation where supported. The
adapter may establish non-execution, return a committed result, or transfer the
unresolved obligation to an accountable recovery owner. A lost acknowledgement
usually leaves Unknown. Recovery may query durable status, reconcile observed
state, or retry under a documented idempotency contract. An idempotency key is
not a guarantee unless the peer defines its retention and deduplication scope.

[inferred] A must-resolve operation resource cannot disappear through generic
task cleanup. Structured scope exit may transfer it to a declared supervisor;
the old task's application graph need not stay alive. A discarded outcome needs
an explicit policy accepting uncertainty. This does not promise eventual
resolution when the peer is permanently unreachable. Resource drain and
application recovery can finish at different times.

## Alternatives, cost, and interactions

[inferred] Start with ordinary enums, unique operation resources, and adapter
contracts. A cancellable pure wait/read can keep a simple cancellation result
when its contract warrants that meaning. Do not force every `await` into a
universal transaction protocol. Compiler work should be limited to the existing
resource obligation mechanism unless experiments demonstrate a missing rule.

[inferred] Protocols can describe status/recovery conversations; admission
accounts for outstanding operation state. Hibernation must persist recovery
identity before losing the in-memory owner. Crash-safe storage can establish
some receipts. None makes arbitrary remote effects exactly once.

## Experiment and decision

[inferred] Exercise a write with a lost acknowledgement, an OS action racing
revocation, and a cancellable read as a control. Inject cancellation at every
modelled phase, duplicate requests, restart, and unavailable status services.
Compare generic cancellation, an explicit result library, and resource-enforced
unresolved outcomes on the same adapter.

[inferred] Check whether callers falsely retry or report “did not happen,”
whether recovery ownership leaks, and whether buffers retire safely. Measure
application branching, agent mistakes, and unavoidable unknown outcomes.
Keep a semantic clarification even if the library is sufficient; reject any
design that deduces external non-execution solely from local cancellation.
If selected, amend async, cleanup, and foreign-operation contracts together.

## Sources and confidence

[observed] [Tokio cancellation safety](https://docs.rs/tokio/latest/tokio/macro.select.html#cancellation-safety)
documents operation-dependent loss of progress. It does not establish the
distributed outcome contract proposed here. [inferred] Confidence is high in
the necessary distinction and moderate that existing resource types suffice.


---
## Proposal file: llp/0006.029-compiler-guided-construction.rfc.md

# LLP 0006.029: Compiler-guided construction

**Type:** RFC
**Status:** Draft
**Systems:** Compiler, Language, Pilot, Kiln
**Author:** Codex, requested by ccheever
**Date:** 2026-10-20
**Related:** LLP 0006, LLP 0001.002, LLP 0001.003, LLP 0006.002, LLP 0003.029
**Parent:** LLP 0006

## Summary and provenance

[confirmed] ccheever, 2026-10-20: requested proposals and a panel selection for
the ten finalists, permitting high implementation costs for valuable properties.
This is ranked idea 5, candidate 161 in [the study](0006-novel-ideas.research.md#ranked-top-ten).

[inferred] Let an agent ask which construction actions are admissible at an
expression hole, given types, effects, authority, and available resources.
The intended benefit is fewer invalid construction attempts and cheaper repair
over the complete agent loop. It is a toolchain hypothesis, not new application
semantics or a requirement to store programs as graphs.

## Existing design and new contribution

[observed] [Typed tasks](0006.002-typed-implementation-tasks.rfc.md) already
deliver bounded context; [queries and holes](0001.003-fire-toolchain.spec.md#23-queries)
work on incomplete items; revision-checked semantic patches validate edits.
The new work is an action frontier **during** construction, including resource
state in partially built expressions. [Hazel research](0003.029-hazel.research.md)
already distinguishes partial editor facts from evidence about complete code.

## Candidate design

[inferred] At a revision-bound hole, return expected type, available names,
capabilities, effect allowance, and owned/moved/borrowed resource facts. Return
bounded action templates such as call, match, literal, move, scoped loan, or
construct; supplying a template creates constrained child holes. A batch of
actions commits atomically against its read revisions or returns a conflict.

```text
hole expected: Result<Row, Error>
candidate: call fetch(key = <Key hole>, net = allowed_net)
obligations: fetch effects fit; key must be supplied; remaining resources close
```

[inferred] This is a query sketch, not implemented Fire syntax. “Admissible”
means locally consistent with known obligations, not guaranteed to extend to a
complete correct program. Sibling holes may share constraints; choosing an
action that consumes a resource updates the whole affected constraint group.
Unknown facts stay unknown. Incomplete code cannot earn complete-body evidence.

[inferred] The frontier is a paginated, queryable set of action families, not
an exhaustive enumeration of programs. Names may be searched by required
interface. Agent-supplied text/structural patches remain an escape route through
the same checker. Unsupported construction does not silently weaken the public
signature, effect row, approved grant, or tests. Canonical source and stable item
identity remain the stored artifact; editor state is a derived, invalidatable view.

## Alternatives, cost, and interactions

[inferred] Good contextual diagnostics may beat guided construction. Compare
text with typed context, checked structural patches, and frontier actions;
do not compare against a deliberately starved prompt. The expensive part is
maintaining useful incremental ownership/effect information through holes and
branches without making each keystroke a whole-program analysis.

[inferred] Protocol states or context effects, if adopted, should reuse the
same obligation display rather than create separate authoring protocols.
The proposal does not depend on any other finalist. Human review still concerns
behavioral changes and evidence, not a trace of every construction action.
The [total edit budget](0001.003-fire-toolchain.spec.md#35-the-total-edit-budget)
applies to all analyses together; cached partial results need exact dependencies.

## Experiment and decision

[inferred] Use matched authoring and repair tasks from resource cleanup,
callbacks, and small application transforms. Hold model, interfaces, task order
randomization, and total token/time allowance constant across all three arms.
Allow batching. Include valid solutions that require revising an earlier branch,
so a narrow frontier cannot win by excluding difficult programs from the task set.

[inferred] Measure completed correct tasks, repair turns, total input/output
tokens including frontier descriptions, calls, latency, checker work, and valid
constructions blocked by the interface. Count failed/incomplete tasks, not just
successful generations. A host-language prototype can assess the interaction;
Fire-specific ownership and latency need a real checker later.

[inferred] Keep the feature if total task cost or success improves sufficiently
to justify maintaining a second construction interface. If well-designed typed
context and patches perform as well, stop at those existing proposals. If selected,
add an experimental query/editor API, not mandatory grammar or a new source format.

## Sources and confidence

[observed] [Hazelnut](https://www.cs.cmu.edu/~comar/hazelnut-popl17/) supplies
typed structure-editor foundations. [inferred] Applying that approach to Fire's
resource obligations is plausible; an advantage over ordinary agent repair
remains unmeasured.


---
## Proposal file: llp/0006.030-checked-component-placement.rfc.md

# LLP 0006.030: Checked component placement

**Type:** RFC
**Status:** Draft
**Systems:** Language, Compiler, Interop, Kiln, Pilot
**Author:** Codex, requested by ccheever
**Date:** 2026-10-20
**Related:** LLP 0006, LLP 0001.004, LLP 0001.007, LLP 0006.025, LLP 0006.026
**Parent:** LLP 0006

## Summary and provenance

[confirmed] ccheever, 2026-10-20: requested proposals and a panel selection for
the ten finalists, including Exposé and high-cost/high-benefit mechanisms.
This is ranked idea 6, candidate 241 in [the study](0006-novel-ideas.research.md#ranked-top-ten).

[inferred] Make a declared component eligible for several explicit placements,
such as in-process and in a separate process, with generated boundary code.
The property is preservation of the declared message, authority, ownership,
and failure contract across supported placements. It is not transparent RPC.

## Existing design and new contribution

[observed] [Targets and interop](0001.004-fire-targets-interop-and-migration.spec.md)
describe native/JavaScript/Wasm execution and foreign interfaces.
[Portable execution and reload](0001.007-portable-execution-and-reload.rfc.md)
describes modules hosted by a fixed native runtime. Neither currently checks
moving a component boundary inside an application between isolation domains.

[inferred] Plausible uses include an Exposé service, an exact2 extension, and
a snapback client/device component. Exposé's [architecture](https://github.com/ccheever/expose/blob/354f968b0d51069be631cf817b408ee545c716a0/llp/0002-expose-os-architecture.rfc.md)
retains Linux and native services; this proposal does not replace its transport
or kernel by implication.

## Candidate design

[inferred] Author a component against a boundary contract that already specifies
owned messages, transfer eligibility, asynchronous replies, cancellation and
unknown outcomes, permitted reentry, authority provision, and failure isolation.
Place no ordinary mutable object aliases or stack views across that boundary.
Explicit shared-memory resources require their own access protocol.

[inferred] A deployment selects a placement. The compiler checks eligibility
and generates serialization, routing, resource transfer, and adapter code.
The host supplies enforcement of address-space isolation, sandboxing, and grants;
the type checker cannot provide those properties by itself. An in-process
placement is refused when the contract requires containment of arbitrary native
faults that the host cannot provide there.

[inferred] Use asynchronous boundary semantics in both initial placements so
switching placement does not silently change a synchronous call into a reentrant
or failing RPC. Identity is explicit service/object identity, not a pointer that
magically survives serialization. Optimization may remove copies only while
preserving the contract. Reports expose startup, copies, transfers, and actual
isolation; “local” does not imply “free.”

[inferred] Start with process versus in-process execution on one native host.
Wasm is a later qualified placement. Automatic internet distribution, dynamic
migration of live components, placement optimization, shared mutable distributed
heaps, and universal cross-placement equivalence are outside the first proposal.

## Alternatives, cost, and interactions

[inferred] Explicit IPC interfaces with code generation may deliver almost all
the benefit. That is the baseline. A language feature is justified only if its
eligibility checks catch violations that adapters otherwise silently accept or
if shared interface facts materially reduce migration and agent errors.

[inferred] Protocol checking is helpful but a fixed request/reply contract can
start independently. Information-flow policies would add constraints, not make
placements trustworthy. Cancellation must preserve unknown outcomes. The risk
is lowest-common-denominator APIs that burden every local component to support
an isolation move few products need. Component eligibility should be opt-in.

## Experiment and decision

[inferred] Implement one realistic component in-process and in another process
using both handwritten/generated conventional IPC and a checked contract.
Kill the service during a request; revoke authority; exercise retained callback
state and large payloads. Check which behavioral promises survive each placement
and explicitly refuse impossible ones. Measure migration edits, boundary bugs,
startup, latency, copy/retention costs, and agent repair effort.

[inferred] Keep a reusable checked interface if it catches structural mistakes
and reduces work without concealing costs or weakening fault assumptions.
Otherwise retain transport bindings as a library/tool. If selected, add boundary
eligibility to interop contracts first; do not make automatic placement a core
language requirement. No deployment system or product migration is assigned.

## Sources and confidence

[observed] [Fabric](https://www.cs.cornell.edu/Projects/fabric/) explores
language-supported placement and information security. [inferred] The narrow
boundary model is credible; the incremental benefit over good IPC tooling is
uncertain and must be established on a product component.


---
## Proposal file: llp/0006.031-crash-safe-durable-state.rfc.md

# LLP 0006.031: Crash-safe durable state

**Type:** RFC
**Status:** Draft
**Systems:** Language, Compiler, Interop, Pilot
**Author:** Codex, requested by ccheever
**Date:** 2026-10-20
**Related:** LLP 0006, LLP 0001.002, LLP 0001.008, LLP 0001.009, LLP 0006.016
**Parent:** LLP 0006

## Summary and provenance

[confirmed] ccheever, 2026-10-20: requested proposals and panel selection for
the ten finalists, allowing expensive mechanisms with large benefits. This is
ranked idea 7, candidate 101 in [the study](0006-novel-ideas.research.md#ranked-top-ten).

[inferred] Establish recovery invariants across durable publication, so callers
compose storage operations without repeatedly reasoning about every crash point.
The ambitious property is checked crash safety within a stated storage model,
not a `Durable<T>` marker or a crash test presented as proof.

## Existing design and new contribution

[observed] [Capability environment contracts](0001.002-fire-language.spec.md#91-capabilities-as-values)
already describe storage failures and durability. The
[SQLite](0001.009-sqlite-and-embedded-databases.rfc.md) and
[TigerBeetle](0001.008-tigerbeetle-systems-fit.rfc.md) proposals treat storage
engines and their operating constraints. [Crash schedules](0006.016-crash-and-partition-schedules.rfc.md)
provide testing research. This proposal adds compositional verification of
recovery behavior; it does not reopen a rejected testing approach under a new name.

## Candidate design

[inferred] Start with a restricted transactional record-store API on a single
specified substrate. An operation declares a normal postcondition, the durable
facts its acknowledgement establishes, and a recovery invariant that holds
after a crash during the operation. Recovery reopens durable state and reestablishes
the invariant before ordinary access. Volatile ownership and durable ownership
are distinct; a pointer or lock guard is not a persistent reference.

```text
publish(record):
  on acknowledgement: record is discoverable after permitted crashes
  before acknowledgement: recovery yields old or new complete publication
  never: index names a missing committed record
```

[inferred] This is an illustrative obligation, not Fire syntax or a universal
storage guarantee. The verifier must establish the implementation relative to
the substrate, or explicitly trust a reviewed substrate contract. Callers may
then rely on the established operation contract. A crash is a transition to a
recovery judgement, not an exception that runs ordinary cleanup.

[inferred] Specify torn writes, flush ordering, process versus power failure,
and corruption assumptions before testing the claim. The first fragment can
exclude media corruption but must say so. Restrict concurrency initially; adding
concurrent transactions and recovery is a separate proof obligation, not an
automatic consequence of checking each operation alone.

## Alternatives, cost, and interactions

[inferred] Existing database transactions may already supply the necessary
property. Prefer a verified or trusted transaction boundary plus small
application invariants over building a new storage engine. Application protocols
that span multiple transactions may still need a recovery invariant.

[inferred] General-purpose verification is research-scale. Begin as optional
library specifications and a separate checker with revision-bound evidence;
do not put unbounded proof search on the edit path. Unknown or timed-out proof
obligations remain unproved. Tests can falsify a model but cannot establish its
soundness. No SMT integration or proof assistant is assigned by this RFC.

[inferred] Cancellation Unknown and durable workflow checkpoints can consume
this API's receipts. It cannot prove exactly-once external effects, compensate
for a dishonest device, or make an acknowledgement stronger than the storage
contract. Hibernation does not require this research to succeed if a conventional
transactional substrate is sufficient.

## Experiment and decision

[inferred] Build one tiny record publication/recovery model and implementation
over a declared transactional substrate. Compare manual invariants and database
transactions with a restricted machine-checked version. Independently inject
crashes below the abstraction being verified; if using a mock substrate, label
the evidence as model-only and separately test the real adapter assumptions.

[inferred] Measure defects found, proof/specification effort, change maintenance,
trusted-code size, and proof-check time. Include a broken acknowledgement and
broken recovery algorithm to ensure the obligation is substantive. Retain the
research if clients can compose useful invariants without device-level reasoning.
If every caller repeats raw ordering proofs, narrow the API or stop. If selected,
extend optional contracts/evidence and the storage library, not all value types.

## Sources and confidence

[observed] [Perennial](https://pdos.csail.mit.edu/papers/perennial%3Asosp19.pdf)
demonstrates machine-checked reasoning about concurrent crash safety.
[inferred] The possible benefit is large; proof automation and a useful Fire
fragment remain open research, with no measured implementation result.


---
## Proposal file: llp/0006.032-execution-context-and-lock-checking.rfc.md

# LLP 0006.032: Execution-context and lock checking

**Type:** RFC
**Status:** Draft
**Systems:** Language, Compiler, Interop
**Author:** Codex, requested by ccheever
**Date:** 2026-10-20
**Related:** LLP 0006, LLP 0001.002, LLP 0001.004, LLP 0001.006, LLP 0001.010
**Parent:** LLP 0006

## Summary and provenance

[confirmed] ccheever, 2026-10-20: requested proposals and panel selection for
the ten finalists, including Exposé and expensive mechanisms with important
properties. This is ranked idea 8, candidate 031 in
[the study](0006-novel-ideas.research.md#ranked-top-ten).

[inferred] Check that calls are legal in their execution context and that
expressible lock dependencies respect a declared order. This targets sleeping
under spinlocks, callback reentry into held locks, and context-incompatible
native calls. It does not promise arbitrary deadlock freedom.

## Existing design and new contribution

[observed] Fire's [effects](0001.002-fire-language.spec.md#9-effects-and-capabilities)
include `block`; its systems profile and workload proposals add no-allocation,
bounded, callback, and affinity restrictions. A coarse effect does not say
which lock is held, which interrupt context is required, or whether two calls
create an ordering cycle. Native lock/atomic semantics remain proposed work.

## Candidate design

[inferred] Represent restricted context as call obligations: may sleep,
may suspend, required thread/executor, held lock class, and applicable
interrupt/preemption state. Acquiring a lock returns an owned guard and updates
the checked context for its scope. Releasing consumes the guard. A callee's
requirements must hold at every call, including through callbacks and wrappers.

```text
holding spinlock Queue:
  enqueue_ready()       // permitted if context requirements fit
  blocking_read()       // forbidden
holding class A:
  acquire class B       // allowed only by declared dependency order
```

[inferred] This is semantic pseudocode, not Fire syntax. Start with a small
explicit class order and non-escaping scoped guards. Dynamic lock instances
within a class need a declared ordering key or dynamic checking; pretending
class order proves all object-lock ordering would be unsound. Unknown foreign
behavior is a trusted assumption or disqualifies the restricted call path.

[inferred] Callback effects must propagate both what they require and what
contexts they may create. An external library allowed to synchronously reenter
cannot be treated as an opaque nonblocking leaf. Thread affinity alone says
nothing about lock order. Interrupt properties are target-specific and available
only where the host meaningfully exposes them; portable applications do not
inherit a fictitious kernel execution context.

## Alternatives, cost, and interactions

[inferred] Lock guard/token libraries plus dynamic dependency checking may be
sufficient. Reuse ordinary effect/restriction propagation before adding another
general analysis. A compiler extension earns its place when interprocedural
context tracking catches defects that those libraries cannot encode cleanly.
Checks should be signature-local and incremental where possible.

[inferred] This is a native opt-in mechanism useful for selected Exposé
components, media callbacks, and runtimes. Exposé retaining Linux does not
mean Fire needs a kernel rewrite. Determine whether a real first-party component
actually owns the relevant context before expanding the supported vocabulary.
Device-memory ownership is a separate protocol; a correctly synchronized cache
does not establish correct locking, or vice versa.

## Experiment and decision

[inferred] Compare library tokens plus a dynamic checker with static call
contracts on a small service-locking fixture and a driver-style queue model.
Seed inversion, sleeping under a spinlock, incompatible executor calls, and
reentrant callbacks. Include legitimate same-class multiple-lock operations to
measure false rejection. Use at least one real native adapter before claiming
coverage of product paths; model interrupt semantics alone are insufficient.

[inferred] Record prevented defects, unexpressible safe paths, annotation and
agent repair costs, unchecked foreign fraction, and incremental check time.
Retain only the context dimensions a real workload uses. Narrow if most paths
are trusted or dynamic, and report the residual guarantee honestly. If selected,
extend composable restrictions and foreign callback contracts; do not add a
new universal lock language or mandatory whole-program deadlock analysis.

## Sources and confidence

[observed] Linux's [locking guidance](https://cdn.kernel.org/doc/html/latest/kernel-hacking/locking.html)
and [lockdep design](https://cdn.kernel.org/doc/html/latest/locking/lockdep-design.html)
document the relevant context and dependency hazards. [inferred] The narrow
checking mechanism is plausible; its priority depends on Exposé-owned native
paths and the amount of trusted foreign behavior.


---
## Proposal file: llp/0006.033-device-memory-ownership.rfc.md

# LLP 0006.033: Device-memory ownership

**Type:** RFC
**Status:** Draft
**Systems:** Language, Compiler, Interop, Pilot
**Author:** Codex, requested by ccheever
**Date:** 2026-10-20
**Related:** LLP 0006, LLP 0001.002, LLP 0001.008, LLP 0001.010, LLP 0001.013
**Parent:** LLP 0006

## Summary and provenance

[confirmed] ccheever, 2026-10-20: requested proposals and panel selection for
the ten finalists, including Exposé and high-cost/high-benefit mechanisms.
This is ranked idea 9, candidate 081 in [the study](0006-novel-ideas.research.md#ranked-top-ten).

[inferred] Express when CPU and device may access a buffer, including mapping
and cache-coherence obligations. Keeping bytes alive until completion is necessary
but may not establish that CPU access is valid or sees device writes.

## Existing design and new contribution

[observed] [Stable I/O leases](0001.008-tigerbeetle-systems-fit.rfc.md#22-stable-buffer-leases-and-explicit-completions)
already prevent reuse before retirement, and [GPU placement](0001.013-gpu-parallel-computation.rfc.md#23-make-placement-layout-and-lifetime-visible)
already covers device storage, layout, transfer, and asynchronous submission.
The incremental proposal is **adapter-specific physical mapping and coherence
obligations**, rather than counting leases or GPU address spaces again.

## Candidate design

[inferred] A device adapter declares a resource state machine for its memory
model. For one streaming-mapping class, an illustrative path is:

```text
CPU-accessible -> mapped/synchronized for device -> submitted/device-owned
-> completed -> synchronized for CPU -> CPU-accessible -> unmapped
```

[inferred] This is not a universal DMA sequence or Fire syntax. Persistent,
coherent, read-only, and concurrent mappings need different contracts. An audited
adapter may make a transition a no-op when hardware/API coherence establishes
its obligation, but must not infer that from stable address or `volatile`.
Required ordering barriers remain distinct from cache maintenance and completion.

[inferred] The mapping owns its backing allocation and pins the applicable
address-space association. Submission transfers the accessible lease; checked
CPU views cannot remain live while the declared protocol forbids access.
Completion generation/identity prevents an old event from releasing a reused
slot. Cancellation requests do not end device access. Teardown requires the
adapter's drain/quiescence proof or quarantine policy, not hopeful unmapping.

[inferred] Physical addresses and arbitrary MMIO remain behind an unsafe or
trusted boundary. The guarantee is that checked Fire clients obey the adapter's
declared protocol; it cannot establish a vendor driver or device is correct.
Failed hardware may prevent reclamation. Recovery must not free memory still
reachable by a device merely to make a scope terminate.

## Alternatives, cost, and interactions

[inferred] Prefer typed lease libraries and existing platform APIs. Much of
this may require no new language construct if unique resources, scoped views,
and transitions already express it. Compiler work is justified only by a
specific inability to prevent CPU aliasing or illegal transitions. Neither
the portable profile nor application buffers should acquire DMA annotations.

[inferred] Resource admission charges memory through device retirement.
Execution-context requirements may govern synchronization calls. Protocol
checking could generate wrappers later, but a driver library can start without
it. If Linux/vendor interfaces completely own the transitions, Fire may only
need a coarse foreign lease; implementing the hidden protocol again adds no value.

## Experiment and decision

[inferred] Use a noncoherent-device model and one real supported adapter.
Compare a carefully designed ordinary lease library with any proposed compiler
extension. Seed missing synchronization, premature CPU access, stale duplicate
completion, invalid map reuse, and teardown while submitted. Validate model
assumptions against the adapter rather than treating model success as hardware
evidence. No physical device operations are authorized by this design task.

[inferred] Record prevented access faults, trusted code size, copies, barriers,
retained memory, and annotation/agent cost. Keep the library if it establishes
the protocol; add only demonstrated missing access checks. Defer the whole
extension if no target product owns these transitions. If selected, refine
stable leases and foreign assumptions in the native/GPU design, not a portable
physical-memory abstraction.

## Sources and confidence

[observed] The [Linux DMA API guide](https://docs.kernel.org/6.16/core-api/dma-api.html)
distinguishes mapping and synchronization requirements. [inferred] Confidence
is high in the underlying distinction and lower in incremental Fire benefit
until first-party ownership of a physical adapter is demonstrated.


---
## Proposal file: llp/0006.034-hibernatable-tasks.rfc.md

# LLP 0006.034: Hibernatable tasks

**Type:** RFC
**Status:** Draft
**Systems:** Language, Compiler, Interop, Pilot, Kiln
**Author:** Codex, requested by ccheever
**Date:** 2026-10-20
**Related:** LLP 0006, LLP 0001.007, LLP 0001.011, LLP 0006.012, LLP 0006.028, LLP 0006.031
**Parent:** LLP 0006

## Summary and provenance

[confirmed] ccheever, 2026-10-20: requested proposals and a panel selection for
the ten finalists, including Exposé and expensive mechanisms with substantial
benefits. This is ranked idea 10, candidate 071 in
[the study](0006-novel-ideas.research.md#ranked-top-ten).

[inferred] Compile an explicitly checkpointable workflow into durable continuation
data, allowing its process to disappear between events. Resume only after code
compatibility, resources, and authority are revalidated. The potential benefit
is recoverable workflows and less retained mobile process memory.

## Existing design and new contribution

[observed] [Frozen snapshots](0006.012-frozen-heap-snapshots.rfc.md) store data;
[reload](0001.007-portable-execution-and-reload.rfc.md#5-reload-at-an-explicit-state-boundary)
transfers designated state; consumer applications already motivate durable jobs.
These do not establish compiler-checked eligibility of a persisted continuation.
The new mechanism must beat an explicit persisted state machine, not merely
rename one while requiring the same manual implementation.

## Candidate design

[inferred] Mark a restricted workflow and its checkpoint boundaries. Lower it
to named continuation states with serializable live values, a logical next
operation, code/schema identity, and unresolved external-operation identities.
At a checkpoint the checker proves eligibility of the captured state. Raw
pointers, borrowed views, held locks, live device leases, and foreign handles
without explicit rebinding contracts are ineligible.

```text
Prepared(transfer_id, immutable_payload, destination_reference)
AwaitingOutcome(transfer_id, recovery_identity)
Finished(receipt)
```

[inferred] These are illustrative durable states, not accepted Fire syntax.
The runtime atomically stores a checkpoint and coordinates exclusive ownership
of its resumable workflow. If duplicate workers are possible, the substrate
needs a generation/fencing contract; a persisted continuation alone does not
establish single execution. Scheduling and durable storage remain explicit
runtime capabilities, not hidden effects of every ordinary `await`.

[inferred] Resume resolves symbolic resource references through current
capabilities, checks current grants and revocation, and reacquires required
resources. A serialized reference conveys no authority by itself. Rebinding
can fail or be refused; it must not resurrect an expired privilege. Process
memory can be reclaimed only after outstanding native operations have retired
or transferred to an independent host owner.

[inferred] Code identity changes require a declared state migration or retention
of compatible old code; otherwise resume is refused with recoverable saved
state. Continuation layout is an explicit versioned schema, not raw stack bytes.
Do not promise arbitrary stack capture, cross-version compatibility, or exactly
once external I/O. A crash between side effect and checkpoint still requires
idempotency or explicit unknown-outcome recovery.

## Alternatives, cost, and interactions

[inferred] An ordinary durable job/state-machine library is the baseline;
a history/replay workflow runtime is another. Compiler support earns its cost
if it removes substantial manual continuation bookkeeping while catching
invalid capture and upgrade behavior. A restricted workflow library or
source-to-source transform may suffice without changing ordinary async.

[inferred] Honest cancellation/recovery outcomes provide useful obligations.
Crash-safety research could strengthen the substrate but is not required if an
existing transaction system meets the contract. Exposé lifecycle, background
policy, and power scheduling remain host decisions; serialization cannot grant
permission to run. Source-only changes should not incur universal durable-ABI
compatibility obligations.

## Experiment and decision

[inferred] Implement a transfer/sync workflow with manual persisted states,
a durable-workflow baseline, and generated checked continuation states. Crash
before and after effect/acknowledgement/checkpoint; revoke permissions; update
code incompatibly; race two resumptions. Compare recovery correctness,
unresolved effects, retained memory after process removal, serialized state,
migration authoring, and agent implementation/repair cost.

[inferred] Retain compiler support only if it provides a substantial correctness
or authoring advantage over explicit states. Memory reclaimed by killing any
process is not evidence that compiler-generated continuations helped. Narrow or
stop if authors still write essentially the entire state machine and all capture
rules manually. If selected, add an optional workflow transform and persistence
contracts; keep ordinary tasks and the initial compiler independent of it.

## Sources and confidence

[observed] [Temporal's tasks documentation](https://docs.temporal.io/tasks)
provides a history/replay-based alternative. [inferred] The mobile lifecycle
motivation is strong, but continuation evolution and external-effect recovery
make this a research-scale feature with uncertain advantage over libraries.
