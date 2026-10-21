<a id="llp-0001-fire--one-language-for-applications-and-systems"></a>

# LLP 0001: Laser — one language for applications and systems

**Type:** RFC
**Status:** Draft
**Systems:** Language, Compiler, Sunfish, Pilot, Chandler, Interop
**Author:** Original repository contributors; Codex (migration and replacement review)
**Date:** 2026-10-20
**Revision:** Codex, 2026-10-21 (Pacific), GPU experiment and version-control contract integration following the integrated-plan and prior-art updates; AOT guest-runtime requirements incorporated; Claude (Fable 5.1), 2026-10-21, records the LLP 0006.035 fold-in and the v0 specification; candidate semantics remain Draft.
**Related:** LLP 0000, LLP 0000.000, LLP 0001.000, LLP 0001.001, LLP 0001.002, LLP 0001.003, LLP 0001.004, LLP 0001.005, LLP 0001.006, LLP 0001.007, LLP 0001.008, LLP 0001.009, LLP 0001.010, LLP 0001.013, LLP 0001.014, LLP 0001.018, LLP 0002, LLP 0003, LLP 0004, LLP 0005, LLP 0006.024, LLP 0006.035
**Provenance:** [observed] Originally migrated from docs/design.md at 4b090c5. Revised on 2026-10-20 against the research corpus, local consumer code, and three blind directional reviews. Earlier text remains in git history; mechanisms below are proposals, not implementation claims.

## Destination and design status

[confirmed] ccheever, 2026-10-20: after describing the ambition to replace
Rust and TypeScript across our software, proposed making their replacement in
**exact2 and snapback4 the concrete project goal**.

