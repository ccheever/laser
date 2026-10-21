# Fire integrated-plan assessment after novel-idea triage

**Reviewer family:** GPT
**Provider / runtime:** OpenAI Codex, orchestration session
**Date:** 2026-10-20 (America/Los_Angeles)
**Redacted:** no; design documents and selected product source only
**Method:** repository review, primary-source checks, and a blind directional panel

## Direction

[inferred] Keep the destination and most of the architecture. Fire's best
opportunity is a small, composable language with an unusually useful compiler
interface: precise tasks, cheap checking, controlled execution, and evidence
about changes. The recent triage improves that direction. The next improvement
is to settle the remaining semantic contradictions and bound the everyday
toolchain work, rather than incorporate more speculative mechanisms.

[observed] There is no Fire implementation. This assessment finds textual
contradictions and architectural risks; it does not establish compiler speed,
runtime overhead, memory safety, or agent productivity. Incumbent experiments
in the corpus are evidence about particular mechanisms, not Fire benchmarks.
This review does not accept a document or change its proposed semantics.

## Context and provenance

[observed] Scope: the goals, main RFC, language/toolchain/target specs, Rust
shim proposal, schemas, tuned variants, Lean proposal, workload inventory,
prior-art synthesis, novel-idea triage, incorporated proposals, and relevant
experiment results. Foundation is empty. The governing documents remain
Draft in `llp/current/`; shelved and withdrawn experiments are not requirements.

[observed] Constraints: [LLP 0000.000, tradeoffs](../0000.000-fire-goals.principles.md#tradeoffs-and-evaluation),
[LLP 0001, principles](../0001-fire-language-design.rfc.md#part-2-design-principles),
and [the scope fence](../../rules/NOT-DOING.md). Preserve product behavior and
wire formats, measure complete agent work, use incumbent controls, and keep
expensive verification outside the interactive path. No compiler or consumer
rewrite is allocated by this review. Hand-off: none; recommendations remain
for the author to assess.

[observed] The panel received the same frozen working-tree snapshot, not
`HEAD`, and no other seat's response. Its input-manifest SHA-256 is
`c5cf69cdbbd505deb0d957a32ab8e1f37e8f19c205800304e1050ab90b3511b5`.
The snapshot and raw runner outputs are retained locally at
`/var/folders/yp/_12yp6653wn7x0_vvt87c5q80000gn/T/fire-plan-review-20261020-0pu1t0qa`.
Panel provenance and reconciliation are recorded below. The panel read the
snapshot independently; the primary reviewer subsequently checked its claims
against the specifications and the selected product source.

[observed] Additional direct product inspection covered Exposé's README,
Cargo workspace, synchronous DRM request in
`product/backend-drm/src/lib.rs`, and borrowed mapping accessors in
`product/backend-drm-linux-sys/src/state.rs`. These are pressure tests for
the requested systems use cases, not a claim to have audited the OS.

## Findings

### 1. The application/systems partition is too rigid for mixed workloads

[observed] [Language §1](../0001.002-fire-language.spec.md#1-scope-conformance-and-profiles)
and §14 prohibit frozen declarations, managed storage, and async in systems
modules, while layout and raw-pointer operations are unavailable to portable
modules. The translator maps immutable `Arc<T>` to frozen data, and the
proposed thread model relies on sharing frozen data. The parent RFC's actual
requirement is no mandatory tracing collector or large systems runtime, a
weaker and more useful constraint.

[inferred] Mixed applications need retained state, immutable shared buffers,
asynchronous I/O, and narrow low-level operations together. Portable wrappers
can already call systems functions, so it is too strong to say such a program
is impossible. The risk is compulsory module restructuring, representation
conversions, and glue in ordinary native work.

[inferred] Make profiles convenient bundles of independent restrictions:
no tracing GC, no allocation after initialization, no blocking, bounded work,
and target requirements. Check the operations and reachable dependencies that
violate each restriction. Layout support should not itself prohibit async;
immutable sharing should not itself demand a tracing collector. Preserve one
meaning for types across every bundle. Prototype this composition before
ratifying a universal storage default or a particular collector.

### 2. The memory rules need concrete counterexamples before they become an oracle

[observed] [Triage's existing defect list](../0006.024-novel-ideas-triage.decision.md#draft-defects-found-during-the-review)
already identifies three unresolved problems: a snapshot listener can be
invoked after another listener closes it; `create_client` returns an ended
scope's handle; and a `value` may contain a thread-confined object even though
§11.1 declares all values transferable. These are unfinished corrections,
not new discoveries of this review.

[inferred] Require transferability to be derived recursively through fields,
closure captures, and resource affinity. This need not impose handwritten
annotations on ordinary values; Rust's automatically derived transfer rules
provide a concrete precedent ([Rustonomicon](https://doc.rust-lang.org/nomicon/send-and-sync.html)).
Test a value containing an object handle as a negative example.

[inferred] Add a reentry counterexample: borrow a value collection from an
object, invoke an opaque callback that mutates the collection through another
object handle, then use the view. Keeping the object alive does not keep its
old collection buffer valid. Define a static exclusion, dynamic access guard,
or snapshot rule before describing this as safe. Likewise, define release of
managed handles held inside a region, despite the region's no-destructor rule.

[inferred] Explicit cycle breaks are a plausible experimental policy, but
the retention test must also measure orphan cycles: graphs unreachable from
the subscriber can still occupy an RC heap. Use native allocator accounting
over repeated create/update/close/drain sequences as well as root reachability.
Do not infer native retention from successful execution under host GC.

### 3. Safe borrowed APIs need an escape route that does not mean copying

[observed] [Language §8.3](../0001.002-fire-language.spec.md#83-borrows-are-second-class-the-one-rule)
forbids returning views and putting them in any aggregate. Exposé's
`AtomicPresentRequest<'a>` contains a borrowed image and is explicitly consumed
synchronously; `MappingView::as_slice` and `as_mut_slice` expose a view tied to
the mapping owner. These small interfaces exercise the restriction more
directly than an owned key encoder.

[inferred] Test scoped projections and non-escaping aggregates of views with
inferred lifetimes. An alternative is a scoped callback API. Preserve the
prohibition on outliving the owner or crossing unsupported suspension, and
check alias invalidation as well as lifetime. Merely attaching `@r` to a view
does not establish that intervening mutation is safe. Hylo's projection model
is relevant prior art ([introduction](https://hylo-lang.org/introduction/)).

[inferred] This is a performance and library-composability hypothesis, not
a proof that the current model always copies: splitting an argument into a
view plus metadata, or using owner/index pairs, can avoid a copy. Compare those
alternatives on a lexer, a mapped buffer, and a synchronous frame submission.
Count allocations, bytes copied, additional checks, unsafe obligations, and
agent repair work. Keep the simplest version that meets those workloads.

### 4. Compiler-derived facts must not become accidental public obligations

[observed] [Language §3.1](../0001.002-fire-language.spec.md#31-tool-owned-annotations)
makes formatting write inferred effects, storage, bounds, and types into
source, but gives agent-written annotations the status of claims. It does not
specify how those origins remain distinguishable on the next edit. §3.2
additionally requires one physical file per item, although stable identity
and file layout are independent concepts.

[inferred] Distinguish declared constraints from inferred implementation
facts. Public signatures are stable contracts: tools may propose their initial
form, but a later widening should be one explicit semantic change, not a repair
that silently weakens a typed task. Private inference can recompute freely.
Keep derived interfaces queryable and cached; avoid making ordinary formatting
depend on successfully analyzing the whole dependency graph.

[inferred] Keep stable item identities and revision-checked atomic edits.
Treat one-item-per-file as an optional layout to measure against module files,
not a language invariant. It reduces some textual conflicts but cannot remove
semantic conflicts, and its file-open, scan, metadata, and cache-storage costs
remain unmeasured. Ordinary type errors should still permit queries for facts
known about unaffected items and declared interfaces, with unknowns labelled.
Typed holes alone do not cover the usual invalid intermediate edit.

### 5. Bound both the compiler and the evidence work paid for by an edit

[observed] [Language §6](../0001.002-fire-language.spec.md#6-numeric-semantics)
requires every provably redundant check to disappear, whereas
[toolchain §4.2](../0001.003-fire-toolchain.spec.md#42-modes) requires a recorded
proof artifact for each eliminated check. These obligations are not reconciled
with the minimal-optimization modes. The triage already recommends bounding
the analysis, but the spec still carries the stronger text.

[inferred] Specify bounded local range, dominance, and loop analyses, retain
checks when justification is unavailable, and report the residue. Ordinary
compiler optimization should use its trusted correctness argument; separately
checked proof artifacts can discharge selected stronger claims. Do not put a
new certificate pipeline in the path of every bounds-check elimination.

[observed] [Language §12](../0001.002-fire-language.spec.md#12-tests-contracts-and-examples)
adds old-body and trivial-body runs to edits; shadow comparison, schedules,
and target comparison add further work. Whole-module calibration took 9–63
minutes per cell, and the per-item experiment remained pending in the reviewed
snapshot ([spec-strength result](../0006.009-spec-strength-and-unobserved-surface.rfc.md#experiment-result--2026-10-21)).
The toolchain already sends full target matrices asynchronously; this review
does not propose that as a missing feature.

[inferred] Give the combined per-edit work a total budget, not a separate
budget for every feature. The mandatory path is safety/authority checking and
the selected affected tests. Allocate a bounded share to cheap comparison and
schedule samples; queue expensive strength analysis and broad matrices with
revision-bound pending or unknown results. No pending analysis becomes a pass.
Keep critical release requirements explicit. Equivalent behavior after an
optimization can legitimately be unwitnessed by result tests.

[inferred] For compilation, keep Pilot and bounded checking cheap; measure
compact generic bodies/dictionaries against specialization, and spend release
optimization only where runtime or size measurements justify it. Reuse complete
dependency keys and stop propagation when the resulting interface or summary
is unchanged. Rust's incremental-query implementation is useful prior art,
not evidence of Fire's eventual speed
([rustc guide](https://rustc-dev-guide.rust-lang.org/queries/incremental-compilation-in-detail.html)).

[inferred] Disk needs an explicit policy. Record bytes read/written, file
counts, and cache growth after a sequence of edits, as well as CPU, peak memory,
wall time, and code size. Separate compact evidence metadata from bulky traces
and recomputable artifacts; bound caches, evict stale intermediates, and retain
chosen release evidence. The transcript experiment already produced about
2.9 MB for 18 tests, with two tests accounting for most of it
([transcript result](../0006.021-effect-transcripts.rfc.md#experiment-result--2026-10-21)).
Content addressing does not by itself bound storage.

### 6. Agent-only source needs a behavioral review surface now

[observed] Humans are meant to review intent and evidence, while tests and
contracts are currently expressed in Fire. The proposed change report remains
a recommendation in [triage change eight](../0006.024-novel-ideas-triage.decision.md#spec-and-design-changes-recommended).
The regeneration experiment demonstrated omitted defaults and numeric behavior
despite passing available tests; the later decision correctly withdrew the
idea that a spec hash makes bodies disposable.

[inferred] Make a compact behavior report part of the first agent experiment:
the requested change and its independent acceptance examples; API, schema,
authority, and resource-lifetime changes; concrete before/after observations;
performance deltas; evidence and explicit unknowns. Humans can review scenario
data and generated explanations while agents maintain executable tests. A
report derived only from the implementation cannot supply missing intent.

[inferred] Use one event format and comparison engine, with distinct named
relations. Compiler conformance can require precise portable scheduling and
resource behavior. Migration and refactor comparisons may abstract internal
tasks while preserving externally promised behavior. Otherwise internal
scheduler structure can become an accidental optimization prohibition.
Golden transcripts preserve observed behavior, not correctness or quantified
properties; retain independently chosen requirements and property tests.

[observed] More concretely, [toolchain §3.2](../0001.003-fire-toolchain.spec.md#32-the-trace)
retains the entry result and ordered events but omits caller-visible mutated
state. The transcript experiment's interpretation explicitly includes public
state and incorrectly says the same projection is already in the spec.
A buffer-filling function returning `()` and a no-op can have identical listed
projections. Existing assertions may distinguish them, but projection equality
alone cannot replace those assertions. This is a new integration defect found
by Astra and verified against both texts.

[inferred] Require each comparison to declare its observation boundary:
results, mutable argument post-state, relevant observable object state, and
required external events, with identity correspondence where necessary.
Record only the declared observations, not an indiscriminate heap snapshot.
Use a no-op mutator and an allowed internal-task refactor as opposite tests of
whether a comparator is too weak or too restrictive.

[inferred] Keep an independent expected-result corpus and the proposed small
semantic model where useful. Shared-IR agreement alone cannot establish
correctness, but it is also too strong to dismiss independent fixtures merely
because implementations share an IR. Do not make a complete second interpreter
or proof system a prerequisite for the first useful prototype.

### 7. Reconcile the covering specs instead of making agents reconstruct amendments

[observed] The parent milestone table puts native at M3, while the targets
spec puts a bounded C lowering alongside JS at M2. The target spec still emits
`todo!(...)` while the language defines a whole-body `todo` hole. Incorporated
child proposals still mention `tested (strong)`, one strongest evidence state,
and successful unsupported-target skips, despite the covering specs rejecting
those ideas. These are semantically different instructions along active links.

[inferred] Make the covering specs authoritative for candidate semantics and
replace superseded proposal prescriptions with explicit links to the adopted
version. Preserve experiment history as history. This is deletion and
reconciliation, not another registry or process layer.

[inferred] Clarify scoped results for incomplete packages: complete test
closures and translated items may produce evidence while package status stays
incomplete. Reaching a hole is incomplete, never a successful execution or an
ordinary catchable failure. The existing text substantially intends this;
claims that every partial translation is necessarily untestable overstate it.

### 8. Generated shims must not invent callback contracts

[observed] [Shim §D.3](../0001.005-generated-rust-shims.rfc.md#d3-the-mapping)
maps an `impl Fn(...)` parameter to a closure bounded to the synchronous call.
Such a Rust parameter can instead carry a `'static` bound, be retained, and be
called later. Other signatures admit transfer to another thread. §D.4 defaults
affinity to the calling thread and calls an effect row conservative even
though it omits `block`. The target spec already requires behavioral boundary
declarations; the generator's defaults do not establish them.

[observed] A local Rust check compiled and ran
`fn retain(f: impl Fn() + 'static) -> Box<dyn Fn()> { Box::new(f) }`,
then invoked the returned callback after `retain` returned (both exit codes
zero). Rust's [`Fn` documentation](https://doc.rust-lang.org/std/ops/trait.Fn.html)
defines call behavior rather than a synchronous retention contract;
[`thread::spawn`](https://doc.rust-lang.org/std/thread/fn.spawn.html) separately
requires transfer and lifetime bounds. This check establishes the signature
counterexample, not the behavior of a Fire shim, which does not yet exist.

[inferred] Automatically derive layouts and mechanical conversions, then
require an explicit, versioned contract for callback retention, release,
reentry, affinity, failure, and unwind behavior before emitting a safe wrapper.
Refuse unsupported cases. A retained callback needs an owned registration
whose close/drain rules are expressed as a resource, not a temporary capture
freed at call return. Conservative effects must include possible blocking.
This is a safety prerequisite for trusting shadow runs and evidence generated
through the same adapter, not an argument against generating shims.

### 9. Package provenance and evidence dependencies must be different keys

[observed] [Toolchain §4.1](../0001.003-fire-toolchain.spec.md#41-units-and-keys)
calls the package the compilation unit and includes source of the unit in every
artifact key. Read literally, this invalidates evidence on unrelated body
edits, contrary to the newly adopted per-item caching assumption. This is a
textual conflict or ambiguity; its actual cost cannot be measured without an
implementation.

[inferred] A package snapshot can identify provenance while a test/evidence
key covers only its complete semantic dependencies: relevant bodies,
resolution and dispatch inputs, layouts, fixtures, starting state, fakes,
schedule, target, and tool versions. Never omit dependencies merely because
the old run did not call a newly introduced target. Keep package-level native
compilation initially if adequate; item-level evidence reuse does not require
per-function object files or a distributed compiler.

## Smallest decisive implementation experiments

[inferred] Continue the existing M0/M1 approach with these pressure tests,
using existing fixtures and small adapters rather than a wholesale migration:

| Experiment | Decisive observation |
|---|---|
| snapback4 subscription plus exact2 optimistic-state change | Correct close/reentry/cancellation, bounded native retention, and fewer complete agent repair turns |
| Lexer/codec and Exposé borrowed frame or mapped-buffer API | Safe zero-copy composition where the incumbent has it, without spreading raw-pointer obligations through normal code |
| One mixed native path with immutable sharing and a thread handoff | Low-level operations compose with retained state; object-containing transfers are rejected |
| Replayed body/interface edits and a blind behavior review | Small edits touch little work and disk; reviewers detect deliberately wrong defaults without reading Fire |

[inferred] Measure clean, warm, no-op, body-only, and interface edits; cold
process startup and a warm session separately; p50/p95 latency, CPU-seconds,
peak memory, disk growth, runtime costs, and correct task completion. Compare
against improved Rust/TS tooling as the plan already requires. A 15-second
rebuild ceiling is not itself an excellent interactive target: establish a
tighter measured subsecond objective for small warm checks and Pilot tasks.

[inferred] Preserve typed implementation tasks, explicit resources, declared
authority, deterministic fakes, precise test caching, schema generation,
fixture shadowing, and cross-target comparisons. Keep the expensive mechanisms
optional and measured. The novel ideas should enrich the compiler's answers
without making every simple edit invoke every analysis.

## Concurrent additions reviewed separately

[observed] Three workload/runtime RFCs and a replay-experiment addendum arrived
while the panel was running. The primary reviewer read these separately; they
were not in the panel snapshot and no panel endorsement of them is claimed.
The core language, toolchain, targets, and shim specifications remained the
same during that read. The new drafts propose amendments rather than applying
them, so the findings above still describe the covering specs.

[inferred] The [game/engine proposal](../0001.006-game-and-engine-workloads.rfc.md)
already develops several of the right repairs: scoped aggregates, access
reservations respected by every alias, recursive thread eligibility, bounded
scratch/pool operations, and explicit CPU–GPU layouts. Prioritize its access
experiments and reconcile their results into §8 and §9 of the language spec.
These are existing candidate improvements, not additional proposals needed
from this review. Keep deterministic simulation math and explicitly relaxed
rendering operations distinguishable; do not treat a GPU binding as a reason
to begin a Fire shader compiler.

[inferred] The concurrent [TigerBeetle systems-fit proposal](../0001.008-tigerbeetle-systems-fit.rfc.md) usefully adds
startup-sized pools, stable owned buffer leases, and the distinction between
logical close and confirmed I/O retirement. That distinction is especially
valuable for Exposé, GPU submission, and storage adapters. Explicit completion
state machines are a valid alternative to systems `async`; do not demand one
syntax for all runtimes. Reconcile these leases with the game proposal's access
scopes and the existing resource model, rather than building separate lifetime
systems. Its lower-level durability boundary also correctly differs from the
SQLite boundary on which the earlier crash-search experiment was withdrawn.

[inferred] The concurrent [portable-execution/reload proposal](../0001.007-portable-execution-and-reload.rfc.md) chooses a sound
initial boundary: replace a designated module, keep the installed native host
fixed, reconstruct or explicitly migrate state, and drain or fence old
callbacks. Its separation of compiler IR, distribution envelope, and private
execution cache is useful for compile and disk economy. Keep runtime selection
conditional on real host-call, startup, memory, payload, and reload measurements;
a tiny custom-bytecode loop cannot justify a permanent new VM. The first
prototype should account for the simultaneous old and candidate state and code.

[observed] At the time of this supplemental read, the TigerBeetle and portable
runtime files both used `0001.007`, with the portable draft still untracked.
The concurrent authors subsequently resolved the collision by moving the
TigerBeetle draft to `0001.008`. This review left those files untouched.
An initial `0001.009` SQLite synopsis also appeared at the end of this review;
it named scoped page access, recoverable allocation, persistence, and embedding
but did not yet contain a detailed design. No substantive review of that later
design is claimed.

[observed] The new replay-capsule second-round result reports successful replay
of 24 authenticated recorded cases under declared substitution and rejects its
secret-dependent negative control. Its own addendum correctly limits this to
recorded observations, not proof of secret independence. This does not change
the recommendation to keep production replay optional and account for its
capture/storage costs. Per-item spec-strength costs remain an empirical issue.

[inferred] Reuse one small application/access experiment and one native
buffer/resource experiment across these proposals. Adding all their feature
lists to M0 would obscure which change earns its cost. Pools, ECS, database
simulation, rendering, and deployment remain libraries or conditional later
work; the common language investment is the access/resource contract.

## Validation and changes made

[observed] This task added this assessment and appended actual reviews to the
three existing family artifacts. It did not change the language specifications,
proposal statuses, consumer code, or working-set links.

[observed] `npm run check` completed in 2.58 seconds. Caps regression tests
passed 22/22, issue formatting passed, and LLP validation reported zero errors
and zero unchecked references. The aggregate command exited 1 solely because
the concurrently expanded working set contained 16 documents against its cap
of 15. Review artifacts do not count toward that cap. Choosing which concurrent
proposal or older link to archive is outside this review's changes.

## Panel reconciliation

[observed] PANEL: integrated Fire plan after novel-idea triage; GPT/Astra,
Claude/Fable, Grok; one pass. All three returned actual reviews with exit 0.
Muse was attempted with the skill's requested `muse-wonder-full` model and
failed to start: model unavailable or access denied (exit 1). No review from
that seat is claimed. Responses are appended, without replacing earlier
passes, to [GPT](0001-fire-language-design.gpt.md),
[Claude](0001-fire-language-design.claude.md), and
[Grok](0001-fire-language-design.grok.md).

[inferred] **Direction:** keep one language, typed task context, explicit
resources/capabilities, independent product oracles, and precise evidence.
Resolve the access, observation, and boundary contracts with small executable
examples before broadening implementation. Reviewer agreement is advice, not
a proof of feasibility or a human acceptance.

[inferred] **Agreed:** Claude and Grok identify the profile-composition problem
and the missing human-facing behavior report. Astra and Claude identify
borrow/access limitations and contradictions in the cost or granularity of
per-edit work. The already recorded close/scope/transfer/elision defects remain
unresolved.

[inferred] **Single-seat findings checked and upheld:** Astra's retained-Rust-
callback counterexample, omission of public post-state from the comparison
projection, and package-source versus item-evidence key conflict. Claude's
annotation-provenance concern also holds; the response should distinguish
public contracts from freely recomputed private facts.

[inferred] **Remedies narrowed or rejected:** a portable wrapper can call a
systems function, so the profile restrictions do not prove that every mixed
program is impossible. Different types for a native value and an opaque FFI
handle are not inherently inconsistent. Arbitrary `@r` views still need alias
checks. Do not adopt automatic public-effect widening or defer required grant
checking. Do not turn a reached hole into an ordinary successful execution;
clarify per-item success under an incomplete package instead. The existing
text already permits meaningful complete test closures, so the claim that
all partial translation must be untestable is too strong. Independent fixtures
with expected results remain useful against shared frontend mistakes; a full
second interpreter is not required before a prototype.

[inferred] **Deferred:** collector choice, unrestricted stored borrows, exact
backend selection, a general optimizer/proof pipeline, and universal runtime
or compilation ratios. These depend on measurements. **Next:** reconcile the
covering specs and perform the bounded pressure tests above; no second panel
pass was necessary because this review did not author a revised language.

## Review input

[observed] Exact shared prompt follows. The hashes below name the frozen input
files made available to every reviewer; each chose which supporting children
to inspect beyond the required reading. Review outputs were not input files.

```text
You are one independent reviewer on a directional panel for Fire. Do not spawn agents, clone anything, run remote commands, or edit files. Read only. Do not read other reviewers or previous review artifacts. Return your findings in your final response; the parent records them.

The user asks: review the entire Fire language plan after incorporating the novel ideas. Find anything wrong and ways to improve it for maximally friendly agentic authoring, maximum runtime performance, economical compilation (wall time, CPU, RAM and disk), and use cases spanning TypeScript applications through Rust systems work in exact2, snapback4, and expose.

This directory is a frozen snapshot of the current dirty working tree; review it, not HEAD or the live repo. All design is Draft, no Fire compiler exists. All proposed diagnostics and performance numbers must be distinguished from implementation evidence. Existing Rust/TS product metrics and standalone idea experiments are not Fire benchmarks. Humans review intent/tests/manifests, not Fire source; assess that constraint rather than silently reversing it.

Required reading: llp/0000.000-fire-goals.principles.md; llp/0001-fire-language-design.rfc.md; all four children 0001.002 through 0001.005; llp/0006.024-novel-ideas-triage.decision.md; llp/0006-novel-ideas.research.md; llp/0005-two-product-inventory-and-plan-assessment.research.md. Read relevant earlier schema/tuned-variant/Lean docs and novel-idea child RFCs as needed. expose/README.md and expose/Cargo.toml are direct frozen product context: a mobile OS, native system UI, Linux/DRM/input/FFI capabilities, Swift/Objective-C compatibility; it is broader than a browser application. Use your judgment to identify decisive workloads, not a new blanket demand to rewrite platform code.

Report only fundamental, directional, structural issues: a wrong approach, load-bearing unsound assumption, materially simpler design, or a constraint that defeats a stated goal. At most five findings, most serious first. For each identify concrete file/section evidence, explain why it is fundamental and the change/experiment you would choose. Look for interactions introduced by the recent integration. Do not mistake deliberately deferred research or already acknowledged limitations for a new defect. Distinguish demonstrated contradictions from empirical hypotheses; suggest falsifiable tests for the latter. Do not nitpick spelling, examples, or missing implementation details unless they reveal a load-bearing contradiction.

End with the direction you recommend, confidence 0-1, strengths to preserve, and one or two smallest decisive experiments. Do not accept the plan on behalf of the user.
```

[observed] SHA-256 per file, in the manifest's order. The aggregate is the
SHA-256 of this ordered pair list serialized as compact JSON.

```text
77c4ceffea980f5fb55a66de1c44077babedf9755ff5a0c407c0783ff6a298cf  llp/0000-fire.explainer.md
eeb9c210bfe77d7a520a69006bb84c8ceafe2f734fc9b3c2b91ac90bbd45d96e  llp/0000.000-fire-goals.principles.md
e5a514952e40f7f7acec63ec55d41d1bf0d33cd5eb735adc411e9f92780a7ff1  llp/0000.001-language-name.decision.md
a81f7248ad46d163b198991fe0e08721bd218bf889d5e1bf2817f5cc7edd3661  llp/0001-fire-language-design.rfc.md
d82e832ad28ab23b661c8d6390088eba9d9d056ed87e048aea5c3cb1f705bd91  llp/0001.000-types-as-schemas.rfc.md
d0c92ec8b12ff9f673e3d23f98692c5211cf34af437466fe9f7e2ad860477b6d  llp/0001.001-hand-tuned-variants.rfc.md
d97ddbcce5f34e2edc3cd87e95e620db042609979b5ea8a403b34c79c1b8da19  llp/0001.002-fire-language.spec.md
1b1b6c57c84c3190fc5b958b4557891d7c6587b96d2d884b9926e84ece7c3218  llp/0001.003-fire-toolchain.spec.md
5a810931591efdc5655797e7d95dd4c9e7de453389eac4398dd7cddf2f6285fe  llp/0001.004-fire-targets-interop-and-migration.spec.md
ae9c807c762e298c85f2948ebf1674528cf4d64a5176c2348ae4feb207e7dc01  llp/0001.005-generated-rust-shims.rfc.md
636ce1ad8eae01c5014f908ac11ab79c29dd50b33035fd478d0ac458821ec162  llp/0002-lean-verification.rfc.md
e1c84503dcee5adafe5a255598568ef660a05ff10b28b5582c5fa73f1f12465b  llp/0003-prior-art-lessons.research.md
6f2f223f4332ad046d09c7b872424ed65fdfc5ff0db3c2a8c893c6e253f38862  llp/0003.000-void-zero-rust-typescript-port.research.md
2baa28445e8f7afdda16f135c5888390aa67cd47ed598693c48abd74b653615d  llp/0003.001-bun-and-aot-typescript.research.md
28ed8b12d15b3a83b2e0693a55fb9bde0d7527c8d6c733edf368d675ebb19112  llp/0003.002-rust.research.md
98343d772025cc166ade0290b5186b1e9ba2c292788a3111a86bd9bed7e0e472  llp/0003.003-zig.research.md
930d1eecb563715eb76615db7b10394feb6b184582f9eeed1d13c738c795e39a  llp/0003.004-go.research.md
ac152194121035c178fd796d78c0318e65052615d0df3bba61defdc9737edc56  llp/0003.005-jai.research.md
70dab14357c7c8f7cabd604fee3fbbe400d2b713b62bbe1e327226a9e222609f  llp/0003.006-moonbit.research.md
3243e20dd6a351d481a6818bdfb077320ea225729abc17352b2205f48a3b94a9  llp/0003.007-odin.research.md
100c9efba5d56057bf59879048adc1e48446aa9c022bb813261f5db0b08dd619  llp/0003.008-cpp.research.md
502a9fd1f75a633c3f2e9a9eb545d6656a44f5570badf267097e80bf1c1bb567  llp/0003.009-d.research.md
b777afedda9c3c4a8f26cbc32a5af4ac41395a6f819a9bad0909d146eb0428b7  llp/0003.010-vercel-agent-first-language.research.md
ae67f10ca185e7d36103a60b759daa17a1e12af6c9e95fe3529818ad806bc690  llp/0003.011-tigerbeetle-tiger-style.research.md
0ade24c3afa198b3d7eac74851c863f4bdf990a04e08a211ca1f1796112ac37b  llp/0003.012-harmonic-aristotle.research.md
1580401a5f8090d9610a2b38c38773b1b501f099e17f0cba3e33aa4f7b1e21ab  llp/0003.013-mojo.research.md
05252fd8d27a2e9f72abedbe6a8e0292668aff7d88f2ebece08f44792e0356d5  llp/0003.014-swift.research.md
db70643b529df36e67aba4e454df4d2282981746e824be366bae949646bfa770  llp/0003.015-llvm-and-mlir.research.md
5adc3f13c7178cdf84afed0d2fd912ef0df9f5b9cda7722c81a01ae0cab0a5ec  llp/0003.016-exact2-contract.research.md
312c01b9c4ac6d7a88186c12f39ddfcf1353d7a784d0a45dfd287b1d8186cd45  llp/0003.017-snapback4-quarry.research.md
82674418d1d8a9938183fb4126e77b721b5a07ac388e8ed953eab266232207fc  llp/0003.018-erlang-beam-elixir.research.md
3216709f57a3bc963d518dcf014e1176f953053bbef2dbbf491111f5f98baa07  llp/0003.019-verification-and-effect-languages.research.md
b18c3752c18eb7e3232d9d0e83990435e04a572f63b572532799f8a0f8caa609  llp/0003.020-software-specific-silicon.research.md
49032d1cf86ef8b361eb67df4133e80c6bc295365033e2edca2f6233f721b275  llp/0003.021-quarry-types-and-generated-typescript.research.md
1c2d1b7c27ccfdc19801869c8ac892b8525876264fb6a23fd8c06c4611a13e06  llp/0004-holy-grails.research.md
92ba03badbfa00a384e4a42f9874545f2abc0c759d17477781d21f22698b896f  llp/0005-two-product-inventory-and-plan-assessment.research.md
f6912c7dacb845f15c05cec4d93c309823d211d400067e60900113fcb4779eaa  llp/0006-novel-ideas.research.md
ce34f11f818e05e52a35c9e0e5fa1a80debee55c0f8ab3970822192bc6a9879c  llp/0006.000-state-dependent-facts.rfc.md
995a4bbed0f862ad49b64e263c115d19a7f0226aa48793cf4780300025dae3bd  llp/0006.001-automatic-incremental-computation.rfc.md
c72c33397ddcb53e19d02a49e3c4a0c0dda9786373883a6299e9460439e9ed01  llp/0006.002-typed-implementation-tasks.rfc.md
dec0794886a311d330e64c94428a82499662179668170acce30d417df0e1950e  llp/0006.003-behavioral-change-contracts.rfc.md
84b9b55e963a5f89f403065d88d62c8d07ac0748436771ac7d8b118c9876c762  llp/0006.004-edit-aware-optimization.rfc.md
f84797216ee8cd430b2f8d38b5db31a803291a1eb080d85dcace05eeb0eed9c1  llp/0006.005-data-representation-search.rfc.md
99356910576c25b34bb5e82c557ce559b38628d4c1f0cc7777a8a5c3e75aef85  llp/0006.006-planned-remote-effects.rfc.md
90558e6a648395f72becb07f5de9bbc879899dc2b9f0bc0620f22bfb43d05204  llp/0006.007-effect-derived-adversarial-schedules.rfc.md
67c7a1905a99ca52f38899f847a40cc588af007595dc73da73262b26f8243eb2  llp/0006.008-trace-provenance-queries.rfc.md
45089bacbcfa55be18c806944e81b8de91872233df6c37cc98e4e1e7268ff28d  llp/0006.009-spec-strength-and-unobserved-surface.rfc.md
f932515aafad44267aa0bec871015dc642fb2abb056be1c5a73f24595e06bb36  llp/0006.010-shadow-oracles-and-the-evidence-ledger.rfc.md
1d7d4cb7e1cdca0728ed3073b473efefff5e24d8c7719434520a73ae6aaa6f18  llp/0006.011-derived-authority-manifests.rfc.md
6c9f0b0e8243d40f0c874ed7069ea66225c45c80e66e83346097eef23939defa  llp/0006.012-frozen-heap-snapshots.rfc.md
03ec5524b3d87a31d0b7ba082ea5c413a322702756a5c84bc0124d35f1b87138  llp/0006.013-evaluation-budgets-as-a-portable-contract.rfc.md
dcffa754fdec3bd8440a7392c7c854bc15c75db031cacd874f0c2de20fd73945  llp/0006.014-regenerate-dont-maintain.rfc.md
f48cdc7047dad13ccc818e23ba36cd7bbd898e3c30560967acf13e9e15ff64c2  llp/0006.015-latent-wins-in-the-existing-design.research.md
90494447e8f66d2d778a01d63a9afcc52dd40e618c2fd41509391444a7e3980b  llp/0006.016-crash-and-partition-schedules.rfc.md
8a85060f3c1bfe75a1ffb1cd178b05b11026df5fdb488d4f5cdf23488419096f  llp/0006.017-solved-storage.rfc.md
1b76e5e93c0dbc1a7f6dd861b25a607037280fe6630907e75f48d5ad73459f5d  llp/0006.018-production-replay-capsules.rfc.md
895e18acedb9d756f2f3064c705944e89bb60322ed76d8997816eb18afd93472  llp/0006.019-spec-addressed-body-store.rfc.md
a54d6430e387ff1ff172c8d203f24d449ebdf0f8b41a1eb78f32248f8c049156  llp/0006.020-cross-target-lockstep.rfc.md
0aac1f6ec204dd89908d21a37a002dcf942b604863550fad2e86d4d3a237bdbc  llp/0006.021-effect-transcripts.rfc.md
094858ea21d3ba267152ad8099be625df4146ea4e2569ce5d09918f2760bedcf  llp/0006.022-disjoint-cone-integration.rfc.md
8a8b680d8defb3c85ddb5fb9d13408898554388d4541bf1c48bf0aaf4e922823  llp/0006.023-derived-cost-shapes.rfc.md
4824a6d50dfd259e71d3b1cebd034d9b5766784c7abc25929feeaae6affb82ff  llp/0006.024-novel-ideas-triage.decision.md
3a93dda612ffdd41ca90981433702ab355ac56608a1f42418c129c59dfbae327  README.md
edb9cb731cb77dd9b5f869f8767b5b9ad346058a9082eac256aed9ff487a00e5  rules/RULES.md
c10c4a6c13823457f21a2d011f0950c9e4af22946bc4d6b7353990f17f9042b4  rules/NOT-DOING.md
d02b216d12077b8aad3fe96c9029af3d5658096b9cab5f16c57857d0df62a97c  expose/README.md
a3dcee0dc9e1e8d10ba897b2386258a1b4be82075d09463e8b8557861bef3b09  expose/Cargo.toml
```