[confirmed] ccheever, 2026-10-20: added [Exposé](https://github.com/ccheever/expose),
the operating system, to the target set.

[inferred] The plan now covers exact2, snapback4, and Exposé-owned OS software.
Replacing their targeted first-party code, preserving behavior and product budgets, and
improving the development loop is the finish line in
[§8.4](#84-definition-of-success). Broader use remains a later ambition.

[inferred] Laser is one general-purpose language for application logic, browser
modules, services, tools, and systems components. Rust and TypeScript remain
interop routes during adoption. A permanent TypeScript application tier would
leave half the goal unmet. Contract and Quarry can remain the declarative
interfaces of their products while Laser replaces their implementation and
application languages; their domain semantics do not belong in Laser's core.

[observed] No Laser compiler, runtime, or backend exists. The repository rules
and scope fence apply; no Draft below creates a merge requirement. The existing
names remain `laser` (compiler/CLI), `pilot` (checked execution), `sunfish` (build
and cache), and `chandler` (discovery/docs/audits over npm). They name facilities,
not four projects that must precede a useful program.

[observed] [LLP 0001.008](0001.008-tigerbeetle-systems-fit.rfc.md) proposes
changes needed to make a TigerBeetle-class database a good fit for Laser:
bounded storage phases, stable I/O leases, binary representation, and native
fault simulation. It is a later systems evaluation proposal; no port or
replacement of the exact2/snapback4 milestones is assigned.

[observed] [LLP 0001.009](0001.009-sqlite-and-embedded-databases.rfc.md)
examines SQLite and embedded database workloads: scoped page access,
recoverable allocation and cleanup, persistence contracts, C embedding, and
binary compatibility. Its [native page-store result](0001.009-sqlite-and-embedded-databases.rfc.md#31-native-surrogate-result)
tests reservations, failure cleanup, and uncertain commit outcomes; executing
those contracts in Laser remains a later systems probe. It shares mechanisms
with the game and TigerBeetle RFCs; no SQLite rewrite is assigned.

[observed] [LLP 0001.010](0001.010-media-workloads.rfc.md) examines video
players and FFmpeg-style media engines: native pipelines, shared frame
storage, audio callbacks, playback state, binary input, and optimized kernels.
It proposes a player backed by existing libraries and one Laser filter as a
later native evaluation; no player implementation or FFmpeg rewrite is assigned.

[observed] [LLP 0001.012](0001.012-aot-typescript-runtime.rfc.md) examines Laser
as the implementation language for an AOT TypeScript compiler and runtime.
Its guest-heap, embedding, and artifact requirements inform the Draft contracts
below; its collector and compiler experiments remain unassigned. This is a
systems evaluation workload, not another product completion target.

[observed] [LLP 0001.014](0001.014-version-control-workloads.rfc.md) examines
version-control workloads and a Git successor: lossless paths, durable
publication, immutable buffers and graphs, canonical bytes, native execution,
and failure replay. It proposes a small repository-engine experiment; no VCS
implementation or additional product completion target is assigned. Its
[integration map](0001.014-version-control-workloads.rfc.md#5-amendment-map-and-ownership-of-mechanisms)
records the general contracts now incorporated into the language, schema,
toolchain, and target drafts, alongside the remaining workload evidence.

[observed] [LLP 0001.016](0001.016-prior-art-integration.rfc.md) synthesizes
the ten additional language/systems reports and records four bounded host/model
experiments. Their supported corrections are now incorporated into the
language, toolchain, target, and reload drafts: explicit failure isolation,
bounded semantic inspection, distinct operation outcomes, complete dependencies,
and isolated replacement. Reactive and replicated-data mechanisms remain
product-triggered libraries. The [amendment map](0001.016-prior-art-integration.rfc.md#6-amendment-map-and-implementation-order)
records the destinations and remaining experiments; no Laser implementation or
agent-productivity advantage follows from these surrogate results.

[confirmed] ccheever, 2026-10-20 (Pacific): requested integrating the experiment
findings into the main design drafts. This incorporates candidate contracts;
it does not ratify them or assign compiler implementation.

[confirmed] ccheever, 2026-10-21: asked to fold the proposals the corpus had
decided to include into the language design and to produce a complete design
and specification for the first implementation attempt. [observed] The
[v0 specification](0001.018-laser-v0-implementation.spec.md) selects the
subset of the three specs that the first implementation builds, fixes the
decisions they left open, and sequences M1 and M2 as v0.1 and v0.2. The
panel-selected amendments of [LLP 0006.035](0006.035-top-ten-portfolio.decision.md)
are now in [LLP 0001.002 §8.8](0001.002-fire-language.spec.md#88-resources) and
[LLP 0001.004 §6.1](0001.004-fire-targets-interop-and-migration.spec.md#61-component-boundary-eligibility).
Both documents remain Draft and unassigned.

[observed] A three-seat directional panel (Astra, Fable, Grok; Muse
unavailable) reviewed this RFC, the three specs, and the v0 specification on
2026-10-21; the reviews are [GPT](reviews/0001.018-laser-v0-design.astra.md),
[Claude](reviews/0001.018-laser-v0-design.fable.md), and
[Grok](reviews/0001.018-laser-v0-design.grok.md) over one
[frozen packet](reviews/0001.018-laser-v0-design.panel-input.md). All three
found that v0 as first written tested the TypeScript side of the migration and
not the Rust, and built the agent toolchain before measuring it. The
dispositions, the revised v0 sequence, the cycle-reclamation wording now in
[LLP 0001.002 §8.7](0001.002-fire-language.spec.md#87-cycles-retention-and-what-the-program-cannot-observe),
and the one sequencing split reserved for ccheever are in
[LLP 0001.018 §11](0001.018-laser-v0-implementation.spec.md#11-panel-review-and-disposition--2026-10-21).

| Status | What it means here |
|---|---|
| Human direction | Replace Rust/TypeScript in exact2 and snapback4 and build Exposé-owned OS software; the four outcomes in LLP 0000.000 |
| Recommended first experiment | Stateful application slice, explicit resource lifetimes, incumbent controls, then native/browser conformance |
| Candidate design | Types, effects, ownership/sharing, runtime, backend, and package mechanisms below |
| Unresolved hinge | Which defaults and checked boundaries make several memory policies compose across targets |
| Later experiments | Advanced proofs, tuned variants, GPU codegen, hardware export, distributed caching |

[observed] Two blind passes with three reviewer families supported the destination
and testing retained state and callbacks first. The second pass supported a
small set of composable policies, with explicit access and resource contracts;
it did not establish their feasibility or choose a collector:
[GPT](reviews/0001-fire-language-design.gpt.md),
[Claude](reviews/0001-fire-language-design.claude.md),
[Grok](reviews/0001-fire-language-design.grok.md).

[observed] Those reviews preceded the two-product goal clarification. Their
inputs remain preserved as reviewed; the completion criteria below are the
subsequent planning revision.

[confirmed] ccheever, 2026-10-20: requested revisions to the LLPs following the
[integrated-plan assessment](reviews/0001-fire-integrated-plan.codex.md).
[inferred] The covering language, toolchain, and target specs now reconcile
the incorporated ideas: access reservations and scoped borrows; composable
profiles; stable contracts versus private inference; explicit callback/retirement
contracts; behavior review; and bounded evidence, compilation, and storage work.
These are candidate amendments to test, not ratified implementation results.

## Part 1: Why agents like Rust

[observed] Rust supplies useful baselines: static ownership checks, algebraic
data types, explicit errors, mature native libraries, and an integrated tool
workflow ([Rust research](0003.002-rust.research.md)). TypeScript supplies
another: direct access to application ecosystems and inexpensive iteration.
Neither a large training corpus nor familiarity alone establishes correctness.

[inferred] Laser should preserve the useful checks and library reach while
reducing complete task cost. Writing Rust's annotations is not free for an
agent: repair turns, long builds, documentation, and review all cost time.
Likewise a concise language is not successful if it pushes state management,
validation, or host integration into handwritten glue.

[inferred] Compare Laser with the actual incumbent implementation and with
inexpensive improvements to its tooling. A rewrite into a smaller module is
not evidence that a new language caused the improvement. Reuse correctness
fixtures and compare agent changes to equivalent modules, not unrelated
microbenchmarks. See Part 8 for controls and stopping conditions.

## Part 2: Design principles

[confirmed] ccheever, 2026-10-20: the author and the reader of Laser source is
an agent; humans do not read or review Laser code. Humans state intent and
review it in specifications, tests, contracts, package manifests, and audit
reports ([LLP 0000.000 §1](0000.000-fire-goals.principles.md#1-extremely-agent-native)).

[inferred] The [agent optimization priorities](0000.000-fire-goals.principles.md#1-extremely-agent-native)
apply to syntax and tooling: successful reasoning and end-to-end wall-clock
time take priority over token usage. Token savings cannot justify less reliable
reasoning or a slower checked-change loop; terseness is useful only when it
preserves both.

[observed] [LLP 0006.037](0006.037-local-reasoning-boundaries.rfc.md#successful-reasoning-across-the-agent-loop)
develops seven candidate mechanisms for those priorities, with failure examples,
feature-interaction cases, and experiments separating interface design from
context retrieval. Its mechanisms remain Draft.

[inferred] Boundary trust therefore cannot rest on a human reading an `extern`
block or an `unsafe` invariant in source. Those declarations are mirrored in
the package manifest and audit report, which humans do read, and the source is
the derived copy ([LLP 0001.004 §5](0001.004-fire-targets-interop-and-migration.spec.md#5-foreign-functions-and-the-c-abi)).

- **One understandable language.** Application and systems code share values,
  errors, modules, resource rules, and tools. Target-specific operations are
  explicit; browser execution does not silently introduce a second dialect.
- **Local reasoning.** Public signatures expose types and effects; the compiler
  explains allocation, sharing, foreign assumptions, and generated code.
- **Useful checked defaults.** Memory safety and required effects are part of
  normal execution. Proofs and restrictive resource profiles are opt-in.
- **Ordinary work is ordinary.** Strings, collections, closures, mutation,
  async I/O, JSON, scripts, and tests should not demand systems-level ceremony.
- **Written for agents.** One canonical spelling per construct, annotations
  proposed by tools with stable declared contracts and queryable private facts,
  stable item identities, and revision-checked edits independent of file layout.
  The surface stays familiar
  because agents' priors come from human code, not because humans read it
  ([LLP 0001.002](0001.002-fire-language.spec.md)).
- **Evidence before machinery.** Choose a real slice, measure against its
  incumbent, and add compiler/cache/proof infrastructure when it removes a
  demonstrated obstacle.

[inferred] Correct observable behavior is the first constraint. The early
experiment prioritizes application expressiveness and a short correct-change
loop; performance and footprint must be measured then, but production parity
is an adoption criterion rather than a prerequisite for a semantic prototype.
Systems control remains a required outcome, tested by a second real module.

## Part 3: Verifiability, testability, analyzability

### 3.1 Effects and capabilities in the type system

[inferred] Effects describe possible behavior, while capability values grant
particular authority. Candidate effects include allocation, I/O, failure,
blocking, nondeterminism, and suspension. Infer them within bodies; require
explicit public contracts. Higher-order functions propagate callback effects
rather than erasing them. Mutable access to an argument is part of its contract;
an empty I/O row alone is not a claim of referential transparency.

```
fn parse(buf: []u8) -> Result<Header, ParseError>
fn load(fs: Fs, alloc: Alloc, path: OsPath) -> Result<Config, LoadError> ! {io, alloc}
```

[inferred] These signatures are illustrative. The first function must actually
be checkable without allocation or panic before the tool may describe it that
way. An allocator or a bundle of host capabilities may be threaded through a
lexical environment, but its origin and transitive effects remain queryable;
there is no hidden ambient authority in checked library code.

[inferred] Importing a module, including running its initialization, grants no
external authority. Capabilities are unforgeable values; narrowing may remove
operations or restrict resources, never widen authority. A directory reader,
cache writer, and client restricted to one HTTPS origin are separate grants.
Closures, objects, generic containers, and async tasks preserve the authority
they carry: an `io` effect alone does not describe which resources a callback
can reach ([LLP 0001.002 §9](0001.002-fire-language.spec.md#9-effects-and-capabilities)).

[inferred] Application/deployment policy approves a ceiling for each resolved
dependency; a dependency's manifest requests authority and cannot approve
itself. Check actual transfers, including captured authority, against that
ceiling. Derive conservative footprints for audit without widening approval.
This requires a capture-aware interface model, not only a package manifest
([LLP 0006.011](0006.011-derived-authority-manifests.rfc.md)).

[inferred] Establish authority flow statically so ordinary checked calls need
no caller-stack inspection or per-call permission lookup. Keep runtime checks
where the resource or policy is dynamic: path resolution, endpoint selection,
redirects, revocation, and quotas. Existing close/lifetime checks also remain
unless independently proved unnecessary. The goal is inexpensive capability
passing, not a universal zero-overhead security claim; the RFC's experiment
compares implementations enforcing the same policy.

[inferred] The security claim is limited to checked Laser and the contracts of
its trusted primitives. An imported Rust function, C call, or JS callback can
perform ambient I/O or retain memory. Bindings therefore need conservative
foreign effects, ownership/reentrancy contracts, and an identified trusted
adapter. An effect annotation is not a sandbox for arbitrary native or JS
code. Enforcing restrictions on hostile foreign code requires host isolation.
Package audit reports must expose that distinction.

### 3.2 Graded verification: assert → property test → model check → proof

[inferred] Start with executable assertions and tests. Add contract syntax
only for forms whose meaning and checking behavior exist. Contracts specify
preconditions, success and failure outcomes, state mutation, and termination
where claimed. `old()` names an entry-state snapshot; its copying and capture
cost cannot be hidden. A conservation postcondition alone says little about
whether the requested transfer occurred.

| Evidence | Meaning |
|---|---|
| checked | Implemented type, ownership, and required-effect checks passed |
| asserted / tested | The supported predicate held on the executions tested |
| bounded checked | A stated model and finite domain were exhaustively checked |
| proved | A stated theorem was checked under its recorded assumptions |
| shadowed | Agreement with a named incumbent over recorded fixtures under a named relation |
| stale | Evidence recorded for an earlier revision, incumbent, toolchain, or oracle |
| unknown / unsupported | No stronger conclusion is available |

[inferred] Testing is not proof, timeout is not a counterexample, and a proof
about an extracted model is not automatically about machine code. The
[Lean proposal](0002-lean-verification.rfc.md) separates these links. Keep
expensive verification asynchronous; report the exact revision it covers.
A build claiming a required property cannot claim it from a stale or pending
result. Safety guards stay in optimized code unless justified removal preserves
the program's specified behavior. Runtime precondition checks remain at
untrusted ingress when no trusted proof supplies the precondition.

### 3.3 Determinism by default

[inferred] Define evaluation order, integer widths and overflow, string units
and comparison, collection iteration, error propagation, and observable
resource release. Candidate integer defaults are checked arithmetic with
explicit wrapping operations. Float support needs a specified baseline;
fast-math or approximate reductions must be explicit contracts, not silent
backend choices.

[inferred] Pure computations and tests with controlled capabilities should
replay. A seed alone is insufficient for arbitrary network timing, thread
interleavings, foreign code, or changing files. The simulator controls or
records clock, randomness, I/O completions, and scheduling. Production
parallelism, replica consistency, transactions, and durable ordering belong
to the chosen runtime and product libraries, not to a promise that effects
make every program deterministic. Deterministic builds separately require
complete inputs, pinned tools, and deterministic compiler scheduling.

[inferred] Product reaction/replication libraries keep input absence, unknown
answers, completeness, convergence, and application invariants distinct.
A convergent merge can still violate an invariant, and a seal preceding its
data cannot establish completeness. These [bounded-model lessons](0001.002-fire-language.spec.md#15-determinism)
guide optional libraries without changing Laser's global scheduling model.

### 3.4 The compiler as a queryable service

[inferred] Begin with structured diagnostics, check, run/test, format, symbol
and type/effect inspection, and version-matched reference examples. Report
independent errors together with stable codes, spans, and proposed edits.
A diagnostic can identify a likely root cause without promising exactly one
error for every cause.

[inferred] Text is the source of truth. Semantic edits carry expected revision
hashes and can be previewed. Distinguish an editor symbol identity from a
content hash: a renamed or edited definition changes content and may invalidate
artifacts. Do not promise that one ID is simultaneously stable under edits
and the hash of those edits. Pilot and compiled artifacts report the exact
source revision they ran; stale output cannot silently count as validation.

[inferred] Queries remain useful through invalid intermediate edits: return
declared interfaces and unaffected checked facts, label unknowns, and name
omitted context. Semantic multi-item edits validate their read dependencies and
apply atomically. Stable identity does not mandate one physical file per item;
compare optional item files against module files, including disk and metadata
cost. Human review uses the behavioral report in
[LLP 0001.003 §2.6](0001.003-fire-toolchain.spec.md#26-behavioral-review-without-reading-source),
with independent intent/examples and explicit evidence gaps.

[inferred] Distinguish request IDs, stable items, source/dependency revisions,
and live execution generations. Inspection returns bounded copied observations
without executing getters or retaining application objects; stale runtime
cursors fail explicitly. Unknown facts name missing dependencies, while output
omissions name budgets. Debug interventions cannot earn ordinary test evidence;
rerun the repaired program from declared inputs. These are safety and evidence
contracts in [LLP 0001.003 §§2–3](0001.003-fire-toolchain.spec.md#2-diagnostics-and-the-query-service),
not a measured productivity claim about a response format.

### 3.5 Remove opaque metaprogramming

[inferred] Prefer ordinary library functions, generics, and a few inspectable
derivations. Comptime is a possible extension for demonstrated residual needs,
not an obligation to implement a full meta-language first. If introduced, use
the same supported semantics, bounded work, no ambient I/O or FFI, declared
inputs, deterministic output, and an expansion query. Only serializable values
cross into generated programs; compile-time pointers do not. Measure expansion
and specialization costs separately. No proc-macro ecosystem is required.

### 3.6 Simpler ownership than Rust

[confirmed] ccheever, 2026-10-20: raised the possibility that developers need
to choose different memory models for different kinds of work.

[inferred] The proposal is **one safety and resource model with a small set
of selectable storage policies**. Separate three decisions that the earlier
phrase “memory model” bundled together:

| Decision | What the developer selects | What the language must check |
|---|---|---|
| Access and sharing | Unique mutable value, shared frozen value, or shared mutable cell/handle | Who may read or mutate, identity, alias validity, reentry, and isolation |
| Storage and reclamation | Owned allocation, region/arena, managed heap, or fixed/caller storage | Where data lives, when access ends, escape prevention, capacity and allocation failure |
| Resource lifetime | An accountable owner or scope for a file, socket, task, or subscription | Close/cancel behavior, use after close, and pending work, independently of garbage collection |

[inferred] These axes are not freely combinable. Begin with a small set of
legal combinations; ordinary shared mutable aliases are not made safe by
choosing GC. “Owned” does not forbid short checked borrows, and arena storage
does not decide whether a value may be mutated. Identity, copy/move rules,
access validity, mutation, and failure are part of a type's contract. Selecting
a policy can change that contract and its costs; it cannot silently change the
meaning of an already-declared type on another target or in another module.

| Storage policy | Candidate use | Cost and obligation to expose |
|---|---|---|
| Owned values and unique buffers | Systems objects and ordinary local values | Move/copy, exclusive access, deterministic destruction, allocator |
| Region / arena | Request/frame temporaries, parsers, temporary graphs | Region lifetime, reset, escaping references, destructor policy, bulk retention |
| Managed heap | Retained application graphs, closures, caches | Declared sharing abstraction, cycles, retention and collector/refcount cost |
| Fixed / caller-provided | Tight loops, embedded work, bounded services | Capacity, initialization, aliasing, exhaustion, no-allocation checks |

[inferred] Types and region declarations expose the relevant contract. A
module default may fill an omitted choice **at the declaration**; importing
or using that declaration never reinterprets it. Exported interfaces retain
the resolved contract. No global target flag changes sharing or resource
release. General polymorphism over arbitrary memory policies is deferred.

[inferred] Composition is the first experiment, with these explicit boundaries:

- A short borrow cannot escape its owner/region or survive unsupported
  suspension or reentrant callbacks.
- A copy/promotion into another storage domain exposes allocation and failure;
  graph promotion specifies identity and cycle handling.
- Shared graphs can hold access handles to a resource whose owner/scope remains
  accountable for closing it. A cycle cannot postpone required cleanup.
- Sharing uses a declared abstraction with the same validity, mutation, and
  isolation rules on every supported target; cross-thread sharing is a
  separate checked permission.

[inferred] Reject a managed object retaining an invalid arena reference, a
callback outliving its captures, or a conversion creating unchecked mutable
aliases. A no-allocation or no-managed-heap profile checks transitive operations
and foreign assumptions, including conversion and destruction. Reading managed
data from a restricted region requires a specified valid borrow contract.

[inferred] Profiles are bundles of independent restrictions, not disjoint
application and systems languages. No tracing GC, no backing allocation after
initialization, no blocking, bounded work, and target requirements can be
selected separately. Immutable sharing, async, and low-level layout may compose
when their requirements fit. Fallible allocation is an explicit operation/API;
the caller's profile cannot silently change `Err` into a trap.

[inferred] Keeping an object alive does not keep its collection buffer valid.
Shared aliases and callbacks must honor reservations for every borrowed place;
structural mutation fails before invalidating a view. Test nonescaping scoped
aggregates/projections as the minimal extension for frame, lexer, and page APIs.
Thread eligibility is recursive through fields, captures, and foreign affinity.
Logical close fences application use, while external I/O keeps stable leases
and callback code until acknowledged retirement. These candidate rules are
specified together in [LLP 0001.002 §§8–11](0001.002-fire-language.spec.md#8-memory-model).

[inferred] Native managed data might use reference counting or a collector;
JS may use host GC. Pick a concrete cycle strategy for each experimental
implementation before comparing it. The first portable subset excludes
observable user finalizers and weak references, and requires explicit
unsubscribe to break callback-retention edges. An unreachable managed graph is
garbage regardless of cycles; the first native implementation pairs reference
counting with a cycle collector confined to the object domain, and
explicit-break-only reference counting is its comparison arm
([LLP 0001.002 §8.7](0001.002-fire-language.spec.md#87-cycles-retention-and-what-the-program-cannot-observe)).
Closing is an observable state
transition; physical recycling time is a separately measured implementation
cost. Portability does not promise identical allocation timing or heap layout.

[inferred] A native Laser program may implement or embed a guest runtime with
its own tracing heap and language semantics. Laser's initial cycle policy and
absence of portable weak references do not restrict that guest language.
Root reachability, address stability, access permission, and VM lifetime are
separate obligations: a rooted guest value is not automatically safe to borrow
across collection or reentry. Reuse scoped access and accountable resources
through [guest-heap libraries](0001.002-fire-language.spec.md#810-guest-heap-libraries)
and an explicit [embedding contract](0001.004-fire-targets-interop-and-migration.spec.md#52-guest-runtime-embedding).
Prototype those interfaces before choosing new effects or a collector-aware
backend; implementing JavaScript must preserve its strings, exceptions, and
observable scheduling rather than inherit Laser's semantics implicitly.

[inferred] This is a candidate design, not a solved checker. Removing stored
borrows does not remove lifetime analysis. First exercise region escape,
escaping callbacks, cyclic retention, reentry, and cancellation; expand to
subviews, container mutation and threads when their rules are defined. Pilot
may dynamically enforce experimental rules, with that limitation visible.
Passing traces does not establish a static guarantee. Part 8 requires a minimum
static escape check before the first JS backend can conceal invalid lifetimes.

### 3.7 Explicit at boundaries, inferred inside

[inferred] Use explicit exported types, generic constraints, effects,
authority/capture bounds, and host requirements. Infer local variables and
expressions with bounded search.
Keep records, tagged unions, exhaustive matching, `Option`, and typed `Result`
central. Avoid a type system requiring arbitrary global search or unbounded
overload resolution. Value semantics, explicit copying/sharing, and collection
APIs must be documented before syntax is frozen. The compiler should explain
costly instantiations and rejected constraints at the caller.

[inferred] Tools can propose a public signature, but later widening is an
explicit semantic change. Private inferred summaries remain derived query/cache
facts; `laser fmt` does not weaken tasks, tests, contracts, grants, or trusted
foreign declarations to fit a body. Formatting remains useful without a
successful whole-package analysis.

### 3.8 Application runtime and standard library

[inferred] Early application work needs Unicode strings and bytes, growable
collections, owned closures, JSON, modules, errors, filesystem/process tools,
and async network interfaces. These have a place in the plan even when the
first interpreter supports only a selected subset. A small core is valuable;
a library so thin that every app needs compiler changes is not.

[inferred] Keep Unicode text, lossless native paths/arguments, and protocol
encodings distinct. Storage and process libraries declare host observation,
publication, and failure contracts rather than hiding them behind a portable
method name ([LLP 0001.004 §2.1](0001.004-fire-targets-interop-and-migration.spec.md#21-filesystem-process-and-persistence-contracts)).
Streaming APIs retain backing storage through explicit owners/leases and expose
their copy/retention costs. Persistent content IDs come from a declared codec
contract, never incidental source or memory layout
([LLP 0001.000 §D.5](0001.000-types-as-schemas.rfc.md#d5-schema-evolution)).

[inferred] Async lowering creates state machines, but a host still schedules
them and delivers I/O. Propose scoped tasks, explicit cancellation, deadlines,
backpressure, and cleanup on normal/error/cooperative-cancellation exits;
fatal trap boundaries have an explicit policy rather than a portable cleanup
promise. A trap invalidates the instance sharing potentially damaged mutable
state; task-local recovery requires an enforceable isolation boundary and a
surviving owner for pending host retirement. Catching a JavaScript host error
does not restore that state. Specify what happens when a callback
reenters, a task is cancelled while holding a resource, or a native completion
arrives after unsubscribe. No borrowed local may silently outlive suspension.
Detached work and shared mutable parallel state need explicit ownership and
synchronization contracts. Start with a controlled single-thread event loop;
add threads only with transfer/share rules and tests.

[inferred] Platform modules provide network, storage, clock, graphics, and
process services. Deterministic fakes implement the same interfaces for tests.
Crash isolation and supervision can be library/runtime facilities; memory
safety by itself does not make a native task restartable after arbitrary faults.

[inferred] Service contracts distinguish submission, close, cancellation,
known or unknown remote outcome, and physical retirement. A lost reply can
follow a committed write; retries and revocation need explicit contracts.
An effectful operation's result carries its commitment knowledge, an unknown
outcome is an obligation that scope exit must discharge, a resource transition
carries its obligation forward, and a budget capability exposes admission and
retirement by contract ([LLP 0001.002 §8.8](0001.002-fire-language.spec.md#88-resources),
folded in from [LLP 0006.035](0006.035-top-ten-portfolio.decision.md#concrete-amendments-selected-for-integration)).
Ordinary enums, resources, and runtime guards are the initial protocol tools.
Typed service bundles, RPC pipelines, isolated mutable graphs, and collectors
remain conditional experiments, not new core-language requirements.

## Part 4: Extreme performance and Wasm with zero runtime

[inferred] The historical title identifies the ambition, not a literal
no-runtime guarantee. The revised requirement is **no mandatory tracing GC or
large runtime for the systems profile**, and explicit, measured support costs
for applications. Native performance is a first-class requirement alongside
browser size and startup.

### 4.1 What Tiger style teaches, and how a language can enforce it

[observed] Tiger Style describes a particular systems workload and engineering
discipline ([research](0003.011-tigerbeetle-tiger-style.research.md)).
[inferred] Offer supported properties as an opt-in checked profile: no
allocation after initialization, declared capacities, bounded iteration, and
no recursion. Ordinary apps may allocate and recurse. Static stack or memory
bounds additionally require complete call graphs, foreign-call bounds, and
known frame/layout sizes; an absent recursion keyword alone is insufficient.
Time bounds require a machine and scheduling model. Unsupported bounds must
be reported, not guessed.

### 4.2 Memory management

[inferred] Provide layout, alignment, explicit allocation, owned buffers,
arena lifetimes, and narrow C-compatible types for systems code. Graph handles
need arena identity, generation validity, and safe access rules. SOA and SIMD
are candidate libraries or representations whose benefit should be measured;
no automatic SOA transformation is assumed to preserve every API or ABI.
Application sharing follows §3.6. Memory policy is selected explicitly by
type/region, with module defaults and transitive restrictions; allocation,
conversion, refcount, and collector costs remain visible.

### 4.3 Wasm with no runtime

[inferred] Wasm output includes whatever library, allocator, async support,
and host glue the program needs. Measure compressed download, instantiation,
steady-state cost, and the host boundary. Linear-memory and Wasm-GC designs
make different tradeoffs; neither follows merely from “no GC” in native code.
Begin with one supported representation, not two Wasm runtimes.

[inferred] Errors are values; traps/abort are separate failures. The host
boundary defines whether a trap kills an instance or a process. Wasm bounds
checks protect linear memory; eliminating source-level array checks needs
justification from bounded compiler analysis, not an external proof artifact
per site, and does not eliminate every engine check. No universal near-native
ratio or byte-sized hello-world claim is justified.

## Part 5: Compile time

### 5.1 Why Rust is slow

[observed] The research identifies monomorphization, dependency graphs, macros,
optimization, and linking as costs whose shares vary by project
([Rust](0003.002-rust.research.md), [LLVM](0003.015-llvm-and-mlir.research.md)).
[inferred] Do not use a universal LLVM percentage or “crate-level only” model
to predict Laser. Measure parse/check/lower/codegen/link, dependency work, peak
memory, and total CPU on our modules, with clean and warm caches.

### 5.2 Lessons from Zig, Jai, Go, and Carbon

[inferred] Favor explicit interfaces, compact compiler data, bounded inference,
and a useful execution path with little optimization. Custom native backends
are costly projects, not a prerequisite for fast checking. Jai and Carbon
throughput goals are not Laser measurements. A mature backend or C lowering is
a prototype option with debug-info and toolchain costs; LLVM/MLIR choices
remain experiments, not commitments inferred from this repository's tooling.

### 5.3 The design

[inferred] Start with a simple correct dependency graph and compilation unit.
Package/file compilation may be enough. Measure before function-grain caching,
remote execution, hot patching, or a new native backend.

[inferred] Package provenance and artifact dependency keys are distinct.
Item-level evidence reuse is possible without per-function native output. A
cached execution must validate current resolution/dispatch and input dependencies,
not just the bodies the previous run happened to reach.

[inferred] Keep interface checking, executable/test dependencies, installed
runtime compatibility, and retained-state compatibility separate. Fresh-versus-
cached fixtures must detect omitted interface, body, layout, dispatch, test,
and state dependencies. The [surrogate cache/replacement results](0001.016-prior-art-integration.rfc.md#10-experiment-results-and-design-consequences)
supply these counterexamples, not a Laser speedup or an ABI choice. Replacement
preserves old execution after a candidate trap only when candidate isolation
protects its state and resource owners.

1. Separate public interface hashes from body hashes. Interface-only clients
   can avoid rechecking after a body edit; inlining, generic specialization,
   comptime evaluation, derived layout, and optimization dependencies also
   depend on bodies or their derived results and must invalidate accordingly.
2. Cache keys include source/IR, dependency closure relevant to the artifact,
   compiler and standard library, target/CPU features, options, ABI/layout,
   generated inputs, and semantic/verification modes. Hashing incomplete inputs
   does not make a cache correct. Local recompute-and-compare tests precede a
   shared cache; untrusted remote artifacts also need origin/integrity checks.
3. Dictionary passing and specialization are alternatives to measure. Debug
   and release must have the same language behavior; release cannot silently
   remove required validation. Make code-size and dispatch costs inspectable.
4. Pilot executes supported checked IR without optimized codegen. Static
   safety checks or explicitly labelled dynamic enforcement remain on its path;
   heavyweight optimization and proofs can run separately. An unchecked run
   must never be described as a checked Laser result.
5. Proof caches identify the exact statement, model, implementation relation,
   assumptions, and tools. A caller proof under a callee contract can be
   reused when the callee body changes, but the whole-program claim still
   depends on fresh evidence that the new callee satisfies that contract.

[inferred] A function-level build is not independent of repository size when
an interface change touches many callers. The objective is work proportional
to actual dependencies and short local edits, not constant latency by decree.

[inferred] Bound local check-elision/inference work and keep guards when the
budget is exhausted. Mandatory checking and selected affected tests come first;
old-body probes, strength tests, schedules, shadows, and target comparisons
share the remaining edit budget, with asynchronous work marked pending. Measure
CPU, memory, I/O bytes/files, and peak/steady cache growth across edit histories.
Compact receipts and bulky traces have different retention policies; cache
budgets, eviction, and release pinning are part of the local design
([LLP 0001.003 §§3.5–4](0001.003-fire-toolchain.spec.md#35-the-total-edit-budget)).

### 5.4 Parallelism, including GPUs (an honest assessment)

[inferred] Multicore can help only after dependencies and shared state are
understood. Deterministic diagnostics and builds must survive scheduling
changes; more workers may duplicate work or increase memory. GPU compilation
and distributed execution are later hypotheses. The earliest wins should come
from a small semantic workload and avoiding unnecessary recompilation.

[observed] [LLP 0001.013](0001.013-gpu-parallel-computation.rfc.md) explores
executing application computations on GPUs: bulk operations, checked target
eligibility, retained device data, execution strategies, and explicit numerical
and failure contracts. It proposes designing these semantic boundaries early
while leaving backend implementation as a later workload-led experiment. GPU
execution of a program is distinct from parallelizing the Laser compiler itself.

[observed] The [GPU experiments](0001.013-gpu-parallel-computation.rfc.md#7-experiment-results--2026-10-21)
found a workload-dependent CPU/GPU crossover, savings from retaining
intermediates and reducing waits, and a subnormal arithmetic mismatch despite
safe compiler settings. Short kernel times alone did not establish the same
end-to-end or tail-latency advantage. These are host-language experiments,
not measurements of Laser.

[observed] The [Exact consumer follow-up](0001.013-gpu-parallel-computation.rfc.md#71-consumer-pipeline-follow-up)
ran 248 conditions over the existing production filter encoder. On Studio B,
two resident frames in flight nearly matched eight's throughput with roughly
one quarter of its p95 admission-to-ready latency. Real downstream-reader tests kept
output leases alive after producer completion, and tiny inputs exposed a
nonconforming Rust fallback under the selected rendering relation. These
results concern a filter slice, not full application presentation.

[inferred] Keep one language with checked computation contracts and separate
CPU/GPU execution strategies. Preserve bulk operations and their dependencies
long enough to choose placement and fusion; eligibility must include numerical,
access, and failure behavior. Keep optimized CPU execution as a strategy and
report transfers, submissions, waits, and the selected path. The draft
[language](0001.002-fire-language.spec.md#61-parallel-computation-contracts),
[toolchain](0001.003-fire-toolchain.spec.md#23-queries), and
[target](0001.004-fire-targets-interop-and-migration.spec.md#13-device-computation)
contracts carry these implications. Queue capacity and admission policy remain
inspectable strategy choices; publication, producer completion and the last
reader's retirement are distinct obligations. The
[next adapter experiment](0001.013-gpu-parallel-computation.rfc.md#72-next-experiment-typed-consumer-adapter)
tests that boundary over an existing encoder. Full consumer measurements must
determine dispatch policy; these results choose no backend, universal offload
threshold, fixed queue depth, or new implementation milestone.

## Part 6: Keep what people like about Rust

[inferred] Keep explicit errors, safe composition, native libraries, tests,
formatting, documentation, and usable debugging/profiling. Source maps or
native debug information are required for adopted code, not polish after a
benchmark win. Sanitizers and foreign-boundary tests complement static checks.

[inferred] The first Rust bridge uses a narrow C ABI with owned opaque handles
or buffers and explicit release. Define allocation ownership, thread affinity,
callbacks/reentry, error values, and unwind/trap policy. Existing rendering,
text, database, and crypto libraries can remain behind wrappers; wrapping a
large crate API is real work. A Rust crate is not automatically callable
through C. C headers expose declarations, not effects or ownership proofs;
unsupported macros/layouts need explicit adapters. See the
[Rust FFI guidance](https://doc.rust-lang.org/nomicon/ffi.html).

[inferred] Laser's internal ABI is initially unstable across versions; rebuild
compatible source together. C, JS, and selected wire interfaces have their own
versioned contracts. Native OS SDKs and GPU libraries remain dependencies;
replacing their implementation is unnecessary to adopt Laser for our code.

## Part 7: The training-data problem (the main risk)

[inferred] Familiar syntax is useful but not sufficient. Select a small,
consistent surface by testing representative tasks against Rust and TS model
priors. Avoid familiar syntax with silently different behavior. Ship concise,
version-matched references and executable examples covering ordinary app work,
not just arithmetic. Track documentation reads and re-sent context as cost.

[inferred] A corpus grows from real ports and checked examples. Translators
can help, but automatically translated code and generated tests need an
independent oracle; a checker only checks the property it implements. Proof
benchmarks do not establish general agent superiority or a need to train a
new foundation model. Run matched repair/evolution tasks across model families
before making an agent-native performance claim.

[observed] The requested
[learnability explorations](0006-novel-ideas.research.md#language-learnability-and-continuous-construction--2026-10-20)
separately investigate execution-based teaching, local reasoning boundaries,
generation order, continuous checked construction, error-detecting redundancy,
and language/model co-design. They distinguish unchanged-model context from
weight updates and preserve reasoning success and elapsed time as the primary
outcomes. All remain Draft experiments; they select no new syntax, model,
training project, or compiler requirement.

## Part 8: A pragmatic path

### 8.1 Workload inventory and replacement boundary

[observed] The review inspected exact2 at
`814f12e7250af76f86d828c44b5c208cdd4ba292` and Snapback's `snapback4/`
subtree at `50ff0372eb14d45582934c95a32879ea9ae32d9a`. These are source
snapshots, not reproduced benchmarks. Details and source paths are in
[LLP 0003.016](0003.016-exact2-contract.research.md#replacement-workloads)
and [LLP 0003.017](0003.017-snapback4-quarry.research.md#replacement-workloads).

[observed] Exposé's local checkout at
`354f968b0d51069be631cf817b408ee545c716a0` identifies Linux as its kernel
substrate and native services, capability brokerage, IPC, and Exact-based UI
as design workloads ([README](https://github.com/ccheever/expose/blob/354f968b0d51069be631cf817b408ee545c716a0/README.md),
[architecture](https://github.com/ccheever/expose/blob/354f968b0d51069be631cf817b408ee545c716a0/llp/0002-expose-os-architecture.rfc.md)).
This documentation inspection is not a complete source inventory or device
benchmark. Establish Exposé's first-party boundary before assigning its port.

| Workload | Laser must demonstrate | Existing boundary to preserve |
|---|---|---|
| exact2 TS data logic: RealWorld fetches, maps, optimistic state, Promise callbacks | Safe retained state, expressive data transforms, errors and cancellation, typed host I/O | Contract data/results and user-visible action behavior |
| exact2 Rust compiler/runner | Parsing, structured errors, graph access, fast builds, controlled layout | Contract syntax/plans and host/runner observations |
| exact2 rendering, text, and native hosts | Efficient calls and resource lifetimes across platform libraries | Existing Rust/C/OS libraries initially retained |
| snapback4 TS client: live reads, pending writes, unsubscribe | Stateful asynchronous application logic without target-specific lifetime rewrites | Client read/write/refusal states and subscription ordering |
| snapback4 Rust values, keys, meter, interpreter | Exact numeric/string semantics, bounded allocation, deterministic evaluation | Byte ordering, wire/storage values, refusals and metering |
| snapback4 device, storage, replicas | Same portable core across native and browser, restart/replay with adapters | Existing C ABI, Wasm interface, persistence and sync protocol |
| exact2/snapback4 tools and services | CLI/files/processes, HTTP/JSON, packages, tests, diagnostics needed to develop and ship the products | OS/host APIs through explicit capabilities |
| Exposé-owned shell, services, and native runtime | IPC/resource transfer, authority and revocation, lifecycle/recovery, responsiveness under resource pressure | OS service contracts, Exact integration, sandbox boundaries, and device budgets |
| Exposé hardware-facing components | Explicit native ABI, device-buffer ownership, execution-context and failure contracts where required | Linux/vendor interfaces and existing hardware enablement; retained dependencies remain counted |

[observed] [LLP 0001.006](0001.006-game-and-engine-workloads.rfc.md) records
Exact 2 game-engine findings and proposes additional experiments in scoped
borrowing, mutation authority, frame constraints, determinism, reload, and GPU
interfaces. Its candidate amendments remain Draft.

[observed] [LLP 0001.011](0001.011-consumer-apps-and-interview.research.md)
uses Interview to assess sprawling consumer applications: everyday data
shaping, CRUD and realtime operations, managed state, platform integration,
and local optimization. Its [executed follow-up](../experiments/0001.011-consumer-apps/REPORT.md)
tests field evolution, actual draft storage plus a separate publication
coordinator, and TS/Rust ranking/join kernels. The observed algorithmic gain
exceeded the additional native gain on its stress fixture; convenience and
Laser performance remain unmeasured. This is authorized research, not an additional product migration
commitment or a ratification of its candidate language changes.

[inferred] At experiment setup, classify the selected slice's modules as
rewrite, retained dependency, or platform adapter; count the wrapper code and
runtime work. “Replace Rust” means we can author the chosen product logic and
systems modules in Laser, not that every third-party library must be rewritten.
Contract and Quarry compatibility is a product requirement during migration.
This is a starting inventory of representative workloads, not an exhaustive
module list. Establish the full product boundary before planning the final
migration; include supported platforms and any components retired instead of
ported. Track assigned migration work through the existing product issues.

### 8.2 Milestones and falsifiers

[inferred] Proposed sequence, with no assigned implementer or delivery date.
M0–M3 test feasibility, M4 demonstrates useful adoption in the three products, and
M5 completes the replacement through incremental migrations. Each addition
must address a concrete obstacle in these products; ideas from the research
corpus do not automatically become required language features.
The first slice is one live subscription: decode a fixed message in temporary
storage, explicitly promote selected data into retained shared state, notify a
registered callback, and unsubscribe/cancel with I/O pending. It must compose
an arena, managed state, and owned resources **within one program**. Compare
with an owned/arena-based implementation of the same behavior, using existing
product transport/storage adapters. Repeated updates while still subscribed
test retention as well as eventual cleanup.

[inferred] Freeze the candidate combinations, cycle strategy, and acceptance
criteria before running the experiment. One event format with named comparison
relations covers values, mutable argument/public post-state, errors,
notifications, reentry, cancellation, close, and invalid-access outcomes in all
arms. A late I/O completion after close must be fenced/dropped without invoking
the user's callback. At logical close, subscriber handles become unusable and
registered user closures are released. Pending host operations may retain only
the declared operation-owned buffers/handles and a fenced completion token;
account for that retention until completion or explicit drain. They must not
retain the application graph merely to suppress a callback or revive the
subscription. After drain, no operation-owned resources remain. Specify failed
cancellation and cleanup errors as well. Measure physical recycling/peak and
retained memory separately. In each arm, explicit unsubscribe breaks callback
retention edges; broader cycle collection remains a later choice. Exhaustion
and promotion failures have specified outcomes.

[inferred] Name the slice's failure boundary and surviving host-operation
owners. Include a trap after partial shared-state mutation: refuse re-entry to
that state, retire outstanding operations without invoking damaged code, and
report required restart. A task label alone cannot discharge this fixture.
General reload and transported-service machinery remain optional; when used,
add candidate isolation and lost-response/unknown-outcome cases at those seams.

[inferred] Include negative programs for a retained arena reference after
reset, an escaping callback capturing a short borrow, access after close,
reentrant alias mutation of a borrowed buffer, listener A closing B during
delivery, an ended scope's handle, and a value hiding a thread-confined object.
Check native allocator retention for orphan cycles as well as root reachability.
Pilot must reject or trap invalid accesses according to its advertised enforcement.
Before M2, statically reject the supported region-escape case; continue dynamic
checks for rules not yet proved static. JS host GC keeping an invalid referent
alive must never be counted as a successful safety check. A failed workload
experiment rejects this candidate under the chosen requirements, not every
possible multi-policy language.

[inferred] Design authority flow alongside the callback/resource model, before
those interfaces are frozen. Add a data-only decoder and a callback carrying a
narrow capability to the early semantic counterexamples; a dependency update
must not acquire new authority by changing its own manifest. As the slices
gain filesystem and network I/O, run the bounded
[capability experiment](0006.011-derived-authority-manifests.rfc.md#first-experiment).
Claim package ceilings only after indirect transfers and separate compilation
are checked. Measure runtime and compilation costs on compiled targets; this
does not require a general capture calculus or a foreign-code sandbox for M0.

| Milestone | Deliverable | Evidence to advance / reason to revise |
|---|---|---|
| M0: baseline and semantic pressure test | Extract the subscription/optimistic-state slice and fixtures; specify access/resource counterexamples and the observation/retention oracle; sketch one scoped lexer/frame API | Required behavior fits one model; no-op mutation differs from the real mutator; an allowed internal-task refactor is not accidentally prohibited |
| M1: executable app core | Minimal parser/checker and Pilot for the slice; labelled dynamic enforcement where needed; partial queries, scoped test evidence, behavioral review, and replayed edit histories | Correct lifecycle/reentry without moving product logic into adapters; static supported region escape before M2; reviewers detect seeded wrong behavior without source; bounded agent/check work |
| M2: first compiled targets | Direct JS emit plus minimal C lowering of the same supported slice, as in LLP 0001.004; source maps/debug info, lockstep, and incumbent comparison; integrate only after §8.3 passes | Same logical/access behavior under host GC and native reclamation; native retention and JS size measured; no full custom backend project |
| M3: systems and mixed-runtime test | Port a key codec or lexer; exercise an Exposé mapped-buffer/frame/retained-I/O boundary and a mixed path with immutable sharing; define and test native thread transfer before claiming support | Incumbent bytes/errors preserved; zero-copy access and retirement safe; no hidden object transfer; runtime, bridge, compilation, and code-size costs meet the matched workload |
| M4: useful adoption in the three products | Add Wasm for the relevant shared systems core; integrate application and systems paths in exact2/snapback4 and a native Exposé service or runtime slice selected from its inventory | Conformance on claimed targets, preserved service/authority/lifecycle boundaries, product budgets, incumbent comparison and rollback; retained foreign code counted |
| M5: complete the target-product migration | Migrate remaining in-scope first-party logic, tools, and tests across exact2, snapback4, and Exposé; add libraries, bindings and optimizations as needed | Meet §8.4 across the three products through feature and bug-fix cycles; no completion claim while in-scope first-party logic remains in an incumbent language |

[inferred] Following the initial M3 codec/lexer probe, use the
[transactional page-store slice](0001.009-sqlite-and-embedded-databases.rfc.md#3-first-experiment-and-acceptance-criteria)
as a candidate early systems acceptance workload once the supported compiled
Laser subset can execute it. It combines page-cache pressure, retained cursors,
disjoint access during a B-tree split, fallible allocation/I/O, and crash
recovery; that RFC owns the fixtures, measurements, and falsifiers. Reuse the
applicable [cross-workload evidence](0001.015-cross-workload-contracts.rfc.md#6-product-callers-and-integration-order).
[observed] The [native surrogate](0001.009-sqlite-and-embedded-databases.rfc.md#31-native-surrogate-result)
has now tested these bounded interfaces and protocols. [inferred] Laser safety
and performance claims still require execution in Laser. The Laser slice remains
unassigned and conditional, with no full SQLite port or additional M0 prerequisite.

[inferred] JS and a narrow C lowering are paired to expose host-GC masking and
native cost early, not to require two broad production backends before feedback.
If measurement selects another route, record how it still tests application
ergonomics, browser semantics, and native lifetime/retention early. Use existing
backends and migrate one seam at a time; a parallel custom backend program and
self-hosting remain outside these milestones. Test all three products' relevant
shapes before calling the memory model generally suitable. Broader language
coverage, proof/cache/GPU projects, and adoption elsewhere follow demonstrated
need rather than becoming prerequisites for the three-product goal.

[inferred] The broader game, database, media, consumer-app, and deployed-runtime
RFCs are workload pressure tests. Reuse the common access/resource/profile
contract first; shaders, SQL/recovery engines, a media stack, general hot reload,
and an embedded interpreter are separate library/target experiments, not new
mandatory M0 features. Expand the prototype only when a product slice exposes
a concrete missing mechanism.

### 8.3 Evaluation and adoption criteria

[inferred] Fix the slice, input corpus, tool versions, hardware, correctness
oracle, and acceptable product budgets before running comparisons. Use the
current Rust/TS implementation as a control, plus the cheapest plausible
improvement to its checking/docs/build tooling. Apply equivalent bug fixes and
feature changes with matched model/tool budgets. Report multiple runs and
variation; a single successful port is feasibility evidence only.

[observed] In [24 prior-art repair sessions](../experiments/0001.016-prior-art/REPORT.md#a-agent-repair-and-incomplete-edits),
ordinary prepared text and structured JSON with the same facts each passed
12/12 saved repairs under a separately recorded corrected grader. Structured
presentation used 15.1% more median total tokens and 4.6% more median elapsed
time, missing the predeclared efficiency target. The original apparent
correctness difference was a grader defect; original results remain preserved.
[inferred] Test genuine type/effect context and bounded runtime inspection on
product repairs once available. This small presentation comparison neither
establishes nor rules out the benefit of those semantic services.

| Measure | Early prototype | Adoption requirement |
|---|---|---|
| Correctness | All named fixtures pass, and the adversarial schedules `laser test --schedules` derives from the capability contracts find no violation within the test budget ([LLP 0001.003 §3.4](0001.003-fire-toolchain.spec.md#34-adversarial-schedules-and-lockstep)); any unsupported behavior explicit | Existing conformance plus migration/persistence/rollback fixtures pass |
| Agent work and review | Count completion, defects, repairs, human help, tokens including docs/glue, and wall time; blind behavior review with seeded wrong defaults | Comparable or better complete change cost and reliable outcome review; an explicit trade required for regressions |
| Execution | Measure p50/p95, peak memory, retained objects, allocations/copies, and boundary calls | Meet the product's existing latency/resource budgets at equivalent behavior |
| Browser | Measure download, initialization, long tasks, and adapter overhead | Fit the product's browser budget, with working debugging and fallback |
| Compilation and evidence | Measure cold/warm/no-op/body/interface edits, first useful diagnostic, full affected-test/evidence cost, p50/p95, CPU, and peak memory | Meet provisional total budgets; small warm checks target subsecond feedback; pending optional work never becomes a pass |
| Disk | Measure bytes read/written, file count, emitted/debug size, and cache growth over a fixed edit sequence | Bounded steady-state storage, explainable invalidation, explicit retention/pinning, and no-op work without duplicate artifacts |

[inferred] Stop broadening if normal app changes need pervasive unsafe code,
manual lifetime plumbing, target-specific logic forks, or large foreign
wrappers that implement the hard behavior. Rework that experiment; do not
relabel a kernels-only success as replacement of both languages. Conversely,
do not reject a semantic prototype merely for lacking production optimization.

[inferred] Migration replaces one seam at a time. Keep the old implementation
as an oracle and selectable fallback until the new one meets the criteria.
For persisted/offline data, test old-reader/new-writer and the reverse, durable
replay, and mixed versions. Laser's pre-1.0 source instability never excuses
corrupting an incumbent protocol. This is a plan, not a request to modify the
consumer repos in the current documentation task.

### 8.4 Definition of success

[inferred] The concrete goal is complete when **exact2 and snapback4 can be
developed and shipped with their first-party Rust and TypeScript application
and systems logic replaced by Laser, and Exposé's in-scope first-party OS
software can be developed and shipped in Laser**, with these conditions demonstrated:

- **Coverage:** application and systems code across the three products, including
  the tools and tests needed to maintain and ship them. Map the final scope
  from the consumer inventories; a codec, SDK wrapper, or single successful
  application path is an intermediate result. Retire obsolete components
  explicitly instead of silently omitting difficult live components.
  Exposé's boundary includes its owned services, shell/runtime, and relevant
  hardware-facing code; Linux and vendor dependencies may remain. This is not
  a requirement to rewrite the Linux kernel or all drivers in Laser.
- **Product behavior:** required features and platforms remain supported;
  conformance, stored data, network protocols, mixed versions, recovery, and
  migration behavior meet the products' requirements. Contract and Quarry
  remain product interfaces unless their own plans change them.
- **Execution and builds:** meet the agreed latency, memory, download/startup,
  and build budgets on the actual product workloads. Any revised requirement
  is an explicit product trade, not a hidden consequence of the language port.
- **Development benefit:** repeated representative feature, bug-fix, and
  maintenance tasks demonstrate a better complete development loop than the
  Rust/TS control with inexpensive tooling improvements. Set the measures and
  acceptable tradeoffs before comparing; include correctness, agent cost,
  human review, Laser/toolchain upkeep, and boundary work. Comparable cost can
  justify an early adoption experiment; a sustained improvement justifies
  completing the replacement.

[inferred] Retained third-party libraries, platform SDKs, generated JS/Wasm
and type declarations, and thin compatibility bindings are compatible with
success. Document their ownership, interface, and maintenance cost. An
adapter that still implements our first-party state machines or core product
algorithms in Rust/TS is unfinished migration work. During migration, retain
the incumbent implementation as a test oracle and rollback option; completion
means normal development and delivery no longer depend on it.

[inferred] Laser's own compiler implementation language is a separate choice;
self-hosting is not part of this goal. Using Laser in other projects and winning
broad adoption are later opportunities. The two-product result must stand on
its own value even if neither happens.

## Part 9: Pairing it with a JS-compatible scripting tier

[inferred] The historical section name is retained for existing links. The
permanent TS-tier recommendation is superseded: Laser must serve application
code itself. This section now specifies the host and migration boundary.

### 9.1 What we want

[inferred] One Laser program should express ordinary app logic and use native,
JavaScript, or Wasm execution where appropriate. A browser host is a platform,
not proof that Laser has no runtime. Native and browser versions may bind
different services while portable logic and logical resource behavior agree.

[inferred] [LLP 0001.007](0001.007-portable-execution-and-reload.rfc.md) extends
this direction to embedded interpretation, OTA delivery, and reload at an
explicit application-state boundary. It compares existing Wasm/JS engines with
a Laser-specific payload and keeps ordinary native AOT builds independent of an
interpreter.

[observed] Its [completed Linux experiment](0001.007-portable-execution-and-reload.rfc.md#61-evidence)
found that lowering quality can reverse the compute ranking and that native-call
batching can dominate the comparison.

[inferred] Start the application prototype
with its existing JS host, retain interpreted Wasm as an alternative, and defer
a permanent custom ISA until a real product constraint justifies it. Laser
conformance, actual callback retirement and iPhone behavior remain untested by
that experiment; the [design consequences](0001.007-portable-execution-and-reload.rfc.md#62-what-the-results-change-in-the-design)
identify the next evidence needed.

### 9.2 Recommendation: literally TypeScript, in a strict profile

[inferred] This earlier recommendation is retired as Laser's destination.
TypeScript remains a supported consumer/producer and an evaluation control.
Use the existing TypeScript toolchain to check generated declarations; do not
implement a second TypeScript checker or require users to adopt a Laser-specific
TS dialect. Type erasure does not establish the checks Laser promises.

### 9.3 One type language, two execution models

[inferred] The revised goal is one source semantics with several target
implementations. Define supported integers, strings, collection order, equality
and identity, error/async behavior, and logical resource destruction once.
Native memory reclamation and host GC may differ only where unobservable under
that contract. Layout intrinsics and host APIs are explicit target facilities;
portable application logic must be substantial, not a tiny numeric intersection.

[inferred] No arbitrary lossless projection into TypeScript is promised.
Project the supported exported data/interface subset, validate untrusted
values, and use explicit adapters for the rest. `.d.ts` brands do not enforce
bounds or ownership. JSON representation differs from the in-process JS API;
[LLP 0001.000](0001.000-types-as-schemas.rfc.md) defines the proposed policies.

### 9.4 The boundary is the product

[inferred] Generated JS exports and `.d.ts` can make Laser modules normal npm
imports, but they must specify initialization and errors. Supported npm imports
into Laser use target-aware host bindings; npm storage does not make Node APIs
or arbitrary dynamic JS available in native code.

| Boundary mode | Required contract |
|---|---|
| Copied data | Validation, allocation/copy cost, limits, and error mapping |
| Opaque handle | Owner, identity/generation, release, thread affinity, and reentry |
| Borrowed view | Valid lifetime, memory growth/detachment, aliasing, and mutation rules |
| Callback / async operation | Capture lifetime, cancellation, completion order, exceptions, and declared/trusted effects |

[inferred] Begin with owned copies and handles at narrow seams. Add borrowed
views only when ownership and host behavior can enforce them. Keep hot
transitions coarse and measure them; scalar calls are not literally free.
Long work must yield or move off the UI event loop according to the host's
budget. Caught JS exceptions become typed boundary failures or explicitly
propagated foreign failures, never silently successful Laser results.

### 9.5 Alternatives worth knowing

[inferred] MoonBit tests a multi-target language; Koka and Hylo test different
memory/effect designs; Swift and Go test application libraries and compilation;
Bun's AOT work and existing Rust tooling are controls for the claim that a
new language is needed. Their exact benchmark ratios are not Laser targets.
The research synthesis records what to borrow, test, or defer.

### 9.6 Caveats

[inferred] Browser APIs and CPU features differ by host. Feature detection and
supported-target declarations belong in packaging. Wasm GC, shared memory,
component interfaces, and JS integration are distinct facilities with separate
availability and cost. A second backend requires conformance tests; sharing
IR or source alone does not establish semantic equivalence.

## Part 10: Registry: npm (decided)

[observed] npm is the existing proposed distribution choice. The replacement
review retains it and leaves a new registry out of scope.

[inferred] Ship source plus explicitly versioned target artifacts and exported
interfaces as needed. A package describes its toolchain, target support, and
foreign requirements. A content-pinned text lockfile makes inputs reviewable.
Resolver details remain an experiment; Go's minimal version selection cannot
simply be substituted for npm's ecosystem rules without analysis.

[inferred] Laser's resolver does not automatically execute install scripts.
Existing Rust/C dependencies may need a separately invoked trusted build path;
account for its separately approved build authority in the slice. Runtime
grants do not authorize build-time filesystem, network, or credential access.
Capability declarations are checked for Laser code
and reported as assumptions for foreign code. A compiler cannot derive a
native dependency's behavior from package metadata. Remote cache, hosted Chandler,
release auditing services, and scope registration remain future work.
