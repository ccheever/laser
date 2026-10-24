<a id="llp-0008-improvement-loop"></a>

# LLP 0008: The improvement loop

**Type:** RFC
**Status:** Draft
**Systems:** Language, Compiler, Pilot, Sunfish, Interop, Repository
**Author:** Claude (Fable 5.1); requested by ccheever
**Date:** 2026-10-23
**Revision:** Claude (Fable 5.1), 2026-10-23, after the first panel pass (two seats): change tasks on existing programs become the primary authoring signal; a fixed set of reference tasks separates comparative improvement from capability progress; measurement and build-out run on separate cadences; the oracle gains withheld fixtures and observed lifecycle behavior; a size vector joins the kept metrics; the stop conditions of LLP 0001.018 §1.2 become a required retrospective output; the first three rungs are the v0.1a plan. Second revision, same day, after the second pass (three seats): adoption is split from credit, with deterministic grounds for adoption and an expressiveness-symptom count as the kept metric for language changes; authoring ratios are measured in batches at retrospectives; the stop condition is restated on the attribution lines and its verdict goes to the panel; the cadence after rung 3 is event-driven, with probes before builds and full rungs only on events.
**Related:** LLP 0007, LLP 0001, LLP 0001.006, LLP 0001.008, LLP 0001.009, LLP 0001.012, LLP 0001.017, LLP 0001.018, LLP 0006.040, LLP 0003.016, LLP 0003.017
**Implementer:** Claude (Fable 5.1), orchestrating codex and claude lanes, starting 2026-10-23 after the second panel pass; under [RULES](../rules/RULES.md) the measuring script, the ladder directories, and the ledger become binding apparatus only as they land

## Summary

[confirmed] ccheever, 2026-10-23: asked for a plan, as an RFC, for "a loop
that will just keep working on laser and keep making it better until it's a
great language" for six programs: **exact2, snapback4, a SQLite-replacement
database, a game engine, the TigerBeetle database, and a high-performance AOT
TypeScript compiler**. The loop writes progressively more substantive
programs, runs them, keeps a diary of the authoring experience, measures
performance, lists everything that would make authoring better, faster,
cheaper, and higher quality and the system faster with more good properties,
takes the proposed changes to the panel, makes the ones it is happy with,
re-measures, commits and pushes or reverts, builds out planned features when
the next program needs them, picks models and effort levels per step, scores
the work against the same program in Rust, Zig, and TypeScript on ergonomics,
performance, authoring wall-clock, and token cost, and may revise this plan
as it goes.

[inferred] The loop is a program whose state is the repository. It runs two
cadences. A **rung** measures: a fresh author with only what a user has
writes a program, and then makes matched feature, bug-fix, and maintenance
changes to programs that already exist, in Laser and in the incumbent
languages, blind and in parallel from one spec, with a diary. A **build**
grows the implementation along the order [LLP 0001.018 §8](0001.018-laser-v0-implementation.spec.md#8-implementation-sequence)
already fixes, reordered by what the rungs' authors reached for and could not
have. The two never share a budget, so measurement is not what gets starved
when a feature takes a day. A small set of **reference tasks** is held fixed
across every toolchain revision; their ratios against the incumbents are the
score, and their deterministic metrics (runtime, size, and the count of
expressiveness symptoms in the Laser program) are the regression fence. A
change is adopted on one of five named grounds (§3.9), never on a noisy
ratio moving; the ratios are credit, measured in batches at retrospectives.
After the v0.1a rungs the cadence is event-driven: the known build queue
runs as consecutive builds, each preceded by a one-author probe, and a full
rung runs when a reference task newly runs natively, a directional change
has landed, or a retrospective is due.

[inferred] Seven things are fixed while the loop runs, and everything else
is revisable by the loop itself (§9): measurements are observed or absent,
never estimated; the Laser author never sees what a user would not have;
every defect becomes a fixture; no deterministic kept metric regresses
silently, and size and the expressiveness symptom count are kept metrics;
the stop conditions of [LLP 0001.018 §1.2](0001.018-laser-v0-implementation.spec.md#12-the-stop-condition-applied-where-it-can-fire),
restated for model authors (§9.6), are evaluated at every retrospective by
the panel and can end the loop; the repository
rules hold; and ccheever can veto any decision from the status log.

[observed] A two-seat panel ([GPT](reviews/0008-improvement-loop.astra.md),
[Claude](reviews/0008-improvement-loop.fable.md)) reviewed the first draft
blind; Grok and Muse could not sit (§11). Both seats found that the draft
measured fresh construction while the targets depend on changing existing
code, and that its cross-rung ratios could not attribute movement to any
language change. One seat each found the differential oracle too weak, the
rung budget mismatched with the cost of a language feature, the ladder in
conflict with confirmed sequencing decisions and lacking a stop condition,
and the change list an addition engine with no counterweight. This revision
adopts all of it; §11 records each disposition.

## 1. Motivation

[observed] After three build days Laser has a checker, Pilot, a first native
path for one program's subset, 566 workspace tests, and five examples, each
under 150 ms ([LLP 0007](0007-v0-implementation.plan.md#first-native-path--2026-10-22)).
The programs that exist were written by the agents who wrote the compiler,
with the whole corpus in context. Nothing yet measures what a user with the
README and the error messages experiences, nothing compares a Laser program
to the same program in the language it is meant to replace, and the
agent-loop comparison and behavioral review that [LLP 0001.018 §7.3–7.4](0001.018-laser-v0-implementation.spec.md#73-the-agent-loop-comparison)
make the end of v0.1a have not run.

[observed] [LLP 0001.017](0001.017-remaining-design-weaknesses.research.md)
ranks the open risks: ownership and generic composition, everyday data
APIs, ordinary runtime and compilation costs, failure containment, and the
unproven agent advantage. [LLP 0001.016](0001.016-prior-art-integration.rfc.md)
preserved a negative result on agent efficiency. [LLP 0006.040](0006.040-language-model-codesign.rfc.md)
proposes designing the language against models as well as people, and
warns that a model's familiarity with incumbents is a proxy that will be
optimized if it is measured. All three ask for the same instrument: real
programs, authored and then changed under realistic conditions, measured
against incumbents, repeatedly, with the familiarity gap separated from the
language.

[inferred] The milestone ladder of [LLP 0001 §8.2](0001-fire-language-design.rfc.md#82-milestones-and-falsifiers)
is a sequence of experiments and [LLP 0001.018 §8](0001.018-laser-v0-implementation.spec.md#8-implementation-sequence)
is their build order; this RFC is the engine that runs both and the
instrument that tells them apart. M1 is done for the slice; M2 and M3 are
partly started by the native path; the six targets are M3–M5 workloads.

## 2. The six targets and what each demands

[inferred] The targets are different shapes, which is the point: a language
tuned to one shape will show it on the others.

| Target | Shape | Covering design | What work toward it exercises |
|---|---|---|---|
| exact2 | Application: retained state, subscriptions, decode/validate contracts, a web and native host | [LLP 0003.016](0003.016-exact2-contract.research.md), [LLP 0001 §8.1](0001-fire-language-design.rfc.md#81-workload-inventory-and-replacement-boundary) | Objects and callbacks, async, JSON and schema codecs, the agent repair loop on application code |
| snapback4 | Application plus a typed query layer (Quarry) and generated TypeScript | [LLP 0003.017](0003.017-snapback4-quarry.research.md), [LLP 0003.021](0003.021-quarry-types-and-generated-typescript.research.md) | Generic data APIs, code generation, two hosts for one semantics |
| SQLite replacement | Systems: pages, B-trees, cursors, WAL, crash recovery, embedding | [LLP 0001.009](0001.009-sqlite-and-embedded-databases.rfc.md) | Disjoint access, fallible allocation, `bytes`, storage capabilities, native throughput |
| Game engine | Systems: ECS, fixed tick, deterministic math, scoped jobs, reload, GPU interface | [LLP 0001.006](0001.006-game-and-engine-workloads.rfc.md) | Aggregates and disjoint mutation, frame-boundary restrictions, FFI to a renderer |
| TigerBeetle | Systems: fixed memory, operating phases, buffer leases, explicit completions, simulation | [LLP 0001.008](0001.008-tigerbeetle-systems-fit.rfc.md), [LLP 0003.011](0003.011-tigerbeetle-tiger-style.research.md) | No allocation after startup, deterministic simulation of production code, binary contracts |
| AOT TypeScript compiler | Compiler: lexer, parser, checker, emitter, a guest heap, high throughput | [LLP 0001.012](0001.012-aot-typescript-runtime.rfc.md), [LLP 0003.001](0003.001-bun-and-aot-typescript.research.md) | Large sum types, pattern matching, arenas and interning, string handling at scale, compile speed of Laser itself |

[observed] Exposé stays in the goal set under
[NOT-DOING](../rules/NOT-DOING.md#scope-extension--expos%C3%A9-2026-10-20); the
systems work (fixed memory, leases, I/O boundaries) serves it without a rung
of its own. [inferred] This RFC adds no target and removes none.

[inferred] Laser's claimed advantages over the incumbents are checked
ownership and access, effect rows and capabilities, the retention oracle,
deterministic scheduling, and the query surface. Every one of them pays
when **changing, reviewing, and debugging stateful code**, not when typing a
first draft. A loop that measured only first drafts would measure the
incumbents' advantage, which is the size of their training corpora, and
would optimize Laser toward a language that surprises a Rust-trained model
least. The change tasks of §3.3 and the friction classification of §3.6
exist to keep the signal on the claim.

## 3. One rung

[inferred] A rung is the measuring unit of the loop. It has ten steps; the
orchestrator may merge or skip a step for a rung and must say so in the rung
record. **A rung's spec must be writable in the implemented subset.** When
an author reaches for a construct and gets `E_UNSUPPORTED`, that reach is
recorded as capability evidence and feeds the build queue (§4); it is not a
reason for the rung to build the feature. Rungs 0–3 ran in order. From the
rung 3 retrospective on, the loop runs **builds first**: a full rung runs
only when a matched program newly runs natively (the next one is the
parser-shaped module of Build 1), when a directional change has landed, or
when a retrospective is due; between those, the loop runs probes and
builds (§4), with one lane and one reviewer per bounded change.

### 3.1 Choose the program and the change set

Take the next program from the ladder (§5) whose spec the implemented subset
can carry. Write `SPEC.md`: the program's behavior, its public fixtures, its
performance workload, and the acceptance tests every arm must pass. The spec
names no language and is frozen before any arm starts; a change after that
restarts the arms.

Write `CHANGES.md` for the change tasks: three to five matched edits to be
made to **existing** programs, chosen from the reference set (§6.1) and the
previous rungs' polished Laser arms, each with an independently written
request and acceptance examples, as [LLP 0001.018 §7.3](0001.018-laser-v0-implementation.spec.md#73-the-agent-loop-comparison)
specifies: at least one feature, one bug fix, and one maintenance change
(a schema or interface evolution, a representation change, a dependency
update). One of the bug fixes is **seeded**: the orchestrator plants a
defect that preserves every public signature, so the author has to find it.

### 3.2 Author the construction arms, blind and in parallel

The **Laser arm** is authored by an agent with a fresh context, given only
what a user has: the README, the language guide and why pages `laser`
ships, `laser --help`, the examples, and the spec. It never sees `llp/`,
`crates/`, or this document. It is told to keep a diary (§7). Its model and
effort are recorded.

The **comparison arms** are authored by agents of the same model and effort
as the Laser arm, from the same spec, at the same time, blind to each other.
Rust is always written. Zig is written for systems-shaped programs
(database, TigerBeetle, engine); TypeScript under Bun for application- and
compiler-shaped ones. Comparison arms use the libraries and tooling an
engineer in that language would, including a language server, as
[LLP 0001 §8.3](0001-fire-language-design.rfc.md#83-evaluation-and-adoption-criteria)
requires of the controls; the comparison is meant to be fair to the
incumbent and hard on Laser.

Each arm stops at **green**: all public acceptance tests pass. Then one
bounded pass, same budget for every arm, to make it idiomatic and fast. The
two checkpoints are measured separately.

Construction is measured for its diary and its capability evidence. Its
authoring ratios are **descriptive**: they are reported, they are not the
score, and they never decide adoption (§6).

### 3.3 Author the change tasks, blind and in parallel

For each change in `CHANGES.md`, a fresh author per arm receives the
existing program, its tests, the request, and the acceptance examples, and
makes the change. The Laser arm's existing program is the polished Laser
version; the incumbent arm's is the incumbent version of the same program
(for reference tasks drawn from exact2 and snapback4, the real incumbent
module). Counted per change: completion, escaped defects against withheld
acceptance tests, repair turns attributed to the language, the surface, or
the tooling as [LLP 0001.018 §4.8](0001.018-laser-v0-implementation.spec.md#48-budgets-and-measurement)
names them, human help, wall time, and tokens.

Within a rung each change task is authored once per arm; that is a diary
and a defect-and-review sample, not an authoring measurement. Authoring
ratios are measured in **batches at retrospectives** (§9.5): the affected
reference change tasks are authored by several authors per arm, the trial
count sized from the spread the ledger has recorded so far, families rotated
within the batch, and the spread reported with the median. Before any
authoring ratio can adopt, revert, or stop anything, the loop runs one
**calibration**: one frozen change task, one model, an unchanged toolchain,
and enough trials to publish the noise band; until a later effect clears
that band, authoring evidence stays in the diary and the attribution
counts. When the affordable count cannot resolve the effect, the
retrospective says so instead of reporting a ratio.

For every change task, the orchestrator also assembles the behavioral
review packet of [LLP 0001.018 §7.4](0001.018-laser-v0-implementation.spec.md#74-the-behavioral-review-experiment)
and a reviewer who has not seen the source judges whether the change is
correct or seeded; detection rate and review effort are recorded.

### 3.4 Run, against the oracle

Correctness comes from the spec's contract, not from the arms agreeing.
Every arm runs: the public fixtures; the **withheld fixtures**, which no
author saw and which cover behavior the public set omits; property tests
and, where the program has lifecycle (retention, cancellation, allocation,
crash recovery), fault and crash schedules whose observations are part of
the acceptance relation; and, where an incumbent exists, the incumbent's own
tests through the shadow pipe. Differential comparison between arms runs as
well and is a defect finder: a disagreement is a defect in at least one arm
and the orchestrator finds which. A Laser defect the checker should have
caught becomes a negative conformance fixture; one the diagnostics made hard
to find becomes a diagnostics issue. Fixtures outlive the rung.

### 3.5 Measure

The ledger (§6.4) gets one line per measurement. Performance is measured on
**native** wherever the program lowers, interleaved with the comparison arms
on the same box in the same hour, medians of at least five runs, load
average recorded. Pilot is measured too and reported on its own line as the
interpreter's cost; a Pilot number is never compared with a compiled
incumbent as a claim about the design. Authoring metrics come from §3.2 and
§3.3. The size vector (§6.2) is measured on the toolchain commit. Ergonomics
is graded by a model family that authored none of the rung's arms (§6.3).

### 3.6 Classify friction and list the changes

The orchestrator reads every diary, every differential and withheld-fixture
defect, every diagnostic hit, the review results, and the measurements, and
classifies each friction entry before anything becomes a change candidate:

| Class | Symptom | May motivate |
|---|---|---|
| Unfamiliarity | A lookup; a one-round syntax or naming fix; a surprise the guide should have pre-empted | Documentation, the guide, a diagnostic's wording or fix hint. Never a language rule |
| Expressiveness | The stop-condition symptoms of [LLP 0001.018 §1.2](0001.018-laser-v0-implementation.spec.md#12-the-stop-condition-applied-where-it-can-fire): a workaround for a rule, a copy above the module's budget, index plumbing, a trusted adapter for an ordinary operation, pervasive `unsafe`; or an `E_UNSUPPORTED` reach | A language or library change, or an entry in the build queue |
| Tooling | Slow or wrong `laser` behavior; a diagnostic that lies; a missing query the author needed | A toolchain change |
| Pleasure | Something easier than in the incumbent arm | Nothing to change; recorded so it is kept |

A friction entry whose incumbent-arm author hit the same wall is weak
evidence about Laser. The change list, in `CHANGES.md` of the rung, has one
line per candidate with its class, its evidence, the metric it should move,
and **what it displaces or why growth is justified**. Candidates fall into
three bins.

| Bin | Examples | Who decides |
|---|---|---|
| Bug | Wrong behavior, a crash, a diagnostic that lies, a copy the profile shows is accidental | Fix in the rung; no panel |
| Bounded | A library function, a diagnostic, a formatter rule, a representation change behind the same semantics, a documentation gap, a reordering of the build queue | The orchestrator, above 80% confidence, logged as decided without asking |
| Directional | A new language rule, a change to a confirmed decision of [LLP 0001.018 §10](0001.018-laser-v0-implementation.spec.md#10-decisions-confirmed-by-ccheever), a new dependency, removing a feature, an item on the NOT-DOING list, a change to this loop's invariants | The panel (§3.7), then ccheever at the next digest; invariants and §10 decisions need ccheever |

### 3.7 Panel the directional changes

The directional bin goes to the panel as one packet, in the `panel` skill's
scope, at a retrospective or a matched native comparison, not per bounded
change. One pass; a second only if the first changed direction. The packet
and each seat's response are recorded under `llp/reviews/0008-rung-NN.*`,
never summarized into one. The panel does not see the other bins.

### 3.8 Make the bug and bounded changes

Bug and bounded changes land in the rung, following the `orchestrate`
skill: small chunks, blind code review sized by risk (one reviewer as the
baseline; two families for sema, ownership, access, or native lowering;
one for CLI and documentation at any size), three fix rounds then descope. Each change that implements a specified rule
carries an `@ref` to the section; when the code decides what the spec left
open, the spec is amended in the same change, as LLP 0007 did with P1–P38,
and the policy numbering continues from the last decision LLP 0007 records.
Directional changes that survive the panel and ccheever's veto window land
in the next build (§4), not in the rung.

### 3.9 Adopt, then credit

Adoption and credit are separate. The **reference tasks** (§6.1) and the
whole ladder so far are re-run on the changed toolchain. A change is
**adopted** when every existing test and fixture passes, the review
findings are dispositioned, no deterministic kept metric (runtime, build,
size, expressiveness symptoms) moved against Laser beyond its noise band,
and the change's own evidence is dispositioned on one of five grounds:

| Ground | Evidence that dispositions it |
|---|---|
| A correctness defect is fixed | Its fixture, previously failing, passes |
| A target capability lands | A reference task or ladder program, or a withheld fixture of one, newly passes, natively or at all |
| An expressiveness change | The symptom it removes (§6.1) is gone from the reference program it was counted on, and the count fell |
| A documentation or diagnostic change | The classified diary entries it answers, named; a later author's lookup or friction on the same point is the test |
| A matched comparison | A reference-task ratio moved beyond the recorded spread at a retrospective batch |

Runtime, build, size, and symptom metrics attribute cleanly, because the
program is unchanged or its migration is counted: when an adopted language
change forces the reference Laser programs to change, the migration is a
measured change task of its own (edits, wall-clock, tokens) and the
reference program's new text is frozen again. Authoring ratios do not
attribute per rung and never gate adoption; they are **credit**, measured
in batches at retrospectives (§3.3, §9.5), and that is where re-authoring
happens, off the rung's critical path.

Adopted changes merge to `main` and are pushed. A change that regresses a
deterministic kept metric is reverted, or accepted with the regression
named in the rung record and a reason; a silent acceptance is a process
defect.

### 3.10 Record and hand off

The rung record is a section of this document's status log (§10): the
program, the arms and their models, the ledger summary as a table, the
friction classification counts, defects found and where they went, the
change list and each item's disposition, the panel's report, the build
queue as reordered, what was decided without asking, open questions for
ccheever, and the next rung or build chosen with a reason. The
orchestrator's conversation ends. The next rung begins from the repository.

## 4. A build

[inferred] A build grows the implementation. Its order is
[LLP 0001.018 §8](0001.018-laser-v0-implementation.spec.md#8-implementation-sequence),
reordered by the **build queue**: the `E_UNSUPPORTED` reaches and
expressiveness-class friction the rungs recorded, weighted by how many
authors hit them and which target they block. A build is an `orchestrate`
program with its own budget and record; it runs between rungs, never inside
one. [confirmed] ccheever, 2026-10-23: the loop may "build out more of the
planned features" when the next programs need them; [inferred] planned means
specified in LLP 0001.002–0001.004 or 0001.018, and anything else is a
directional change (§3.6).

Every build is preceded by a **probe**: one fresh Laser author with a diary
writes a small program on the shape the build serves, with no incumbent
arms, no trials, and no grader. The probe costs one author and yields the
documentation and reach evidence a rung would, which is all a rung adds
while the queue is already known. From Build 2 on, every build step has a
**semantics lane** beside its implementation lane: a construct lands with
its case in the executable Lean semantics, its fixtures, and its
differential run under `laser verify`, or it is `E_UNSUPPORTED`; the
semantics may lag the language by at most one rung before features wait;
the differential run is asynchronous and attributed to the commit, never
on the 60-second gate ([LLP 0002.000 P2](0002.000-full-verification-and-cheap-proofs.rfc.md#p2-one-semantics-executable-and-no-construct-without-a-case)'s rule for this loop). A build ends
the way a rung does: the
reference tasks and the ladder re-run by the measuring script, which needs
no authoring; the size vector measured; no silent regression; the spec
amended alongside the code; pushed or reverted. A build's adoption ground
is capability (§3.9): the program or fixture it was meant to unblock
passes. Consecutive builds run until an event (§3) calls a full rung.

[inferred] The queue after rung 3: **Build 1** is Q2 (floats, `string.split`
and prefix tests, `list.last`/`pop`, `Number` and JSON `Value`, `env`,
`Dir` natively; landed), the parser-shaped module of LLP 0001.018 §7.1
authored (landed) and then built natively (step 3: the expression kinds,
`list.extend`/`join`, a pattern kind, indexed access through an object
handle), because that is the program the stop rule can read; **Build 2**
runs beside it: verification stage 0, the semantics slice and `laser
verify` (first slice landed); **Build 3** is Pilot's per-call cost, the
loop's measured bottleneck on deep recursion (a 2 KB, 1,000-deep probe
takes 2.7 minutes), with the T1 author's probe as acceptance; after it, generics, closures, async and the host
interface, `Caps` fakes in native tests, debug-line mapping, the prelude's
integer byte conversions (C5); then Sunfish caching and the evidence
record (v0.1b). Rung and probe evidence reorders this; it does not add to it
without passing through §3.6. Two ladder programs reach past the queue:
the bounded profile and fixed memory of rung 8 and the scoped jobs of rung
9 are deferred to v1 and M3 by [LLP 0001.018 §9](0001.018-laser-v0-implementation.spec.md#9-deferred-to-v1-with-return-conditions)
with return conditions, so the builds they need are **directional** under
§3.6 and go to the panel with the return conditions' evidence before they
are queued.

## 5. The ladder

[inferred] The ladder starts where [LLP 0001.018 §8](0001.018-laser-v0-implementation.spec.md#8-implementation-sequence)
step 8 and [§10](0001.018-laser-v0-implementation.spec.md#10-decisions-confirmed-by-ccheever)
item 6 already point: the application slice beside the Rust-shaped slice,
the agent-loop comparison, and the behavioral review, which is the end of
v0.1a. Rungs 0–2 are that plan with this loop's instruments attached. The
exploratory rungs from 3 on start only after the first retrospective (§9.5)
shows the diary signal is attributable and neither stop condition fired.
The loop reorders, splits, and adds exploratory rungs as the evidence says
and records every change to the ladder in the status log with the reason.
The ladder is an order, not a cadence: after rung 3 each program is written
as a full rung only when an event calls one (§3), and otherwise as the
probe before the build it needs (§4).

| Rung | Program and change set | Serves | Arms | Builds it may need first |
|---|---|---|---|---|
| 0 | Baseline: the five examples measured on Pilot and native; the measuring script; the key encoder re-authored by a fresh agent from the README alone; the language guide written from that author's lookups | All | Rust | None |
| 1 | The subscription slice as the application reference task: change tasks (feature, seeded bug, schema evolution) on `examples/subscription` and on its TypeScript incumbent (`snapback4/packages/snapback4/src/client.ts` in the snapback checkout beside this repository, and exact2's `apps/realworld/app.ts`) with inexpensive tooling improvements; the behavioral review on each change. This is [§7.3](0001.018-laser-v0-implementation.spec.md#73-the-agent-loop-comparison) and [§7.4](0001.018-laser-v0-implementation.spec.md#74-the-behavioral-review-experiment) on the first slice | exact2, snapback4 | TS | Possibly none; the slice runs today |
| 2 | The Rust-shaped parser slice: exact2's lexer, one parser production family, its AST with spans into a retained buffer, and the symbol table, with the Rust tests as fixtures, as [§7.1](0001.018-laser-v0-implementation.spec.md#71-the-slices) specifies; the first stop condition of §1.2 evaluated on it; change tasks against the Rust incumbent | AOT TS, exact2, database | Rust | Stored relationships, retained cursors, several simultaneous borrows; native records and enums |
| 3 | **Retrospective** (§9.5), then the exact2 data module and field-evolution change tasks on `examples/data_module` and `examples/field_evolution` against the incumbent seam | exact2 | TS | None expected |
| 4 | In-memory data structures from scratch: a B-tree with cursors, a sorted-run merge, an open-addressing hash table, an arena with reset | Database, TigerBeetle | Rust, Zig | Generics over element types; `inout` through containers natively |
| 5 | The application slice grown: optimistic retained state, a schema-checked decoder, a typed query layer shaped like Quarry, on Pilot and native | exact2, snapback4 | TS, Rust | Native objects and reference counting; async |
| 6 | **Retrospective**, then the page store with a write-ahead log and crash recovery, as [LLP 0001.009 §3](0001.009-sqlite-and-embedded-databases.rfc.md#3-first-experiment-and-acceptance-criteria) specifies, with crash schedules in the oracle | Database | Rust, Zig | Storage capabilities natively; fallible allocation |
| 7 | A TypeScript type-checker subset and emitter for a strict profile, over real files; Laser's own compile time on it | AOT TS | Rust, TS | Whatever rung 2 left unsupported, at scale |
| 8 | A deterministic state machine over fixed memory with a fault-injecting simulation harness, as [LLP 0001.008 §4](0001.008-tigerbeetle-systems-fit.rfc.md#4-evaluation-plan-and-falsifiers) asks | TigerBeetle | Rust, Zig | No allocation after startup; buffer leases; explicit completions |
| 9 | **Retrospective**, then a headless game simulation: ECS storage, a fixed tick, deterministic math, a scoped job system, a replay test | Game engine | Rust, Zig | Scoped jobs; later an FFI boundary to a renderer |
| 10 | A SQL front end and executor over rung 6's page store, against SQLite on the same queries | Database | Rust, Zig | The embedding boundary |
| 11+ | Ports of real modules from `exact2` and `snapback4` (checked out at `../exact2` and `../snapback/snapback4`), behind their existing tests, through the shadow pipe of decision 37 | exact2, snapback4 | The incumbent module | Interop and migration tooling: M4 |

[inferred] From rung 3 on, shapes alternate so no two consecutive rungs tune
the same part of the language, and every rung carries change tasks on the
reference set in addition to its construction. A rung is one program and
its change set, and should take between a few hours and a day of
wall-clock; a rung that cannot reach green in its budget is split, not
extended. A rung's "builds it may need first" column is a prediction; the
build queue decides.

## 6. Scoring

### 6.1 Reference tasks: the score

[inferred] The score is the ratio of Laser to the best incumbent arm on a
**fixed** set of programs and change tasks, measured on every toolchain
revision. The set starts as the four v0.1a slices of [LLP 0001.018 §7.1](0001.018-laser-v0-implementation.spec.md#71-the-slices)
(the subscription client, the key encoder, the exact2 data module, the
Rust-shaped parser slice) with the change tasks rungs 1–3 define for them,
and gains at most one program per retrospective, chosen for a shape the set
lacks. A reference task's spec, fixtures, change requests, and incumbent
arms are frozen when it enters the set; the incumbent arms are measured
once per toolchain of theirs, not per rung. The reference set is the
controlled comparison and the regression fence; adoption is by the grounds
of §3.9, and a reference plateau alone never forces a process change (§9.5).

[inferred] The deterministic signal for language and library changes is
the **expressiveness symptom count** on each reference Laser program: the
symptoms [LLP 0001.018 §1.2](0001.018-laser-v0-implementation.spec.md#12-the-stop-condition-applied-where-it-can-fire)
and [§7.0](0001.018-laser-v0-implementation.spec.md#70-the-stored-borrow-classification)
name, counted by reading the program and through the `storage` and
`access` queries that exist today: copies above the module's budget, index
plumbing where a reference would do, a workaround for a rule, a trusted
adapter for an ordinary operation, and `unsafe`. Each symptom is recorded
with its location and its class. Two classes need a denominator the corpus
has not produced: "copy above budget" needs the per-module copy budget of
§7.0, and "index plumbing" must not count a designed stored view
(`E_VIEW_STORED`) as a symptom. The stored-borrow classification and copy
budget are therefore a deliverable of rung 1 for each reference module,
and until a module has them those two classes are recorded as candidates,
not counted. The count moves only when the language or library changes,
which is why it is the adoption test for expressiveness changes and a kept
metric with a target of zero.

[inferred] The exploratory rungs produce two other things, kept apart from
the score: **capability evidence**, the list of target behaviors that newly
run in Laser with their fixtures, which is how progress toward the six
targets is reported; and **descriptive ratios** for the new program, which
say how the current toolchain fares on a new shape and are not comparable
across rungs, because the program, the author, and the toolchain all moved.

### 6.2 Kept metrics

| Dimension | Metrics | Direction |
|---|---|---|
| Runtime performance | wall, CPU, peak RSS on the spec's workload, native; Pilot on its own line | Ratio to the best incumbent → 1.0 |
| Build | compile time cold and warm; binary size | Ratio → 1.0 |
| Expressiveness | symptom count per reference program, by class and location | Zero; the adoption test for language and library changes |
| Change tasks | completion; escaped defects against withheld tests; repair turns by attribution line; behavioral-review detection rate and effort; wall-clock; tokens and dollars, the last two in retrospective batches | Deterministic rows: fewer and higher; ratios: credit, → below 1.0 |
| Construction | wall-clock to green and to done; rounds; tokens and dollars | Descriptive only |
| Quality | withheld-fixture and differential defects per arm; defects the checker caught before run; defects found only by review | Fewer, and more caught statically |
| Size | prelude items, diagnostic codes, grammar productions, spec words of LLP 0001.002–0001.004 and 0001.018, compiler lines | No growth without a named displacement or a recorded justification; never a silent regression |
| Ergonomics | the rubric of §6.3 | Advisory |
| Verification | proved claims per reference task; median tokens per proved obligation; trusted lines per build ([LLP 0002.000 P7](0002.000-full-verification-and-cheap-proofs.rfc.md#p7-on-by-default-graded-and-printed)); unmeasured until its stage 2 | More proved, fewer tokens, fewer trusted lines |

Changes smaller than a metric's measured run-to-run spread are noise and
count neither way. The size vector exists because every friction entry
otherwise maps to an addition, the rules say delete rather than deprecate,
and [LLP 0001.017 §6](0001.017-remaining-design-weaknesses.research.md) warns
that machinery raises context and repair cost. Each retrospective carries a
**removal packet**: queries no repair used, library functions no author
reached for, diagnostics that never fired, and rules no fixture exercises.

### 6.3 Ergonomics rubric

A grader from a family that authored no arm of the rung reads every arm's
code, spec, and diary and scores each arm 1–5 on: fit of the language to the
problem; confidence the code is correct from reading it; clarity and
actionability of the diagnostics the diary quotes; sufficiency of the
standard library; and speed of the edit-check-run loop as the diary records
it, with one paragraph per score. Grades are opinions, marked [inferred] in
the ledger, advisory, and read against the facts.

### 6.4 The ledger and honest cost accounting

Each rung directory holds `measures.jsonl`, one JSON object per
measurement, appended by the measuring script and never edited by hand:
rung, arm, language, toolchain commit, target and emitter, task (construct
or the change id), trial, metric, value, unit, command, machine, load
average, timestamp. `scripts/ladder.mjs` reads every ledger and prints the
reference-task ratios over toolchain revisions, the capability evidence,
the size vector, and the descriptive table per rung. Retired metrics stay
in the ledger and are reported as retired.

Tokens come from the CLIs' own machine-readable output (`codex exec --json`,
`claude -p --output-format stream-json`, `grok --output-format json`,
`muse exec --json`). Dollars are tokens times a pricing table in the script,
each price [observed] from the provider's page with the date read. A run
whose usage the CLI did not report is **unmeasured**, never estimated.
Authoring cost excludes the orchestrator, grader, panel, and builds, which
are reported separately as the loop's overhead per rung and per build.

[observed] The development machine ran at a load average between 35 and 96
during LLP 0007's measurements and 74 while this document was written.
[inferred] Absolute times on it mean little; interleaving, medians, recorded
load, and ratios cancel most of the shared load, and any claim resting on an
absolute number needs a quiet machine and says so.

## 7. The diary

[inferred] The diary is the loop's qualitative instrument, so its form is
fixed enough to compare across rungs and languages. Each author appends to
`DIARY.md` as it works, never after the fact, with timestamps. Entries are:
**friction** (what I tried, what happened, what I expected, what I did
instead, how long it cost; every diagnostic hit, quoted), **lookup** (what
I had to find out, where I looked, whether I found it), **surprise**,
**pleasure** (what was easier than expected; the loop needs to know what to
keep), and **checkpoint** (green or done, with the command). The
orchestrator classifies entries by §3.6; authors are not asked to propose
language changes and are not told what the loop does with the diary. A
Laser friction entry is read beside the incumbent author's diary for the
same task.

## 8. Models and effort

[inferred] Defaults, revisable by the loop and recorded per rung:

| Step | Default | Why |
|---|---|---|
| Spec, change requests, withheld fixtures | Fable, high | Needs the corpus and the ladder's intent; the withheld set is the orchestrator's secret |
| Construction authors | One family per rung, rotating among Sol, Fable, Grok, and Muse; all arms at the same effort (high) | Fairness across arms; rotation across rungs so no family's prior is the fixed point |
| Change-task authors | One per arm in a rung; several per arm in a retrospective batch, the count sized from the recorded spread, families rotated within the batch | The spread is the measurement; rotation estimates the family effect instead of confounding it with the rung |
| Probe author | One fresh author, rotating family, high | Documentation and reach evidence before a build |
| Behavioral reviewer | A family that authored no arm, high | Reviews without source |
| Friction classification and change list | Fable, xhigh | Reads everything; the most consequential synthesis |
| Panel | Per the `panel` skill | Direction only |
| Implementation lanes (builds and bounded changes) | Sol, high or xhigh per chunk | Per the `orchestrate` skill |
| Code review | Grok 4.7 and Sol xhigh, blind | Two families |
| Grader | A family that authored no arm, high | Not grading its own work |
| Measurement | Scripts, no model | Numbers come from runs |
| Orchestrator | Fable, high; xhigh at decision steps | Judgment, not throughput |

A seat that cannot sit (as Grok and Muse could not for this document's
panel) is recorded as absent; the loop never substitutes a second seat of a
family already present and calls it a panel.

## 9. The loop may revise itself

[confirmed] ccheever, 2026-10-23: the agent may revise the plan as it goes,
"so we're not stuck on it if a different process could help us make better
progress faster."

[inferred] Revision rules:

1. Anything in §3–§8 may change. The change is recorded in the status log
   as **process change** with the rung evidence that motivated it, and this
   document's body is edited to match, so the document always describes the
   loop as it runs.
2. A directional process change, meaning one that changes what the loop
   optimizes for, removes a kept metric, or changes the reference set other
   than by the one-per-retrospective rule, goes to the panel with that
   rung's directional changes.
3. The **invariants** do not change without ccheever: measurements are
   observed or absent; the Laser author is fresh and sees only what a user
   sees; every withheld-fixture or differential defect becomes a fixture;
   no deterministic kept metric regresses silently, and size and the
   symptom count are kept metrics; the stop verdict of §9.6 is evaluated
   at every retrospective and decided by the panel, not the orchestrator; the rules in
   `rules/` hold, including the 60-second gate and three fix rounds; and
   every decision made without asking is in the status log where ccheever
   can veto it.
4. A dropped metric's history stays in the ledger as retired.
5. Every third rung is a **retrospective** before the next program is
   chosen. It runs the authoring batches of §3.3 on the affected reference
   change tasks and must answer, in the status log: did the deterministic
   metrics and the symptom counts move, and did the changes the loop
   predicted would move them do so; did the authoring ratios move beyond
   the recorded spread, or could the affordable trials not resolve it; is
   the friction signal attributable (do re-authored tasks move when the
   language changes and hold still when it does not); is the ladder still
   pointed at the six targets; is the loop's overhead per rung and per
   build acceptable; what the removal packet deletes; and the **stop
   verdict** below. A retrospective that finds no deterministic metric,
   symptom count, or capability moved in three rungs changes the process,
   not the effort; a reference ratio plateau alone is not that finding.

6. The stop verdict restates the two conditions of
   [LLP 0001.018 §1.2](0001.018-laser-v0-implementation.spec.md#12-the-stop-condition-applied-where-it-can-fire)
   for a loop whose authors are models with no Laser in their training
   data, so that it fires on the design and not on the familiarity gap.
   First condition, unchanged: the Rust-shaped slice needs pervasive
   `unsafe`, index plumbing, over-budget copies, or trusted adapters, which
   sends the memory model back to design before any further build. Second
   condition, restated on the attribution lines of
   [§4.8](0001.018-laser-v0-implementation.spec.md#48-budgets-and-measurement):
   repair turns attributed to prior clash and lookup (familiarity) and to
   tooling are set aside, each reported as its own share with its own
   falling-trend requirement, and the language line and the outcomes are
   compared with the incumbent control arms, which have the inexpensive
   tooling [LLP 0001 §8.3](0001-fire-language-design.rfc.md#83-evaluation-and-adoption-criteria)
   requires: completion, escaped defects against withheld fixtures, and
   behavioral-review detection rate measured on both arms, which is where
   checked ownership, effects, and the retention oracle should show. Until
   the toolchain attributes repair turns, the diaries' tags stand in. "Ceiling advantage" is
   replaced by the §8.3 criterion: the Rust-shaped slice runs natively
   within its copy budget and the product budget without `unsafe` or a
   trusted adapter. The comparison is made only on **matched programs**:
   both arms written to one frozen spec, or both the real module behind the
   same tests, never a teaching example against a production module; and
   only once the Rust-shaped slice runs natively, since before that the
   second clause would be read off Pilot. If both hold against Laser,
   improving the incumbents is the better investment and that is the
   recommendation. The verdict is
   **deferred**, pre-registered, when more than half of Laser's repair
   turns fall on the familiarity lines, because the comparison is then
   measuring the surface; that share is itself a stop condition: it must
   fall across retrospectives as the guide and examples grow, and if it
   does not, the surface is the problem and the verdict is to fix or stop.
   The orchestrator does not decide the verdict; the numbers go to the
   panel with that retrospective's packet, and the panel's answer and the
   orchestrator's recommendation go to ccheever together.
   Third line, added by retrospective 2 (2026-10-23) because neither
   condition could read a runtime gap while four of the six targets are
   runtime products, and sharpened by retrospective 3 (2026-10-24): CPU and
   peak RSS against the best incumbent arm on the rung's benchmark, each
   against a budget written before the run (one does not compensate for the
   other), after at most one compiler build per rung, each with
   its own budget and falling-trend requirement across rungs, memory on the
   tighter budget. A residual that one matched performance change task
   (fresh author per arm, output unchanged, friction tags kept) closes
   without a language-tagged friction is bounded; one the author cannot
   reach, or reaches only through tagged frictions, is directional.

## 10. Status log

[confirmed] ccheever, 2026-10-23: this document is **exempt from the
design-document freeze** of LLP 0001.018 §10 ("yes exempt"); the loop is to
**start and run every rung it can reach** ("do all the rungs you can"),
after one more panel pass on the revised RFC with changes at the
orchestrator's discretion; and the open questions of §12 on Zig, budgets,
rung order, and author-family inclusion are delegated to the orchestrator
("pick whatever you think").

[inferred] Decisions taken under that delegation, each reversible: Zig is
installed for the systems arms; a rung's budget is six hours of wall-clock
or 150 dollars of measured authoring and review tokens, whichever first,
and a build's is one day or 400 dollars, with overruns split rather than
extended (the second pass noted a rung with per-rung trials would not fit
that budget; with trials moved to retrospective batches and probes between
builds, a rung is one author per arm per task and fits); rungs run in ladder order with rung 11 not pulled forward until
rung 5 has shown native objects on the application slice; the compiler's
main author family (Claude) may sit as a construction author only when the
rung's spec touches nothing that family built in the preceding build, and
is always eligible for change tasks, where familiarity with the compiler's
internals does not help an author who sees only the program.

[observed] The second panel pass is recorded in §11. Rung records follow,
newest last.

[confirmed] ccheever, 2026-10-23 (after rung 3): "Goal set: get laser to be
a better language than rust for building exact2 and snapback4 and a sqlite
alternative and an AOT typescript runtime and a tigerbeetle-like
transaction database and a high performance game engine." [inferred] This
sharpens the loop's success criterion from parity to advantage: on the
matched native comparisons the stop rule reads, Laser must come out ahead of
the fresh Rust arm on the kept metrics (change-task completion and escaped
defects, authoring cost within the calibration band, runtime and build at or
below the Rust arm's, fewer expressiveness symptoms), not merely equal to it;
construction speed from scratch is not the criterion, maintenance and
correctness of stateful, performance-sensitive code is. The retrospective's
Build 1 is unchanged by this: the parser-shaped module natively under the
incumbent's tests is the first comparison that can show an advantage.

[confirmed] ccheever, 2026-10-23 (after rung 3): "Make decisions without
me. If you're not 80+% sure about a decision, ask the panel. I pre-approve
rm -rf $whatever type stuff, etc. Don't get blocked on me." [inferred] The
loop's operating rule from here: the orchestrator decides and logs; the
panel is the escalation for any decision under 80% confidence; removals of
the loop's own files and worktrees need no confirmation; nothing waits on
ccheever, and the digest in this log is the veto channel.

### Rung 0 — 2026-10-23, baseline and the key encoder

[observed] **Program.** The order-preserving key encoder of LLP 0001.002
§17.2, re-specified language-neutrally in `ladder/00-baseline/SPEC.md` with
fifteen worked byte vectors, eight malformed inputs, a fixed public API per
language, and a benchmark (24,000 values round-tripped, total bytes
printed). Three withheld tests (empty input and tuples; order across types
and extremes; eight further malformed inputs) were held back from both
authors. No change tasks: rung 0 is construction and baseline only.

[observed] **Arms.** Both by codex `gpt-6.1-sol` at high effort, blind, in
parallel, in sandboxes outside the repository. The Laser author had the
README, the four other examples, `std/prelude.lsr`, the release `laser`
binary, and the spec; no guide existed. The Rust author had the spec and
cargo. Both reached green and done; both passed every withheld test on
every executor (Laser: Pilot, C, Rust emit). The grader was `grok-4.7`
(high), a family that authored no arm.

| Metric | Laser | Rust | Ratio |
|---|---|---|---|
| Wall-clock to green | 214 s | 43 s | 5.0 |
| Author process lifetime | 289 s | 140 s | 2.1 |
| Input tokens (of which cached) | 1,240,350 (1,183,232) | 184,719 (164,480) | 6.7 |
| Output tokens | 8,156 | 5,492 | 1.5 |
| Distinct diagnostics hit | 11 | 0 | — |
| Withheld defects | 0 | 0 | — |
| Benchmark wall, native C / Rust emit | 67 / 51 ms | 39 ms | 1.7 / 1.3 |
| Benchmark wall, Pilot | 13,234 ms | — | interpreter line |
| Cold compile, C / Rust emit | 1,576 / 2,965 ms | 2,975 ms | 0.5 / 1.0 |
| Binary, C / Rust emit | 37,864 / 486,856 B | 450,864 B | 0.08 / 1.08 |
| Grades: fit, correctness, diagnostics, library, loop | 3, 4, 4, 3, 4 | 5, 5, —, 5, 5 | advisory |

All construction ratios are descriptive (§3.2); the load average was
130–220 throughout, so the wall-clock numbers carry the spread recorded in
the ledger. Size vector at the rung's toolchain: 62,827 compiler lines, 78
diagnostic codes, 80 prelude items, 120 AST variants, 48,936 spec words.
Baseline of the five examples (Pilot `test` wall, medians): 64–392 ms.

[observed] **Friction, classified** (`ladder/00-baseline/CHANGES.md`): eight
entries. Two tooling bugs (B1: the checker accepted `n >> 56 & 255` on an
`i64` and Pilot trapped `E_TYPE_MISMATCH`; B2: `laser fmt` deleted every
`//` comment), six `E_UNSUPPORTED` reaches on the native target (library
functions), two tooling frictions in `laser build` (lowered test-only code;
wrote to a temporary directory), two unfamiliarity entries that became
guide sections (`as` versus `try_from`; `match` arms take expressions), one
author error with a diagnostic cascade. The grader added two library and
diagnostics gaps (no integer byte conversions; the runtime type trap names
no types). Neither arm's author hit any wall the other did.

[observed] **Changes and dispositions.**

| Id | Bin | Disposition |
|---|---|---|
| B1 | Bug | Landed: Pilot keeps sema's operand types and shifts by the left operand's width; native runtimes take a wide count and check it before narrowing; a C left shift of a negative value became a multiply. Two review rounds (Grok clean; Sol found the native count width, then the C undefined behavior). Fixtures: `tests/conformance/numeric/shift_operands`, `tests/native/shift_operands` |
| B2 | Bug | Landed after a change of approach: three review rounds of placement fixes kept surfacing new classes, two of which altered program text (a comment pulled into a template string, an operator pushed to the next line), so the fourth round replaced the placement rules with two trivial placements plus hoisting before the enclosing statement or item, per-item and per-member alignment under a budget, and tested invariants (comment multiplicity, idempotence, unchanged canonical tree). Generic lists, effect rows, `} else`, parameter attributes, projection selections, and paired bindings now hoist their comments; accepted as degradation, not defect. 2,000 one-line functions: 3.6 s and 904 MB before the fix, 0.07 s and 13 MB after; 20,000 paired bindings: 0.2 s and 43 MB. The final review pair (Sol; Grok stalled and was stopped) found a file's leading `//!` directives moving below the generated id, fixed by the orchestrator (own-line comments go above an item's attribute lines), and two placement and performance items deferred as issues (`issues/20261023-formatter-*`) |
| C1, C2 | Bounded | Landed: `laser build` lowers only what `main` reaches through sema's call graph (tests stay checked, not lowered); the default output is `<package>/target/native/`, resolved to the enclosing package root from a file or subdirectory argument, and the path is the report's last line. Reviews: Sol found the file-argument root; Grok found the directory-argument root and the substring match (fixed) and raised three reachability cases through trait bounds, default methods, and `::<T>`, none of which the v0 checker accepts, so they do not hold in v0 and are recorded for the generics build |
| C3 | Bounded | Landed: `docs/laser-guide.md`, linked from the README, written from L1, L2, F1, F8 |
| C4 | Candidate | Not acted on: one occurrence |
| C5, C6 | Bounded | Queued for rung 1: integer byte conversions in the prelude; typed runtime numeric trap |
| C7 | Bounded | Queued for rung 1, found while repointing a test: the native `E_UNSUPPORTED` for a closure prints the type's Rust `Debug` form (`Fn { is_async: false, … }`) instead of Laser syntax |
| Q1 | Build | Landed: `list.slice` and the integer `try_from` conversions lower on both emitters. The receiver materialization this needed went three review rounds plus two orchestrator fixes under the rule that a native program yields Pilot's verdict or is refused on both emitters: copyable arguments and left comparison operands are snapshotted when a later operand has statements; writes are checked before and after their right-hand side; receivers across object handles, list elements whose sibling is mutated in an argument, and handle-rebinding right-hand sides are refused. Five lockstep fixtures record verdicts and refusals; one over-refusal is deferred as an issue. Four of the six functions were already lowered by the concurrent session's commits on `main` (objects as reference-counted cells; view copies), merged into the loop branch during the rung |

Directional changes: none; the panel was not convened for the rung.
Adoption grounds (§3.9): B1, B2 by fixture; C1, C2 by the diary entries
they answer; Q1 by capability (the author's probe program builds natively).
Regression fence, same programs on the merged toolchain (medians; the
load average fell from 130–220 to about 60 during the re-run, so the
wall-clock drops are mostly the machine): key encoder benchmark 67 → 38 ms
(C), 51 → 41 ms (Rust emit), Pilot 13.2 → 9.9 s; cold compile 1,576 → 906 ms
(C), 2,965 → 1,694 ms (Rust emit); binaries 37,864 → 37,896 B (C), unchanged
(Rust emit); the five examples' Pilot `test` wall 64–392 → 66–168 ms; the
author's eight tests and the three withheld tests pass on Pilot, C, and
Rust emit. No deterministic metric moved against Laser. Size vector: 62,827
→ 65,721 compiler lines (+2,894: comment trivia and its tests, reachability,
the two lowerings, the shift and recheck paths, each displacing a defect
rather than apparatus), 48,936 → 49,093 spec words (+157: the comment rule
in LLP 0001.002), diagnostic codes 78, prelude items 80, AST variants 120,
all unchanged. Adopted; merged to `main` and pushed.

[observed] **Process notes.** Lanes in codex's sandbox cannot write a linked
worktree's git index, so the orchestrator commits for every lane (recorded
in each prompt from round 2 on). The first review of the shift lane was
given a wrong diff base (the loop branch had advanced), which produced five
spurious findings; the review script now diffs from the merge base. Two
Grok reviewers given a 40 KB packet in `dontAsk` mode spent 25–40 minutes
retrying denied tool calls; they were stopped by recorded PID and re-run
with an explicit no-tools line. Rung overhead: four lanes over eleven rounds plus
two orchestrator fixes, ten blind review runs (two stalled and were
stopped), one grader run, and two panel passes on the RFC, between 09:15
and 13:15 UTC on 2026-10-23; the authoring arms themselves cost 1.43 M input
and 13.6 K output tokens and five minutes of wall-clock, so the loop's own
overhead exceeded the measured work by well over an order of magnitude,
which the first retrospective must weigh (§9.5).

[inferred] **Decided without asking.** Rung 0's construction used the
compiler's main author family's competitor (GPT) for both arms, and the
grader was Grok, so no Claude model authored or graded; Zig was installed
but no Zig arm was written (the key encoder is not a systems-shaped
program under §3.2's rule). The loop merged `main` mid-rung to avoid
building what the concurrent session had just built; the merge is recorded
in Q1.

[inferred] **Next.** Rung 1: the subscription slice as the first reference
task, with change tasks against a matched TypeScript arm written from one
frozen spec (not the production snapback4 module, per §9.6), the §7.3
comparison and the §7.4 behavioral review; the stored-borrow
classification and copy budget for the reference modules (§6.1). The
build queue after this rung: native objects are on `main`; next are
generics, closures, async and the host interface, `Caps` fakes natively,
then C5.


### Rung 1 — 2026-10-23, the subscription slice as the first reference task

[observed] **Program and spec.** The live subscription client of LLP 0001.002
§17.1, specified language-neutrally in `ladder/01-subscription/SPEC.md`
(protocol, lifecycle, write outcomes, the fake harness, fifteen public
fixture schedules), with the existing `examples/subscription` frozen as the
Laser reference program and a TypeScript arm constructed from the spec by a
fresh author so the two arms are matched (§9.6). Ten withheld schedules.

[observed] **Change tasks.** Three matched changes applied to each arm by
fresh authors (`claude-opus-5-5`, high, one per arm per task; rung 1
rotated the author family to Claude): T1 a feature (`observe_once`), T2 a
seeded bug (the duplicate-`seq` comparison planted in each base; the public
tests still passed with the plant), T3 a schema evolution (optional row
versions). Each task had withheld acceptance tests.

| Task | Metric | Laser | TypeScript | Ratio |
|---|---|---|---|---|
| T1 | wall s / cost $ / output tokens | 98 / 0.58 / 8,176 | 101 / 0.56 / 8,123 | 0.97 / 1.03 / 1.01 |
| T2 | wall s / cost $ / output tokens | 96 / 0.52 / 6,930 | 99 / 0.47 / 5,669 | 0.97 / 1.11 / 1.22 |
| T3 | wall s / cost $ / output tokens | 221 / 1.26 / 18,244 | 152 / 0.65 / 10,530 | 1.45 / 1.93 / 1.73 |
| T1–T3 | withheld defects | 0, 0, 0 | 0, 0, 1 | — |
| TS construction | to green / done; cost; withheld | 312 / 359 s; $1.40; 0 of 8 | descriptive |
| Behavioral review | 4 changes, one seeded-wrong control, no source | 4 of 4 correct; 74 s | — |

Single trials: descriptive, not credit (§3.3; the calibration run has not
happened). Both arms found the planted T2 defect from the bug report alone
in about ninety seconds. The T3 gap is two frictions the Laser author paid
for and the TypeScript author did not: adding a field broke five record
literals (no field defaults), and the delivered `Frozen<List<Row>>` could
not be iterated or read without a whole-list copy. The TypeScript T3
accepted a doubled separator the Laser T3 rejected (its withheld defect).

[observed] **Classification.** `CLASSIFICATION.md` (a reader agent):
provisional copy budgets per reference module and ten expressiveness
symptoms (subscription 5, each key encoder 1, data module 3), with the
budget-dependent classes marked provisional until the budgets are ratified
and eleven open questions.

[observed] **Friction and changes** (`CHANGES.md`): twelve entries; three
tooling (JSON-by-default output of 95 KB, `fmt --help`, `fmt`'s
"formatting differs" after rewriting), one diagnostics cascade (second
occurrence), one closure effect-row diagnostic, the `Frozen` list access
(expressiveness: workaround plus copy), the field-addition cost
(expressiveness: a rule consequence), two unfamiliarity entries for the
guide, and two spec notes. Changes: C8–C12 and C4 bounded, dispatched to two
lanes in the rung (`lane-cli`: C8, C9, C10, C4, C12; `lane-frozen`: C11);
C13 (field defaults or an additive form) is a directional candidate held for
the rung 3 retrospective; C14 is a process change: diaries tag frictions
with the §4.8 attribution line from rung 2 on.

[observed] **Lane dispositions.** `lane-cli` (Sol, one round plus a review
round and an orchestrator fix): C8 prints the human report on a terminal
and JSON lines on a pipe, with a summary line on stderr in JSON mode (`run`
keeps its explicit `--json`, a compatibility choice the reviewers noted);
C9 per-command help; C10 honest `fmt` wording; C4 same-file cascade
suppression with a count note; C12 the effect-row diagnostic, whose
suggestion the reviewers (Sol and Grok, agreeing) found could not
type-check for an extra effect, fixed in round 2 to compute the difference
both ways and offer an annotation only when it resolves the call. Grok's
second finding, that the probe erases a resolved authority mismatch in the
hint's wording, is real and is deferred as an issue after the orchestrator's
direct comparison broke the plain case (`issues/20261023-effect-row-hint-*`).
`lane-frozen` (Sol, two rounds): `for` over a frozen list iterates by
reference; `Frozen`'s own methods win on a name collision, a precedence
LLP 0001.002 §5 left unspecified and now records; a user method on a nested
Frozen payload was misdispatched by Pilot (Sol's review; reproduced) and is
fixed by recording the unwrap depth in the method resolution; the Grok
reviewer of this lane stalled and was stopped. Both landed on `rung-01`.
Regression fence on the merged toolchain (load average about 250): the
key encoder's eight tests and three withheld tests pass on Pilot, C, and
Rust emit; its benchmark 38 → 50 ms (C), 41 → 60 ms (Rust emit), cold
compile 906 → 1,605 and 1,694 → 2,830 ms, all within the spread the load
produces, binaries unchanged; the five examples' Pilot `test` wall 43–527
ms (the subscription's 527 against 168 under a quarter of the load; a
re-run under lower load is owed); the subscription reference's fifteen
tests and the lexer's twenty-eight pass. Size vector: compiler lines
65,721 → 66,406 (+685: the five CLI changes, the Frozen resolution and
depth, the native shape refusals), prelude items 80 → 81 (frozen
iteration), spec words 49,093 → 49,296 (+203: the Frozen precedence rule
and the toolchain's output modes), diagnostic codes 78 and AST variants
120 unchanged. No deterministic metric moved against Laser beyond noise.
Adopted; merged to `main` and pushed with rung 2.

[inferred] One follow-up the measurement exposed: an agent author who
captures stdout through a pipe still receives the full JSON stream after
C8, because the terminal default serves people, not the loop's authors (a
first reading that records were also mirrored to stderr was a shell
artifact, corrected in the rung 3 record). Whether the
tools' default output should be the human summary for everyone, with JSON
on request, contradicts LLP 0001.003's JSON-lines default and goes to the
retrospective as a directional candidate (C17).

[inferred] **Decided without asking.** The matched TypeScript arm was
constructed rather than using the production snapback4 module, per the
restated stop rule; the behavioral review used one planted-wrong control;
rung 1 ran its lanes inside the rung because measurement finished in
twenty-five minutes; the loop's own overhead again exceeded the measured
authoring by an order of magnitude (seven author runs, about $6 and twenty
minutes of wall-clock, against orchestration, a reader agent, reviews, and
lanes), which the retrospective weighs.

[inferred] **Next.** Rung 2: the Rust-shaped slice begins with exact2's
indent-aware lexer (`contract/syntax/src/lexer.rs`), specified from the
incumbent with goldens generated by the incumbent itself over a corpus of
46 public and 18 withheld inputs; Laser and Rust arms constructed by fresh
authors; the first stop condition evaluated as far as the lexer allows.

### Rung 2 — 2026-10-23, the Rust-shaped slice begins with exact2's lexer

[observed] **Program and spec.** exact2's indent-aware lexer
(`contract/syntax/src/lexer.rs`, 584 lines: indentation stack with the
attributes-only exception, bracket depth, declaration keywords closing an
open bracket, hyphenated and vendor-prefixed identifiers, numbers with
exponents, strings with escapes, raw templates with nested holes, hex
colors, longest-match punctuation, per-line refusal with recovery and a
cap of 20), specified language-neutrally in `ladder/02-lexer/SPEC.md`. The
oracle is the incumbent itself: a dump tool over the real lexer generated
goldens for a corpus of 46 public and 18 withheld inputs covering every
rule; generated golden test files were handed to both arms unchanged.
Each arm also prints JSON lines for a file, so the three programs are
compared byte for byte.

[observed] **Arms.** Both constructed by fresh `gpt-6.1-sol` authors at high
(rung 2 rotated back to GPT); the Laser author had the README, the guide,
all five examples, the prelude, and the toolchain; diaries tagged each
friction with the §4.8 line (C14).

| Metric | Laser | Rust | Ratio | Incumbent |
|---|---|---|---|---|
| Wall-clock to green | 554 s | 245 s | 2.3 | — |
| Author process lifetime | 619 s | 284 s | 2.2 | — |
| Input tokens (cached) | 2,095,878 (2,022,656) | 381,904 (358,400) | 5.5 | — |
| Output tokens | 16,966 | 8,182 | 2.1 | — |
| Distinct diagnostics hit | 16 (11 the same panic) | 1 | — | — |
| Public goldens | 23 of 23 | 23 of 23 | — | oracle |
| Withheld goldens | 9 of 9 | 9 of 9 | — | oracle |
| Benchmark output on 330 KB / 24,400 lines | identical to incumbent (Pilot) | identical | — | — |
| Benchmark wall, 330 KB | 8,443 s (Pilot; finished later, output identical) | 480 ms | ~17,600 | 938 ms (dump tool) |
| Benchmark wall, 33 KB (tenth) | 117,873 ms (Pilot) | 55 ms | ~2,100 | 44 ms |
| Native build | refused: `Float(F64)` (after B3) | n/a | — | — |
| Grades: fit, correctness, diagnostics, library, loop | 3, 4, 3, 3, 3 | 5, 5, 4, 4, 4 | advisory | — |

Construction ratios are descriptive. The Laser program was green on Pilot
at nine minutes, and five of its extra minutes went to a compiler panic.
The incumbent comparison is not a design claim either way: the dump tool
prints 200,000 JSON lines and the load average was 250–290.

[observed] **Friction** (`CHANGES.md`): eight entries. One bug: `laser build
--target native` panicked ("index out of bounds") on the checked lexer; the
author tried eleven workarounds over four minutes. Root cause (lane
`lane-control`): refusing an `f64` enum payload left an empty enum
definition that the match lowering indexed. Fixed: shape refusals are
reported before bodies are lowered, and the lexer now refuses cleanly with
`Float(F64)`. The lane's probes list what the lexer needs natively, which is
the build queue entry Q2: `f64`, `string.split`/`starts_with`/`ends_with`,
`list.last`/`pop`, `Number` and JSON `Value`, `env.get`, `Dir`. Two tooling
entries (relative paths refused by `laser run`'s filesystem capability;
`console.print` writes no newline) and four unfamiliarity or author
entries. The Rust author hit one borrow-checker diagnostic.

[observed] **Lane disposition.** `lane-control` (Sol, one round): the fix
landed with a lockstep regression for the refusal; Sol's review found no
defect; Grok's claim that unit variants and wildcard payloads still reach
the index did not hold (they lower and pass on both emitters), and its
request for a lockstep fixture of that shape was taken (`tests/native/
enum_unit_wildcard.lsr`). Landed on `rung-01`.

[inferred] **Stop condition.** The first condition of §9.6 cannot be
evaluated yet: the Rust-shaped slice's defining shapes (a symbol table into
a tree, a cursor kept across calls, several simultaneous borrows of one
buffer) begin with the parser and are not in the lexer; nothing in the
lexer needed `unsafe`, index plumbing, or a trusted adapter, and the
author's one language-tagged friction was in Rust, not Laser. The native
path is the gap: the slice cannot run natively until Q2 lands, and the
second condition's "native within budget" clause is therefore unmeasurable.

[inferred] **Decided without asking.** The Rust-shaped slice was split so
that rung 2 is the lexer alone; the parser production family and the symbol
table follow once Q2 lands. The incumbent's own output was used as the
oracle instead of hand-written goldens. Both construction arms ran the same
family as the lanes (GPT), which the rotation rule allows for a rung whose
spec touches nothing the preceding build built.

[inferred] **Next.** Rung 3 is the first retrospective (§9.5): the
reference ratios, the symptom counts, the attribution tags, the calibration
run that authoring credit needs, the loop's overhead against its measured
work, and the stop verdict's deferral test; then the exact2 data module
change tasks. Build Q2 (strings and floats natively) is the first build in
the queue, ahead of generics, because a compiler-shaped program is blocked
on it before anything else.

### Rung 3 — 2026-10-23, the first retrospective

[observed] **What moved.** Across rungs 0–2 the loop landed eight changes
and one build: Pilot and native agree on mixed-width shifts; `laser fmt`
keeps comments; `laser build` lowers only what `main` reaches and writes
under the package; `list.slice` and the integer conversions lower natively
with receiver evaluation made correct or refused; the native lowering no
longer panics on a refused enum payload; the CLI prints prose on a
terminal, per-command help, honest `fmt` wording, no diagnostic cascades
after a parse error, and an effect-row hint that type-checks; frozen lists
iterate by reference and `Frozen`'s methods win on a name collision, with
nested payload dispatch recorded. Capability evidence: two new programs run
on Pilot (the subscription client was already there; the exact2 lexer
reproduces the incumbent byte for byte); natively, the key encoder is the
only ladder program that builds, and the lexer's build queue (Q2) is known.
Size vector over three rungs: compiler lines 62,827 → 66,406 (+5.7%),
prelude items 80 → 81, spec words 48,936 → 49,296, diagnostic codes 78 and
AST variants 120 unchanged. Runtime and build metrics on the reference
program moved only with the machine's load.

[observed] **Authoring.** Construction, one author per arm, descriptive:
wall-clock to green 5.0× Rust (key encoder, rung 0) and 2.3× (lexer, rung
2); output tokens 1.5× and 2.1×; input tokens 6.7× and 5.5×, almost all
cached reads of the prelude and examples. Matched change tasks, one trial
per arm: T1 and T2 at parity (0.97× wall, 1.03–1.11× cost, 1.0–1.2× output
tokens); T3 at 1.45× wall and 1.9× cost, attributable to two frictions the
diaries name (field addition touching every literal; frozen-list access
forcing a copy), one of which landed in rung 1. Withheld defects: Laser 0
across all seven tasks and both constructions; TypeScript 1 (T3). Review
detection with a planted control: 4 of 4. Attribution tags (rung 2, Laser):
12 tooling (one panic), 3 prior clash, 1 lookup, 0 language; Rust: 1
language. The ratios cannot yet be credited: no calibration has run, and
each is a single trial. **This rung runs the calibration** (the seeded T2
task, five fresh authors per arm, one toolchain) and **re-authors T3** on
the toolchain that carries the Frozen fix, which is the first direct test
of attribution.

[observed] **Expressiveness.** Ten symptoms counted (subscription 5, key
encoders 1 each, data module 3), provisional budgets; the Frozen fix is
predicted to remove the subscription's copy symptom (recount owed). One
index-plumbing symptom (the pending-write guard scanning by generation)
and three rule workarounds remain in the subscription client.

[inferred] **Is the signal attributable?** Not yet shown: construction
ratios fell from 5.0× to 2.3× between two different programs and two
different authors, which familiarity alone can explain; the re-authoring
of T3 is the first controlled before-and-after. The friction classification
is working as an instrument: every bounded change this loop made traces to
a diary entry, and no change was made from a ratio.

[inferred] **Is the ladder pointed at the targets?** Yes: the subscription
slice serves exact2 and snapback4, the lexer serves the AOT TypeScript
compiler and exact2's Contract, and the build queue Q2 (floats, string
operations, `Dir`, `env`) is what every compiler-shaped program needs
natively before generics matter. The rung 1 reference set grew by the
lexer; the data-module change tasks follow.

[observed] **Overhead.** Author runs for three rungs: 9.1 M input tokens
(97% cached), 135 K output tokens, about $5.45 for the Claude arms (codex
arms are unpriced by their CLI), under thirty minutes of author wall-clock
in total. The loop around them: eleven lane rounds, fifteen blind review
runs (three stalled and were stopped), three grader runs, two panel passes,
two reader agents, and the orchestrator, over about six hours. The
overhead exceeds the measured work by more than an order of magnitude.
Process changes adopted now: a diff under 150 lines gets one blind
reviewer, not two; a Grok reviewer runs with the no-tools line and a
fifteen-minute cap; lanes do not commit (the sandbox cannot write a linked
worktree's index), the orchestrator does; the orchestrator never merges a
lane before its tests are read (once, this retrospective's own merge ran
ahead of a failing test and was corrected).

[observed] **Removal packet.** No ladder author used `laser query` in three
rungs; LLP 0007 asked which query kinds to delete after seeing which
repairs used them, and the answer so far is none were used. The packet
also carried a claim that records were mirrored to stderr; **that claim was
wrong**: the orchestrator's line counts used a zsh redirection (`2>&1
>/dev/null | wc -l`) that tees stdout into the pipe, and with the streams
written to files the old and new binaries both put records on stdout once
and one summary line on stderr. The panel adopted the removal on the false
premise; the lane found nothing to remove and instead made stderr carry
diagnostics and the summary for `check` and `test`, which on inspection
duplicates every diagnostic onto stderr for a caller reading both streams,
the very symptom the item was meant to cure; the lane was dropped unmerged
(`lane-stderr`). Process note: measure streams with file
redirection, never through a shell's multios.

[inferred] **Stop verdict (§9.6).** First condition: not evaluable; the
Rust-shaped slice's defining shapes (a symbol table into a tree, a cursor
across calls, several borrows of one buffer) are in the parser, not the
lexer, and nothing in three rungs needed `unsafe` or a trusted adapter;
one index-plumbing symptom exists. Second condition, on the attribution
lines: familiarity (prior clash and lookup) is 25% of the Laser author's
tagged frictions in rung 2, below the 50% deferral threshold; completion
is 3 of 3 against 3 of 3; escaped defects 0 against 1; review detection 4
of 4 (Laser only); wall at parity on two of three tasks. The native clause
is unmeasurable until Q2 lands. The orchestrator's recommendation is to
**continue**: neither condition has fired, and the loop has not yet had the
measurement it needs to fire or clear the second. The panel decides.

[inferred] **Directional candidates to the panel.** C13: field defaults or
an additive form for a new optional field (the T3 cost). C17: the tools'
default output is the human report for every caller with JSON on request,
reversing LLP 0001.003's JSON-lines default, because the loop's authors are
agents reading through pipes. Removals: unused query kinds; stderr record
mirroring. Process: the review-sizing rule above; the cadence change to
probes and builds now that rung 3 is reached (Q2 is the first build).

[observed] **Panel** ([GPT](reviews/0008-rung-03.astra.md),
[Claude](reviews/0008-rung-03.fable.md), [Grok](reviews/0008-rung-03.grok.md);
Muse quota-exhausted). Stop verdict: Astra DEFER (95: the decisive
workload is untested and the rule withholds the comparison until it runs
natively), Fable CONTINUE (70), Grok CONTINUE (65); none said stop. All
three: the loop is off the critical path to the targets and the next
cycle must be the build that makes the stop rule evaluable, a native
parser-shaped module (a symbol table into a tree, a cursor kept across
calls, several borrows of one buffer) under the incumbent's own tests,
with the apparatus collapsed for bounded changes. Candidates: C13 deferred
by all three until the T3 re-authoring is read (prefer an additive form
over defaults if it returns, Fable); C17 rejected (two reject, one adopt:
the mirroring removal cures the measured symptom, and a pipe-default
reversal would amend LLP 0001.003 for one population); removing the unused
query kinds deferred (two defer, one adopt: non-use by authors with no
Laser in their training is the familiarity confound; the guide never
pointed them at queries); removing stderr record mirroring adopted by all
three; the review rule adopted in substance by all three as risk-based,
not line-count-based; the probes-and-builds cadence adopted by all three.
Fundamental concerns, two of them from two or more seats: the second
condition as measured counts tagged frictions, not repair turns, and its
remainder after the familiarity set-aside is entirely tooling, which
measures toolchain age, not design; and the calibration ran on the task
with no signal while the attribution test ran at one trial.

[observed] **Calibration** (seeded T2, five fresh `claude-opus-5-5`
authors per arm, one toolchain): Laser wall median 138 s (spread 20),
TypeScript 150 s (spread 9), ratio 0.92; cost $0.48 against $0.46 (1.05);
output tokens 6,288 against 5,615 (1.12); withheld defects 0 of 5 on both
arms. The noise band for a single trial is therefore about 7% on wall, 9%
on cost, and 10–15% on output tokens: rung 1's T1 and T2 single trials sit
inside it, T3's 1.45× wall and 1.9× cost sit outside.

[observed] **T3 re-authored** on the toolchain with the Frozen fix (same
request, fresh author): the author iterated the delivered rows with `for
row in rows` directly; output tokens 18,244 → 13,417 (−26%), cost $1.26 →
$0.90 (−28%), both outside the band; wall 221 → 245 s (within noise);
withheld 0; twenty tests pass. The remaining frictions are the
field-addition cost (six constructor sites) and two type mismatches. First
attributable authoring effect of a landed change.

[inferred] **Verdict and decisions.** Continue, as the panel said, with
the process changed as follows, each recorded in the body (§9 rule 1):

1. **Cadence.** From here the loop runs **Build 1**: Q2 (floats, string
   operations, `Dir`, `env` natively) and then the parser-shaped module of
   LLP 0001.018 §7.1 (exact2's parser production family and symbol table
   over the lexer), built natively under the incumbent's tests, one lane
   and one reviewer per bounded change, probes before each build, no
   grader and no panel until the matched native comparison, which is the
   next full rung and the next retrospective.
2. **Review sizing by risk.** One blind reviewer is the baseline; two
   families for changes to sema, ownership, access, or native lowering;
   CLI and documentation changes get one at any size.
3. **The second stop condition** sets aside three lines, not two:
   familiarity (prior clash, lookup) and **tooling**, each reported as its
   own share with its own falling-trend requirement; the comparison is on
   the language line and the outcomes (completion, escaped defects,
   detection); repair turns are counted from the diaries' tags until the
   toolchain attributes them; detection needs an incumbent arm before it
   counts.
4. **Calibration** repeats at each retrospective on the task that showed
   signal (T3) across both toolchains, five authors per arm; the T2 band
   stands as the floor for identical tasks.
5. **Removals.** None this rung: the stderr mirroring did not exist (see
   the removal packet); the unused query kinds stay until the guide has
   advertised them for one rung.
6. **Bounded changes** need no grader; the grader runs only at matched
   comparisons.

[inferred] **Decided without asking.** The T2 calibration ran although one
seat would have run it on T3 (it was already launched; its band is still
the floor for identical tasks); C17 is dropped rather than carried; the
query-kind removal waits one rung on advertisement.

[inferred] **Next.** Build 1, as above. The `exact2` repository beside this
one supplies the parser and its tests.

### Build 1, step 1 — 2026-10-23, the lexer runs natively

[observed] **Scope.** Q2 from rung 2: what the fresh author's lexer needed
and the native target refused. One lane (`lane-q2`, Sol at xhigh, 42
minutes, 14.0 M input tokens of which 13.8 M cached, 76 K output) lowered
`f64` with Pilot's arithmetic, comparison, and formatting; `string.split`,
`starts_with`, `ends_with`, `repeat`; `list.last` and `list.pop`; `env.get`
and the `Dir` capability for a standalone `main`; the `Number` lexeme and the
JSON printing subset the lexer reaches; indexing of temporary lists. Twelve
lockstep fixtures under `tests/native`; LLP 0007 gains P44–P46 for the
choices the specs left open. Test binaries still refuse `Caps.fake()` and
trace values, so `laser test --target native` on the package is incomplete
(26 of its 28 bodies pass natively in isolation); the probe for the next
step is whether the parser slice's tests need fakes natively.

[observed] **Acceptance**, measured by the orchestrator, not the lane:
`laser build ladder/02-lexer/laser --target native` on each emitter, run
over every fixture with `LEXER_INPUT` set, matches **23 of 23 public and 9
of 9 withheld goldens** byte for byte, and its output on the 330 KB
benchmark input equals the incumbent exact2 lexer's.

| Benchmark, 330 KB / 24,400 lines | Laser native C | Laser native Rust emit | Fresh Rust arm | Incumbent (dump tool) | Laser Pilot |
|---|---|---|---|---|---|
| wall (median of 5, load 155–290) | 504 ms | 837 ms | 480 ms | 938 ms | 8,443,165 ms |

The ratio to the fresh Rust arm is 1.05 (C) and 1.74 (Rust emit) under
load averages that differ between runs; the interpreter line is three
orders of magnitude away. This is the first capability landed under the
rung 3 cadence, and the first ladder program after the key encoder to run
natively.

[observed] **Review.** Under the risk rule the native lowering had two
families: Sol found one P1, a time-of-check/time-of-use hole in the new
`Dir` capability (containment checked by canonical path, then opened by
name, so a symlink swap between the two could escape the root); Grok
produced nothing in its cap, twice. The fix (round 2) holds the root
descriptor and walks components with `openat` and `O_NOFOLLOW`, with
lockstep coverage for outside symlinks and deterministic swaps; its review
found four places where native outcomes differed from Pilot (search-only
directories, ordering between emitters, the symlink limit, a dangling
escaping link's error class), all fixed in round 3 with fixtures and under
review as this is written. Landed on `main` after the full gate (614 tests)
and an orchestrator re-check of all 32 lexer goldens on both emitters.

[inferred] **Next.** Build 1, step 2: the parser-shaped module of LLP
0001.018 §7.1 (exact2's `contract/syntax/src/parser.rs`, one production
family, the AST with spans into the retained source, and the symbol table of
`scope.rs`), specified from the incumbent with goldens from its own tests,
authored fresh in Laser and Rust, then built natively; that is the matched
native comparison the stop rule can read and the next full rung.

### Build 1, step 2 — 2026-10-23, the parser-shaped module, authored

[observed] **Scope.** exact2's expression language and function declaration
over the lexer, with a name-resolution pass whose table refers to AST
nodes by span (`ladder/04-parser/SPEC.md`): precedence climbing, calls and
whitelisted methods, arrows, `match`, templates with re-lexed holes, and
the incumbent's refusal idioms. The oracle is a dump of the real parser's
AST and a resolution table computed over it; 40 public and 10 withheld
cases; both arms start from their own rung 2 lexer. Authors:
`claude-opus-5-5` at high (the rotation's Claude turn), one per arm.

| Metric | Laser | Rust | Ratio | Incumbent |
|---|---|---|---|---|
| Author wall-clock | 737 s | 691 s | 1.07 | — |
| Cost | $3.03 | $2.78 | 1.09 | — |
| Output tokens | 58,220 | 64,308 | 0.91 | — |
| Input tokens | 3,938,477 | not reported | — | — |
| Public goldens | 40 of 40 | 40 of 40 | — | oracle |
| Withheld goldens | 7 of 10 | 7 of 10 | — | oracle |
| Benchmark, 900 KB / 6,000 items | not run on Pilot | 933 ms | — | 2,003 ms (dump tool) |
| Benchmark, tenth size | 31,803 ms (Pilot) | 63 ms | — | 38 ms |
| Attribution tags (Laser) | 4 tooling, 2 language, 1 prior clash | 4 tooling, 1 prior clash | — | — |
| Native build | refused: an expression kind (12 sites), `list.extend`, `list.join`, a pattern kind, indexed access through an object handle | — | — | — |

Construction at parity on wall and cost for the first time (single trials,
inside the calibration band), on a program three times the lexer's size.
Both arms miss the same three withheld cases (a reserved word as a value,
a list missing a comma, the depth limit): the refusal messages for those
were under-pinned by the spec rather than failed by either language, and
the spec is corrected to show them. The Laser program is green on Pilot
and the interpreter is three orders of magnitude off the incumbent, as
before; step 3 (lane `lane-parser-native`, dispatched) makes it build
natively, which is the matched native comparison the stop rule reads.

### Build 1, step 3 — 2026-10-23, the parser runs natively: the first matched native comparison

[observed] **Scope.** What the fresh author's parser needed natively (lane
`lane-parser-native`, Sol at xhigh, 23 minutes, 8.3 M input tokens of which
8.1 M cached, 42 K output): the twelve refused expressions were all the
`?` operator, lowered as propagation through an owned match that preserves
cleanup and contract order; `list.extend` and string-list `join`; string
literal patterns (with a corrected C guard); indexing through an object
handle when the index is an effect-free local, field, arithmetic, or
length expression, with reservation and bounds checks; recursive value
payloads through owned indirection. Nine lockstep fixtures, four of them
expected refusals (effectful indices, implicit `From` conversions, nested
recursive patterns, non-string joins); LLP 0007 P47–P49. ASan and UBSan
clean over all fifty inputs.

[observed] **Acceptance**, measured by the orchestrator: `laser build ladder/04-parser/laser --target native` on each emitter, run over all fifty fixtures, matches **47 of 50 goldens** on both (40 public, 7 withheld), and prints output identical to the incumbent's on the 900 KB benchmark input.
Native output equals Pilot's on all fifty inputs; the three the program
misses on both are the program's own (filed as an issue by the lane; the
spec now pins those messages).

| Benchmark, 900 KB / 6,000 items, same hour | Laser native C | Laser native Rust emit | Fresh Rust arm | Incumbent (dump tool) |
|---|---|---|---|---|
| wall (median of 5, load about 200) | 1,822 ms | 1,871 ms | 369 ms | 529 ms |

The lexer was at parity with the fresh Rust arm; the parser is **4.9×
slower** on both emitters, the first native performance gap the loop has
measured. Its output is 16 MB of JSON built by string concatenation over a
recursive tree, so the suspects are value-copy semantics on list and string
operations and the allocation pattern of the native runtime rather than
the parser's algorithm; profiling the native binary is Build 1 step 4.

[observed] **Review.** Sol found no runtime defect and one coverage gap (the
`?` fixture never combined cleanup order with a postcondition); the
orchestrator added the two lockstep cases (propagation releasing an
argument reservation before `ensures`; a failing postcondition after
propagation), which pass identically on Pilot, C, and Rust emit. Grok
produced nothing within its cap, as on every native diff this build.
Landed on `main` after the full gate (615 tests).

[inferred] **What this is.** The first matched native comparison the stop
rule can read: one spec, two fresh arms of the same model, the incumbent as
oracle, both arms correct on 47 of 50 and identical on the benchmark, the
Laser arm now native on both emitters. Construction was at parity (1.07×
wall, 1.09× cost, 0.91× output tokens); the runtime ratio is above. The
parser carries the shapes LLP 0001.018 §7.1 names (a symbol table pointing
into a tree, a cursor kept across calls over the token list, a buffer
several places read), and the author's language-tagged frictions were two.
The first stop condition did not fire: no `unsafe`, no trusted adapter, no
index plumbing beyond the token cursor the design intends. This is the
comparison the rung 3 panel asked for; the retrospective that reads it is
the next one, after Build 2's semantics slice lands and the change tasks on
this module run (the maintenance half of the comparison).

### Build 2 — 2026-10-23, verification stage 0 begins

[confirmed] ccheever, 2026-10-23: "Make sure we are incorporating the
verification concepts laid out in the latest LLP about verification stuff."
[observed] That document is [LLP 0002.000](0002.000-full-verification-and-cheap-proofs.rfc.md)
("Full verification of Laser, and programs that are cheap to prove"),
written today by a parallel session and landed on `main` with its first
panel pass while Build 1 ran. What it asks of this loop: a **semantics lane** beside
the implementation lane in every build step (a construct lands with its
semantics case, its fixtures, and its differential run, or it is
`E_UNSUPPORTED`; the semantics may lag the language by at most one rung;
nothing of it on the blocking gate); three **kept metrics** from its stage
2 on (proved claims per reference task, median tokens per proved
obligation, trusted lines per build), recorded as unmeasured until then;
and its stage 0 (the Lean semantics of the accepted subset, a `laser lean`
embedding, `laser verify` as a differential tester over the fixtures)
started now, off the gate, with exact2's semantics as the precedent.
[inferred] Adopted as process changes under §9: §4 gains the semantics
lane rule, §6.2 the three metrics, and Build 2 is stage 0's first slice,
scoped to the key encoder's subset (the systems profile's integers, bytes,
lists, enums, match, functions with `inout`, tests), dispatched as lane
`lane-semantics` with the Lean 4.34.1 toolchain installed for it. Its
record follows when it lands.

### Build 1, change tasks — 2026-10-23, the maintenance half of the matched comparison

[observed] Three matched change tasks on the parser module, one fresh
`claude-opus-5-5` author per arm per task, withheld acceptance withheld
from all six: T1 (maintenance) match the reference's three refusals the
first authors both missed; T2 (bug) arrows are recognized only where a call
argument begins, so a top-level `a => a` is `syntax-expected-newline`, a real
divergence both arms had with invented messages; T3 (evolution) the
resolution table gains a binder `kind`.

| Task | Metric | Laser | Rust | Ratio |
|---|---|---|---|---|
| T1 | wall s / cost $ / output tokens | 1,561 / 1.70 / 29,415 | 565 / 1.85 / 36,220 | 2.76 / 0.92 / 0.81 |
| T2 | wall s / cost $ / output tokens | 227 / 0.95 / 13,553 | 177 / 0.74 / 11,068 | 1.28 / 1.29 / 1.22 |
| T3 | wall s / cost $ / output tokens | 241 / 0.85 / 13,458 | 188 / 0.74 / 11,991 | 1.28 / 1.15 / 1.12 |
| T1–T3 | withheld defects | 0, 0, 0 | 0, 0, 0 | — |
| Tags (Laser) | | T1: 3 tooling, 1 language; T2: 1 tooling, 1 prior clash; T3: 2 tooling, 1 prior clash | T1: 3 tooling, 1 language, 1 prior clash; T2: 2 tooling; T3: 2 tooling, 1 language | — |

Cost and output tokens on the parser's change tasks are within or near the
calibration band (0.81–1.29); the author's work was the same size in both
languages. The one large gap is T1's wall-clock, 2.76×, and the diary names
its cause: the author's five depth probes of about 1,000 nested
parentheses took **13 minutes 26 seconds under Pilot**, about 2.7 minutes
per 2 KB input, against seconds in Rust. That is the tooling line of the
stop rule in its purest form, and also a product fact: the authoring loop
on Laser is bounded by the interpreter's per-call cost on deep recursion.
It goes to the top of the build queue as **Build 3: Pilot's per-call cost**,
with the author's probe as the acceptance program (LLP 0007's profiling
pass left name-keyed frames and per-call setup as "the tree-walking
design"; this measurement says it is now the loop's bottleneck). Both T1
authors also had to discover Pilot's stack limit by experiment (no number
in `laser why E_STACK_OVERFLOW`), a documentation item.

### Build 2, first slice — 2026-10-23, the Lean semantics runs the key encoder

[observed] **Scope.** LLP 0002.000's stage 0, first slice (lane
`lane-semantics`, Sol at xhigh, 38 minutes, 11.6 M input tokens of which
11.3 M cached, 74 K output): `semantics/`, a Lean 4 project (toolchain
4.34.1, 836 lines) with a deep embedding of the systems-profile subset the
key encoder uses, an executable interpreter whose traps carry Pilot's
codes, and an observation producing per-test verdicts in Pilot's shape;
`laser lean <pkg>` emits a checked package as a Lean term and refuses
constructs outside the slice; `laser verify <pkg>` runs a package's tests on
Pilot and on the semantics and names the first differing verdict;
`scripts/verify-corpus.sh` runs the corpus for the asynchronous lane and is
not on the gate. The semantics was written from LLP 0001.002 and 0001.018
and the fixtures, not from Pilot, as the program requires. LLP 0002.001
(Plan, Draft) records the slice and what stage 0 still needs; it displaces
LLP 0006.037's working-set link.

[observed] **Differential run**, reproduced by the orchestrator from a clean
`lake build`: of the two key-encoder packages, 146 conformance fixtures,
and two semantics probes, **15 embedded, 142 refused** (outside the slice),
**14 equal** across 51 test verdicts, **1 divergent**. The divergence (D1 in
`semantics/DIVERGENCES.md`): for `xs[2] = 1 / zero` with a one-element list
and a zero divisor, Pilot evaluates the right-hand side first and reports
`E_DIVIDE_BY_ZERO`; the semantics validates the target's bounds first and
reports `E_INDEX_OUT_OF_RANGE`. LLP 0001.018 §3.13 fixes left-to-right
evaluation but does not say whether an indexed assignment's bounds are part
of evaluating the place or of the store. Neither side is declared right;
the lane left it as a recorded disagreement, which is the behavior the
program asked for. [inferred] It is a language rule the orchestrator is
under 80% sure of, so it goes to the panel at the next retrospective with
the native lowering's own order (writes are checked before their right-hand
side since Build 1) as evidence; whichever rule wins gets a conformance
fixture and the losing executor changes.

[observed] **Round 2.** Sol's review of the slice found two P1s that could
make `laser verify` say equal when verdicts differ (a textual assertion
capture matcher; inferred stored views passing the refusal fence) and
three P2s (an indexed iterator's index evaluated twice; `i64::MIN % -1`
overflowing where the exact remainder is zero; the model's frame budget
reported as a language trap). All five are fixed: operands are captured by
AST identity and evaluation depth on both sides, fences inspect inferred
types recursively, indices evaluate once, remainder range-checks the exact
result, budget exhaustion is `unknown` and never equal. Nine corpus
programs added; the corpus is now 21 embedded, 145 refused, 18 equal, 1
divergent (D1), 2 unknown. The round changed Pilot's assertion capture to
match, which is why it had the full gate and a review of its own.

[observed] **Reviews.** Sol reviewed both rounds (the first found the five
defects above; the second found nothing); Grok was not convened for this
lane. Landed on `main` after the full gate and an orchestrator re-run of
the differential corpus.

[inferred] **What it means for the loop.** Every construct landed from here
carries a semantics case or stays refused, and `laser verify` is the
differential tester the lockstep comparison lacked ("Pilot compares with
Pilot" is no longer the only reference). The three verification metrics
stay unmeasured until stage 2. Stage 0's next slice is the subscription
slice's subset (objects, async, resources), which the plan sequences.

### Build 1, step 4 — 2026-10-23, the parser's native performance: 3.6× on CPU, the residual is the program's

[observed] **Scope.** A performance lane (`lane-perf`, Sol at xhigh, 61
minutes, 15.6 M input tokens of which 15.4 M cached, 106 K output) was told
to halve the parser's native time without changing any program, fixture, or
measurement, and to stop at the first change that altered a byte of output.
It profiled the generated C (the process sampler was denied; it used `-O2
-g` and a counting runtime) and found the time split roughly in thirds
between JSON construction with float formatting, parsing proper, and
everything else (resolution, cleanup copies, serialization, output
conversion, the lexer). Seven changes, LLP 0007 P50–P56: stable borrows and
consuming matches (the cursor handle's 54 clone sites became none and the
whole-AST result copy went away); static string literals and eight-byte
inline buffers (3.16 M allocations in JSON construction became none);
consuming `list.extend` (864 K payload clones became none); direct numeric
formatting (30,000 1,100-digit float searches eliminated, integers bypass
`printf`); owned output buffers with geometric growth (three full-output
copies became none, output finalization 122 → 2.6 ms); generic list capacity
4 → 8 (a paired ablation, 468 → 430 ms); and removal of vacuous cursor
reservations (26 generated check sites became none).

[observed] **Acceptance**, re-measured by the orchestrator on the lane's
build: all fifty fixture outputs unchanged on both emitters (47 goldens
matched, the same three program-level disagreements as before), the 900 KB
benchmark output byte-identical to the incumbent's on both emitters, the
lexer's native output still identical to the incumbent's; ASan and UBSan
clean over all fifty inputs and the benchmark (lane). Cargo workspace
tests and `npm run check` pass.

| Benchmark, 900 KB / 6,000 items, same hour, median of 5, load about 228 | Laser native C | Laser native Rust emit | Fresh Rust arm | Incumbent (dump tool) |
|---|---|---|---|---|
| CPU | 470 ms (was 1,635) | 930 ms (was 1,458) | 170 ms | 440 ms |
| wall | 1,794 ms | 3,510 ms | 645 ms | 1,901 ms |
| peak RSS | 210 MB | 220 MB | 65 MB | 99 MB |

Wall times at this load are not comparable with step 3's (load about 200);
CPU is the figure to read. The C emitter improved **3.5× on CPU** and is
now level with the incumbent tool it was specified against (470 against 440
ms; the wall figures favor it, but wall at this load is not the number);
against the fresh Rust arm it is **2.8× slower on CPU** and uses 3.2× the memory, so the
lane's 2× target was not met. The lane's final profile puts about 59% of
the remaining time in JSON construction and serialization: the Laser arm
builds an intermediate `Value` tree and serializes it, the Rust arm writes
straight into a string. That is the program's shape, not the compiler's,
and it is the shape the spec's output format invited; the Rust emit's
smaller gain (1.6×) is the next compiler target if the panel wants one.

[observed] **Review**, two families as the native rule requires. Sol (xhigh)
found no confirmed defect. Grok produced nothing within its cap twice (15
minutes at xhigh, 10 at high), as on every native diff this build; a fresh
Fable reviewer with no session context took the second seat and found one
memory-safety regression in P51: a `bytes.view` of an eight-byte-or-shorter
literal pointed into the buffer struct's inline storage, so it dangled once
the list holding the literal reallocated. The orchestrator reproduced it
(the checker accepts the program, Pilot passes it, the C arm failed the
assertion reading freed memory, the Rust emit does not compile it) and
fixed it on the lane: byte literals are emitted static like strings, only
strings, which have no view, take inline storage, and the two mutating
buffer primitives copy static or inline storage before growing it (the
reviewer's second finding, an unguarded invariant). A C-only regression test
passes under ASan and UBSan; the Rust emitter's rustc rejection of a
checker-accepted program is filed as an issue. The fix cost nothing
measurable (C 500 ms CPU on the re-run against the Rust arm's 170). Landed
on `main` after the full gate.

[inferred] **What this is.** The matched native comparison now has its
runtime leg measured twice: once as authored (4.9× wall) and once after the
compiler, not the program, was improved (2.8× CPU, with a program-shaped
residual). The expressiveness fence held: the fresh author's parser was not
touched, no `unsafe`, no index plumbing, no trusted adapter. For the stop
verdict (§9.6), the parser reads: construction at parity, change tasks near
parity on cost and tokens with one wall outlier that Build 3 addresses,
runtime 2.8× on CPU after one performance build, memory 3.2×. Whether a
compiler whose generated C allocates a tree where the Rust author wrote a
stream is a bounded gap or a directional one is the retrospective 2
question, and it goes to the panel with D1 and C13.

### Build 3 — 2026-10-23, Pilot's per-call cost: 5× on deep recursion, behavior unchanged

[observed] **Scope.** The lane (`lane-pilot-speed`, Sol at xhigh, 127
minutes, 29.1 M input tokens of which 28.5 M cached, 122 K output) was given
the parser author's depth probes as acceptance and told to make Pilot's
calls cheaper without changing any observable behavior or redesigning the
baton-thread scheduler. Its instrumented profile of the 1,000-depth probe
put 36% in argument reads and 22% in function setup. One representation
decision, LLP 0007 P57 (the lane wrote P50; renumbered on landing behind
the perf lane's P50–P56): checked lexical addresses, frame layouts,
parameter modes and dense node facts are computed when a program loads;
checked locals live in frame slots and cleared frames are recycled; function
declarations are shared; logical list copies share storage and detach
before every write (copy-on-write); test programs share their loaded code
and tables. Snapshots, reservations, heap identities, traversal order,
contracts, trace evidence, traps, and cleanup are stated unchanged.

[observed] **Acceptance**, lane: 626 workspace tests, native lockstep,
conformance goldens, `npm run check`; all 856 example trace records
identical except timings; all 166 verification-corpus verdicts unchanged
(including the D1 divergence and two unknowns). Orchestrator, same hour,
main's binary against the lane's, median of 3 wall:

| `laser test`, wall, median | main (0c968a2) | Build 3 |
|---|---|---|
| parser arm, 46 tests (3 runs, load about 136) | 5,420 ms | 2,324 ms |
| lane's depth probes 200/500/1,000 (3 runs) | 4,388 ms | 1,323 ms |
| subscription example, 15 tests (7 interleaved runs, load about 111) | 552 ms | 356 ms |
| key encoder example, 8 tests (7 interleaved) | 332 ms | 225 ms |

Trace records for all five examples (861 records) are identical between
the two binaries once timings are stripped, and the four ladder suites
(baseline, subscription, lexer, parser) pass unchanged under the new
evaluator.

The lane's own paired medians: depth 1,000 probe 2,221 → 497 ms, all three
probes 4,040 → 781 ms (5.2×), the subscription example 113 → 57 ms. The
10× target was not met; the lane's remaining profile is expression
bookkeeping and dispatch, and cold checking costs about 90–100 ms per run.
The author's 13.5-minute figure is not reproduced here: the author's probe
package was not archived (only the diary and result), and the lane's
probes, which the parser refuses above depth 100, are the acceptance that
was supplied.

[observed] **Review**, two families (Pilot is the reference executor, so
the native rule's sizing applied). Sol (xhigh) reported one Pilot finding
and two about the benchmark harness: the first, that the single-name
binding shortcut could change the verdict for a parameter named `None`
between captured and uncaptured evaluation, did not reproduce (the
orchestrator's probe passes identically on both evaluators); the other two
are defects in the parser arm's lexer, a program the harness copied, and are
noted in `ladder/04-parser/NOTES.md` for a later rung's withheld fixtures.
Grok answered within its cap for the first time this build, with four
findings about the fast path skipping schema or type-argument setup and
about the shared test batch; the probes for the two constructible ones (a
schema-bearing record encoded through a path call; an incomplete test
followed by checked tests) pass identically on both evaluators, and the
five examples' identical records cover the generic paths. A fresh Fable
reviewer traced each representation change to the code it replaces and
found none that alters a trace, verdict, or trap for a program that parses:
a latent panic on duplicate node ids reachable only from hand-built
fixtures, the positional pairing of test reports with checked tests (an
invariant that holds and is now the harness's to keep), and a performance
note that builtins taking the list by mutable reference detach shared
storage even for reads, which is where a second Pilot build would start.
Landed on `main` after the full gate (628 tests).

[inferred] **What this is.** The tooling set-aside of §9.6 in action: the
one wall outlier in the parser change tasks was Pilot's, not the language's,
and a day's build takes most of it back without touching semantics. The
change-task wall ratio for T1 should be re-read with this evaluator before
the stop verdict uses it; until then T1 stands at 2.76× with this caveat.

### Retrospective 2 — 2026-10-23, the matched native comparison read by the panel

[observed] Packet: [`0008-retro-02.panel-input.md`](reviews/0008-retro-02.panel-input.md)
(the step 3, change-task, step 4, and Build 3 records; divergence D1; C13).
Seats: [Claude](reviews/0008-retro-02.fable.md), [Grok](reviews/0008-retro-02.grok.md), [GPT](reviews/0008-retro-02.astra.md);
Muse quota-exhausted. The first Astra run at max effort exited without a
response after 25 minutes; the rerun at xhigh answered in 20 minutes and is the
seat recorded.

**Q1, stop verdict.** No seat said stop. Fable CONTINUE (70): the first
condition did not fire and the second is not evaluable from one point, so
continuing is the default the rule leaves. Grok DEFER (74) on the runtime
half only: expressiveness and authoring are conditions not met; the 2.8×
CPU and 3.2× memory figures compare generated C after one compiler pass,
forbidden to change the program, against an author who streamed, and the
two emitters of the same program still differ 2× on CPU, so 2.8× is not a
language constant. Astra DEFER (90): the residual's cause is unidentified; author-chosen
data structures are part of the language's measured outcome, so calling
the gap "the program's" does not establish independence from value
semantics or the libraries, and one author choosing a tree does not
establish a directional defect either; its single next experiment is to
keep the parser and resolver fixed, replace only the `Value` serialization
with direct-to-buffer encoding under frozen acceptance, effort, CPU and
memory budgets, and read which of three outcomes occurs.
Agreed by two or more: (1) the stop rule as written cannot read the runtime
gap at all, since neither condition names CPU or memory and four of the six
targets are runtime products, so §9.6 gains a third line (CPU and peak RSS
against the fresh Rust arm on the rung's benchmark, after at most one
compiler build per rung, with a falling-trend requirement like the other
two, memory on the tighter budget); (2) "the residual is the program's
shape" is the claim under review and was asserted from a profile, not
tested, so the deciding measurement is a matched one: Fable's fourth change
task T4 (fresh author per arm: bring CPU and peak memory within 1.5× of the
reference with output unchanged, friction tags kept, resident bytes per AST
node measured) and Grok's two-phase measurement (parse to a retained value
against a Rust arm that retains an equivalent AST; serialize that value
separately), which answer different questions, streaming expressibility and
retained-value cost, and the loop runs both, together with Astra's controlled variant, as **Build 4**; (3) neither
T1's 2.76× wall nor Build 3's 5× enters §9.6: the author's probe package was
not archived and the lane's probes are a different workload, so the T1
ratio stands with its caveat until a probe of the author's shape is re-run.
Single-seat, checked: Fable's record correction (C "under the incumbent" is
a wall claim; on CPU it is 470 against 440) held and is applied above;
Fable's review-independence point (both seats on the P51 diff may have been
one family if Sol is an Anthropic model) did not hold as stated, since Sol
is OpenAI's model, but the finding behind it does: an empty Grok cap counts
as an unfilled seat, and the native lockstep set now carries the
allocation fixture it asked for (landed with the P51 fix).

**Q2, divergence D1.** Split on direction. Fable (80): Pilot's order; a
trap fires when the operation that needs validity executes, evaluating a
place evaluates its operands and validating bounds is part of the store,
the statement's last operation; under value semantics an indexed assignment
is a functional update that cannot run before the value exists; Java, Go,
Rust, C++17 and Python reach the same result; `inout` differs and should
(bounds at argument position), which both evaluators already do. Grok (82):
the model's order; evaluating an indexed place evaluates base and index,
checks bounds and yields a location before that evaluation completes, so
the right-hand side does not run, reserve, or start cleanup for a store that
cannot happen; `inout` is the same rule (place at its source position), and
Rust parity is the wrong principle because Rust's right-hand-first order is
an exception for drop order and borrows. Astra (93): the model's order, stated as an explicit
evaluation contract (base and index once, validate the place, establish
the reservation, evaluate the right-hand side, store), the same rule for
`inout` (each place validated at its position in argument evaluation);
neither the model's current behavior nor incumbent parity should decide
it.
Both agree the decision must be an operand-order rule covering index
effects, bounds, reservation, right-hand side, and the write, with fixtures
for effectful index and value, `inout` before and after a faulting value,
and compound assignment, not a tie-break for one statement. **Disposition**, orchestrator under the operating rule, two seats to one:
the model's order is adopted as the evaluation contract, with Fable's
dissent recorded (its strongest argument: under value semantics an indexed
assignment is a functional update that cannot run before the value exists,
and the chosen order needs a hoisted check site in both native targets).
It goes to a lane as a Pilot change with the fixtures both seats named and
LLP 0007 P59; D1 closes in the divergence log as decided, not observed.
ccheever can reverse it; the fixtures make either order a one-line change.

**Q3, C13.** Agreed: defer; do not decide from T3. Fable (70): the
remaining T3 ratio after the Frozen fix lands near 1.07×, inside the band
this retrospective treats as parity, and a type-system feature justified
by a within-noise measurement is a wrong-problem decision; if built, (a)
restricted to effect-free constant defaults, the primitive the SQLite-class
target already has in column defaults; (b) rejected (80) because it makes
omission a property of every `Option` field. Grok (84): keep (c); (b)
deletes the check the hard targets keep (a dropped column reads as `None`
and nothing marks the sites not updated); (a) needs an evaluation rule for
one change task; judge on the schema-evolution slice. Astra (89): keep (c), defer to the
schema-evolution slice, which should measure missed updates and semantic
mistakes alongside edit cost; explicit defaults express an omission
policy and `Option` alone expresses absence, and one change task cannot
make those meanings interchangeable. Disposition:
C13 held for the database schema-evolution slice; (b) is off the table.

[inferred] **Process.** The retrospective's own overhead was one panel run
(three seats, one rerun) against two builds and a bounded lane landed the
same evening; the builds-first cadence holds. Build queue: Build 4 (the T4
matched performance task and the two-phase retained-value measurement on
the parser), then the next semantics slice as it lands, then the database
schema-evolution slice as the next rung (C13's test).

### Build 2, acceptance and resequencing — 2026-10-23

[confirmed] ccheever, 2026-10-23: "Accept all five decisions and start
stage 0", on [LLP 0002.000](0002.000-full-verification-and-cheap-proofs.rfc.md)
as revised after its panel pass (the document stays Draft; the decisions are [confirmed] in its §8). The five: the direction
(one semantics as the definition of a frozen core; structural safety
properties as theorems of that core, each with its fragment and
assumptions; obligations over a shallow embedding, proved by default in a
named profile by composition; the trusted base printed); decision 3's Lean
model widened to the core of its §4.1, not the whole accepted subset, with
the proof experiment of stage 1a first in line after it; the Lean checker as
the certifying checker for release builds, with the front end and Lean's
code generator named as trusted; the one-rung lag rule for core constructs
only; and the specification surface (`invariant`, `decreases`,
`modifies`/`reads`, `ghost let`, `#[trap_free]`, `property`,
`#[profile(proof)]`) and profile restrictions (first-order, capabilities
second-class inside the profile) as reversible surface priced through this
loop.

[observed] Stage 0 was already running as Build 2 (three slices on
`lane-semantics`, slice 3 awaiting merge). The laptop's verification-cost
study landed on `main` the same hour as [LLP 0002.002](0002.002-cheaper-formal-verification.research.md),
renumbered from 0002.000 at merge; its Z3 proofs of the key encoder's
integer branch and its reuse trial are the baseline stage 1a is measured
against, and its three rounds of review-found source-correspondence defects
are the reason stage 1a validates its translation per construct.

[inferred] **What changes in the queue.** Build 2's next slices aim at the
core of LLP 0002.000 §4.1 (views beyond snapshot parameters, regions,
resources, contracts and `old()`, refinements, effect rows and capability
provision with the fakes, generics as the fixtures use them) and report
objects, tasks, `unsafe` and `extern` as outside the semantics rather than
chasing them; the generator of well-typed programs with shrinking is owed to
stage 0. **Build 5** is stage 1a, dispatched beside the next semantics slice
and ahead of further rungs, as decision 2 asks: a `lane-prove` lane for the
shallow translation (`Shallow.lean`, `laser lean --shallow`) with
per-construct validation against `Eval`, `laser prove` emitting one Lean
module per obligation (contract clauses, invariants, trap sites,
`no_trap_from`, the schema obligations) with a `sorry`, the composition rule
and `proved`/`proved-under`/`counterexample`/`unknown`/`unsupported` in the
evidence record, the cheap-first ladder (`grind`, `omega`, `bv_decide` with
certificates, `simp` over the prelude lemmas, then an agent with the proof
corpus), and the §5 walkthrough on the key encoder as acceptance; a sibling
lane builds the decision 5 surface in the checker and Pilot as runtime
checks, `invariant` and `decreases` first because the walkthrough needs
them. The proof experiment then runs on the key encoder, the exact2 lexer
and the subscription client's value code with realistic edits, and reports
specification effort, proof cost and repair cost; its kill rule is LLP
0002.000 stage 1a's (automation under a third of a dozen obligations at
acceptable cost names what is missing). The three verification metrics of
§6.2 become measurable from Build 5's first proved obligation. Build 4 and
the D1 lane are unaffected. The ref-check fork recorded in
`.llp/skills-receipt.json` now skips `raw/` evidence directories; it was
needed to merge the study's frozen evidence and is logged here as decided
without asking.

### Build 2, slice 3 — 2026-10-23, the semantics reaches toward the loop's programs

[observed] **Scope.** The lane (`lane-semantics`, Sol at xhigh; three rounds,
the first 37 minutes and 12.4 M input tokens of which 12.2 M cached, 56 K
output) was pointed at the loop's own programs: make `laser verify` run over
the lexer and parser arms, modeling what they use and refusing the rest with
a count per construct. It added value records with field places and
patterns, recursive payloads, the string operations and `list.pop`,
`last`, `extend`, `join`, `i53.try_from`, and a refusal inventory; the
lexer (28 tests) and parser (46) arms are still wholly refused, every test
by f64 and `Number`, 43 of the parser's by `json.print`, 42 by object
handles, so the inventory now sequences the next slice (f64 and `Number`
conversion and formatting, JSON observations, object identity, templates,
effects).

[observed] **Review**, two families, three rounds. Sol found two defects
(temporary-backed field chains evaluating to `invalid`; shorthand record
patterns bypassing the unsupported-payload check); Grok produced nothing in
its cap. A fresh Fable reviewer found five (the same two, a receiver loan
not released on a non-local exit from argument evaluation, the refusal
inventory skipping constants and function values, a package status of
`unknown` masking divergences, the builtin `Caps` record admitted as a
value record); its re-review of round 2 found three more model-versus-Pilot
differences (call-argument loans leaking on `continue` inside an argument;
element and field assignment during iteration trapping where Pilot permits
non-structural deeper writes; a mutator's receiver validated after its
arguments where Pilot reads it first). All ten are fixed with corpus
witnesses; none made the comparator report a false `equal`, and two of the
three round-2 findings were pre-existing stage 0 behavior the slice's new
cases exposed. Corpus after round 3: 178 inputs, 30 embedded, 148 refused,
26 equal packages (97 embedded verdicts: 92 equal, 2 divergent, 3 unknown),
the 2 divergent being D1's witnesses, which the D1 lane closes.

[inferred] **What this is.** The verification build's first contact with
the loop's measured programs, and a sharper picture than "stage 0 is
narrow": two constructs (floating point and the JSON observation) stand
between the differential tester and the whole lexer and parser arms. The
review-found differences were all in the model's handling of control flow
and ordering around loans, the places where a hand-written interpreter and
a small-step model most easily disagree, which is the argument for the
tester in the first place.

### D1 implemented — 2026-10-23, assignment validates its target first (P59)

[observed] **Scope.** The lane (`lane-d1`, Sol at xhigh; three rounds, the
first 40 minutes and 7.7 M input tokens of which 7.5 M cached, 33 K output)
implemented the retrospective 2 decision in Pilot and both native emitters:
base and index evaluated once in written order, the indexed place validated
and reserved, then the right-hand side, then the store; `inout` places
validated at their argument position as before; compound assignment reads
the place first. Six conformance fixtures from the panel's list, a native
lockstep fixture (fourteen tests after round 2), LLP 0007 P59 with Fable's
dissent, `semantics/DIVERGENCES.md` D1 marked decided. The corpus's one
divergence became equal: 27 embedded, 151 refused, 25 equal packages, 0
divergent, 2 frame-budget unknowns.

[observed] **Review**, three families on round 1 (Grok answered this Pilot
diff within its cap), then Fable on rounds 2 and 3. Agreed by all three: the
new validation trap carried no source span (the `?` operator returned from
the statement evaluator before its span fallback). Grok claimed three native
divergences (a moved leaf, a moved base, effects spilled from a call on the
right-hand side before the probe); the lane ran each on Pilot, C and Rust
and all three already agreed, so they became lockstep fixtures rather than
fixes. Fable's round 2 found the same `?` bypass live at four more sites
(the write-reservation check in the same arm, compound arithmetic traps,
view bindings, place arguments to calls); round 3 made the fallback
structural, so every statement trap passes through it, and seven existing
goldens narrowed their span from the statement or call to the faulting
expression (`forms/record_update`, `read/alias_write`,
`read/listener_write`, `semantics/bounds`, `views/result_alias_write`,
`views/result_return_delivery`, `evaluation/inout_before_value`), which is
the convention the other goldens already followed. All example records are
unchanged.

[inferred] **What this is.** The first language decision the loop took
through the panel and landed the same evening, with the dissent on record
and the fixtures making the other order a one-line change if ccheever
reverses it. The span defect it surfaced was pre-existing and general; the
differential tester did not find it (spans are not compared), the reviewers
did.

### Bounded lane: string views and substrings — 2026-10-23 (P58)

[observed] **Scope.** From the rung 1 recount (CLASSIFICATION.md §3.1): make
`bytes` and `[]u8` iterable, add `string.view`, `strip_prefix`,
`strip_suffix` and `slice`, and rewrite the three counted symptom sites to
the direct form. The lane (`lane-string-views`, Sol at xhigh; three rounds,
the first 32 minutes and 9.5 M input tokens of which 9.4 M cached, 43 K
output) did so across the checker, Pilot and both native emitters, with
lockstep and conformance fixtures, a corpus case the model refuses for now,
the guide, and LLP 0007 P58. The native decision: strings may hold inline
storage (P51), so C materializes a string's storage to the heap through its
place before lending a view; Rust borrows the bytes.

[observed] **Review**, two families, three rounds, which is where this lane
earned its cost. Sol's round 1 found two use-after-free holes in the
emitted C (substrings aliasing their source; loop-carried views escaping the
write guard) and a rustc rejection on list growth; a fresh Fable reviewer
found two more (a view outliving a moved owner; a view returned through a
copied argument pointing into a statement temporary) and showed the ASan
regression never exercised inline storage. Round 2 fixed all six; Fable's
re-review found four more (a view assigned to an outer binding outliving a
block- or loop-scoped owner; `bytes` roots outside the tracking that
protected strings; a view-returning function with two reference parameters
producing a rustc lifetime error; a lent literal over-refused). Round 3
fixed those: scope depths per local, strings and bytes tracked together,
`@origin` carried into the IR so Rust gets explicit lifetimes, literals
exempted. Every unsafe shape is now a named `E_UNSUPPORTED` refusal before
either system compiler runs (19 C fixture files under ASan and UBSan), and
the three reference programs are unchanged in behavior on Pilot and both
emitters. Grok produced nothing in its cap.

[inferred] **What this is.** A library addition that was bounded in the
language and not in the compiler: views are the one place Laser's value
semantics meet raw storage, and each round found another path by which the
native lowering let storage move under one. The expressiveness count moves
(K:39, B:34, S:327-330 are cured when the recount is rerun) at the cost of a
native refusal surface that is now explicit. The review pattern (Sol finds
the first layer, Fable the second, three rounds to converge) is the
argument for keeping two families on native diffs regardless of size.

### Build 4 — 2026-10-23, the residual measured two ways

[observed] **Two-phase measurement** (retrospective 2, Grok's proposal),
orchestrator, same minute, toolchain main 7f0848a, C emitter, three runs
each, `ladder/04-parser/bench/phases/` holds the patches and table:

| Phase | Incumbent (`exprdump`, retains an AST) | Laser arm, native C |
|---|---|---|
| parse to retained AST | 145 ms, 44 MB | 185 ms, 50 MB |
| + intermediate `Value` tree | (none; it streams from the AST) | 355 ms, 191 MB |
| full dump | 430 ms, 99 MB | 500 ms, 208 MB |

The retained-value phase is within **1.3× on CPU and 1.13× on memory** of
the incumbent's retained AST. The intermediate value tree costs about 170 ms
and 140 MB; serializing it costs about 150 ms more. Under the rule Grok
proposed (retained-value phase within about 1.5×), the runtime residual is a
serialization library and program-shape question, not value representation,
and §9.6's third line reads CONTINUE on it for this rung. The fresh Rust
arm (170 ms, 65 MB) streams and retains nothing comparable, which is why
the matched change task below asks both authors for the stream.

[observed] **T4, the matched performance change task** (retrospective 2,
Fable's proposal). One request to both arms, fresh `claude-opus-5-5` authors
at high effort in sandboxes holding only the program, the benchmark and
golden, and (Laser) the toolchain, guide, prelude and examples: bring CPU to
at most 120 ms and peak RSS to at most 50 MB on the 900 KB input with output
byte-identical, keep every test, keep a friction-tagged diary, report
resident bytes per node. Request and both results archived under
`ladder/04-parser/changes/{laser,rust}-T4/` with code this time.

| T4 | Laser arm (native C) | Rust arm | Ratio |
|---|---|---|---|
| author wall | 139 min | 28 min | 5.0× |
| author cost / output tokens | $17.87 / 261 K | $3.14 / 3.4 K as the CLI reports | 5.7× |
| CPU (orchestrator, median of 5, load about 300) | 120 ms (was 500) | 70 ms (was 170) | 1.7× |
| peak RSS | 25 MB (was 208) | 17.6 MB (was 65) | 1.4× |
| resident bytes per AST node | 147 | 102 | 1.4× |
| output identical / tests | yes / 46 | yes / 72 | |
| frictions: language / prior clash / tooling | 7 / 2 / 7 | 4 / 0 / 3 | |

Both authors reached the stream. The Rust author moved to an arena AST with
`u32` child ids and source ranges, a compact token, and a hand-written
writer into a 64 KB buffered `Vec<u8>`, in seven turns. The Laser author
rewrote the lexer to scan bytes in place into struct-of-arrays tokens with
an intern table, the parser to parallel lists at 25 bytes per node, and the
output to string fragments joined and printed in chunks; it then spent most
of its session on allocation: `List<u8>.push` at 6 ns per byte against 1.2
in plain C, `extend` of a literal at 80 ns, a cached heap string's clone at
37 ns, so it generated an 820 KB `tables.lsr` of static literals with the
column numbers baked in to make most fragments free to copy. Its language
tags were six native-lowering gaps (`bytes.get`, `list.clear`,
`list.reverse`, `const` items, assignment through an object handle whose
right-hand side mentions it, a print-only helper needing `! {alloc}` because
iterating strings allocates) and one typing rule (an untyped literal in one
branch of an `if` defaulting to `i53`); its prior-clash tag that matters is
that `out = out.concat(x)` on an `inout` string copies the whole receiver
(P53's append path does not fire for parameters), which is where the table
generation came from. All eight are filed as issues; six are bounded build
candidates.

[inferred] **Reading the third line of §9.6.** After one matched performance
task the runtime residual is 1.7× CPU and 1.4× memory against the fresh
Rust arm, from 2.8× and 3.2× before it, with construction and maintenance
at parity and the authoring cost of the performance task itself at 5×.
Under Fable's three outcomes: the Laser author found the stream without a
language tag on the shape itself (bounded), but tagged the allocation and
append path as the obstacle and worked around it with generated literals
(directional in Fable's sense: the missing feature is named, an in-place
growable byte buffer whose append is a few nanoseconds natively, and the
compiler gaps that made the author avoid the direct forms). Under Grok's
rule, the retained-value phase was already within 1.5×. Under Astra's
budget, the stream variant reached the CPU budget on a quiet machine and
missed memory by 2×. The verdict this reading supports is CONTINUE with one
named build: the append path (StrAppend for parameters and fields, a byte
builder, `List<u8>.push` at C speed) and the six native lowering gaps, then
re-measure T4's program without its generated tables. The 5× authoring cost
of a performance task is the number to watch: it is familiarity and tooling
in the diary's own tags (7 of 16 tooling), but a 139-minute session against
28 is the first authoring ratio outside the band since rung 2.

[inferred] **What this is.** The first reading of §9.6's third line, and
the first time the loop measured what a residual *is* rather than how big it
is. Astra's controlled variant (replace only the serialization, parser and resolver fixed) was not run separately: the T4 authors changed the whole program, which answers the expressibility question Fable asked and leaves Astra's narrower attribution to the append-path build, whose re-measurement of T4's program without generated tables is the controlled comparison.

### D2 decided and implemented — 2026-10-24, `try_from` of a float is exact (P62)

[observed] Semantics slice 4 surfaced D2: `i53.try_from(7.5)` is `Some(7)` in
Pilot and `None` in the Draft model. [inferred] The orchestrator decided it
under the operating rule without a panel, at about 85% confidence, on LLP
0001.002 §6's own words ("no implicit widening or narrowing; `as` is
permitted only where it cannot fail"): a `try_from` that truncates is a
silent narrowing; the exact reading makes `try_from` of a float `Some` only
when the value is finite, integral and in range, and truncation stays
explicit through `floor`/`ceil`. Recorded as LLP 0007 P62, pending
ccheever's ratification, with the truncating alternative noted.

[observed] The lane (`lane-d2`, Sol at high, 40 minutes) changed Pilot and
both native runtimes (the C path guards the range before any cast, so no
undefined conversion is reached), with a conformance fixture of 23 cases
across all ten destination kinds passing identically on Pilot, C and Rust
(and under the C sanitizers), a corpus case, the guide, and P62. No example
or ladder program converts a float with `try_from`; all 131 of their tests
pass unchanged. Three reviewers (Sol, Grok, a fresh Fable) found no defect;
Fable traced every boundary (−0.0, −0.5, NaN with payload, subnormals,
2^53±1, 2^63, 2^64−2^11, 255.0/256.0/−1.0 into u8) and asked for two
coverage lines (2^63 into u64, a subnormal), added at landing.

[inferred] A smaller decision than D1, made faster: the differential tester
found it, the spec's stated principle decided it, and the fixture makes the
other reading a one-line change. The pattern to keep is that a divergence
the model exposes gets a decision within the day, not a backlog entry.

### Build 2, slice 4 — 2026-10-24, the core by the accepted decisions; the lexer arm verifies

[observed] **Scope.** After ccheever accepted LLP 0002.000's five decisions
(the parallel session, 2026-10-23 evening), stage 0's target became the
core of its §4.1 and objects, tasks, `unsafe` and `extern` became "outside"
rather than refused. The lane (`lane-semantics-4`, Sol at xhigh; two rounds)
modeled contracts with `old()`, synchronous resources with `close` and the
cleanup order, the refinement types the fixtures use, and f64 and `Number`
conversion and formatting (a shortest-round-trip binary64 printer in Lean),
with an `outside` status in `laser verify` and the inventory. Corpus after
round 3: 205 inputs, 51 embedded, 147 refused, 7 outside (closure counts
now overlap; package precedence refused over outside), 47 equal packages,
1 divergent (D2's witness, equal once merged with P62), 3 frame-budget
unknowns. **The lexer arm's eligible projection compares 25 of 28 tests
equal** (the three excluded use the console capability); the parser arm's
2 of 46 (42 are outside by object handles, 2 refused by JSON printing and
templates).

[observed] **Review**, three families on round 1 (Grok answered this diff),
Fable on rounds 2 and 3. Eleven findings: shortest-float formatting missing the
other candidate at powers of two; a free function named `close` or `old`
rewritten as the builtin; resource equality without ids, the open flag not
projected from the store, double close ignoring the return type; cleanup
skipped on assertion failure and ordered by source instead of the checker's
list; truncated evidence compared as equal; two exponent signs accepted;
`Number` lexeme outcomes differing by API; leading-zero float literals
invalid in the model; a package-level `outside` hiding core refusals. All
fixed with corpus witnesses (four resource repros are checker-refused and
not claimed as executed agreement). Fable confirmed the 25-of-28 result is
not vacuous: the projection deletes three whole tests and edits nothing.
Round 3 fixed the re-review's three low items (a closed resource returning a cached value Pilot never returns; float evidence compared by host equality, blind to the sign of zero; exclusive inventory counts hiding core gaps behind outside). No false-`equal` path was found in any round.

[inferred] **What this is.** The differential tester reaching a measured
program for the first time: the lexer arm, written by a fresh author under
withheld goldens, is now also checked against the Lean model on 25 of its
28 tests. Two constructs (JSON printing, templates) and the console stand
between it and the whole arm; object identity stands between the tester and
the parser arm, by decision. D2 came out of this slice and was decided the
same night.

### Build 6 — 2026-10-23, append without generated literals

[observed] The bounded native lane extends P53 to replacement concat chains
on mutable/inout/field places, specializes byte push and bulk extend, lowers
five of T4's native gaps, and isolates the sixth (iteration's reported alloc)
to the helper's empty-list reset. LLP 0007's
[P61](0007-v0-implementation.plan.md#build-6-append-and-lowering--2026-10-23)
records the proof boundary, fixtures, and measurements. The direct T4 variant
removes its 820 KB literal table and restores growing-string concat without
changing the lexer, parser, or resolver: five interleaved runs measure
770→110 ms CPU, 27.55→27.72 MiB peak RSS, identical golden output. The original
T4 program is 110→100 ms within coarse-timer/load noise; the original parser
arm is 480→450 ms. `/usr/bin/time -l` supplies CPU but its RSS reporting is
sandbox-blocked, so the same-run RSS uses Darwin `wait4`. Raw evidence and
reproduction live under `ladder/04-parser/bench/build6/`. This is native
execution evidence, not a fresh authoring-cost trial.

[observed] Build 6's third fix round makes the native walk account for
record-field shorthand moves, preserving earlier suffix snapshots and stores
through retained object handles. The fixtures retain both review programs.
IR tests now cover every append receiver kind and all three byte-extend source
shapes; an automated C allocation bound uses 18 calls for 30,000 appends and
rejects a copying control at 60,001. A growth-call counter also rejects the
old unconditional byte-push growth helper. Inline-string growth and constant
reachability from C/Rust `Mode::Main` are exercised. The
[Build 6 report](../ladder/04-parser/bench/build6/README.md) records the controls
and reconstruction of the table-free T4 variant for the final remeasurement.

[observed] After that round's 645 passing workspace tests (one existing
ignored), five interleaved before/after runs per pair retain the direct
variant's **7.00×** result (**770→110 ms** CPU); the parser arm measures
**470→460 ms**, within the 10 ms timer resolution. Both remain byte-identical
to the golden and essentially flat in RSS. The report preserves raw timing
stderr, `wait4` RSS, and reconstruction/source/binary hashes.

[observed] **Acceptance**, orchestrator, interleaved, same minute, load
about 300: the T4 program with the author's generated tables removed and the
direct `concat` forms restored builds identically on both compilers and runs
at **740 ms CPU on the pre-Build-6 compiler and 120 ms on Build 6's**, byte-
identical output; the table version is unchanged at 120; the original parser
arm is unchanged in output and goldens on both emitters (480 ms C); the
lexer arm is identical. The lane's own paired medians: 770 → 110 ms, with
the tables 110 → 100, parser arm 480 → 450.

[observed] **Review**, two families, three rounds. Round 1: Fable probed the
aliasing cases (suffix mentions, inout aliases of object fields, list growth
under a held pointer, inline and static receivers) and found none; Sol found
two: an earlier suffix read after a later suffix mutated it (a Pilot/native
divergence and a rustc borrow error), and object-field appends never reaching
reuse. Round 2 fixed both; Fable's re-review found the mention walker skipping
record-field shorthand (`Wrap { r }`), so a later move of `r` defeated the
suffix-stability proof (C read a zeroed value; Rust failed to compile) and the
handle-assignment freeze, and that the fixtures did not pin the fast paths
(the copying lowering would have passed them). Round 3 fixed the walker (which
also repairs the P50 borrow and match-borrow proofs built on it) and pinned
every receiver kind in IR tests plus an allocation bound on a 30,000-append
program (18 allocations; the copying control makes 60,001 and fails). Final
interleaved medians: table-free T4 770 → 110 ms (7.0×), parser arm 470 → 460,
outputs golden-identical. 645 tests.

[inferred] **What this is.** Astra's controlled variant from retrospective 2,
answered: with the parser and resolver fixed and only the output path in
question, the 7× was the compiler's, not the program's or the language's.
The author's 820 KB of generated literals, the clearest "directional"
symptom in the T4 diary, is now unnecessary; what remains against the Rust
arm (70 ms, 17.6 MB) is 1.7× CPU and 1.4× memory on the author's program,
and whether the gap closes further is a question for the next matched
performance task, not for the language. The six lowering gaps were bounded
and are gone; the untyped-literal typing rule stays open as an issue.

### Build 5, specification surface round 3 — 2026-10-23

[observed] The `lane-spec-surface` worktree incorporated main's exact-float
D2/P62 implementation, ladder change-artifact cap exemption, and status records.
LLP 0007 retains main's sections before the lane's P60 section; this log retains
main's records. The final Fable review found clause ownership/mutation unsoundness,
condition-exit ownership gaps, native unlabeled condition-jump misrouting,
a missing key-encoder accumulator bound, ghost-only claim edges, and property
recovery loss. Each has a regression fixture; native explicitly refuses
unlabeled condition break/continue while Pilot retains its enclosing-loop target.
The runtime clauses remain assertions, and the added signed-bit bound does not
promote `trap_free` to proved evidence. LLP 0007 records the implementation and
validation results.

[observed] **Review**, two families on rounds 1 and 2 (Grok produced only a preamble then), Fable on round 3's input, and Grok again after ccheever logged it back in. Sol:
labeled jumps from a `while` condition bypassing its invariant; same-named
tests and properties sharing evidence. Fable: the checker typing clauses
only at the loop head while the executors evaluate them after the body (a
body move makes three executors disagree); tautological key-encoder
clauses; erased ghost code still steering native lowering, reachability
and Pilot capture; missing fixtures (a clause that itself traps, `continue`
paths, invalid attributes, ghost and runtime slots); four new reserved
words breaking ordinary identifiers. All fixed in round 2. Fable's re-review found six more (clauses able to move or mutate runtime data, which the checker forgot; a move in a while condition not checked against that loop's clauses; unlabeled jumps from a while condition misrouted natively; the decode loop missing the bound on `n` its trap-free argument needs; ghost-only calls appearing in claims; error recovery skipping a `property` item); round 3 fixed all six with a clause purity fence (658 tests). Grok's review of the checker and interpreter after round 3 found five: a ghost binding without a frame slot under `--ghost`, a `decreases` clause that calls its own function recursing to stack overflow, properties sharing `main`'s world, and two design questions about when `decreases` is checked; its native half produced nothing in 20 minutes (an unfilled seat). The lane had used its three rounds, so it landed with the five filed as issues for a follow-up lane; none affects a program run without `--ghost` or without a self-referential measure.

[inferred] **What this is.** The surface stage 1a's walkthrough needs, built
as checks first so it is priced by the loop before it is proved by the
ladder. The checker/executor disagreement Fable found is the kind that only
shows up when a construct is evaluated at a different point from where it
is typed, which is every specification construct; the fix (validate clause
reads against each exit, as `ensures` already does) is the rule to carry
into `modifies`/`reads` and the proof profile.

### Build 5a — 2026-10-24, stage 1a's first slice: `laser prove` runs and proves nothing, honestly

[observed] **Scope.** Queued by the parallel session as Build 5 (LLP
0002.000 decision 2). The lane (`lane-prove`, Sol at xhigh; three rounds)
built the shallow embedding (`Shallow.lean`, `laser lean --shallow`),
validated per construct against the deep model on the corpus (round 2 made
the validation compare the open block's final cells, environments and
loans, after a reviewer showed the scoped comparison was vacuous); `laser
prove`, which emits one Lean module per obligation (contract clauses,
invariants, trap sites, `no_trap_from`, schema obligations) and runs the
cheap-first ladder (grind, omega, bv_decide with certificate replay, simp)
recording proved / proved-under / counterexample / unknown / unsupported,
with a trusted dependency inspector; and the §5 walkthrough on the key
encoder. Round 1 reported 6 proved-under of 69; round 2 reports **103
obligations, 0 proved, 103 unknown**: the six were vacuous (contradictory
bounds, closed statements over an empty store) and the 46 refutable closed
statements are now explicit templates without statements until typed entry
conditions exist. `laser prove examples/key_encoder` runs in 38 seconds.

[observed] **Review**, two families (Grok produced only a preamble). Sol:
the axiom audit forgeable by a sidecar's macro, notation substituting the
goal, trap sites not enumerated, two small panics. Fable: test obligations
indexed by sorted name instead of source order (a statement about the
wrong test), the vacuous validation, a panic before admission, the 46
refutable statements, missed trap sites, vacuous grind, sidecar axiom
smuggling, tool errors indistinguishable from failed search. All fixed
with regressions (forged-audit, decoy-goal and native-cheat sidecars are
rejected). 651 tests; corpus unchanged at 0 divergent.

[inferred] **What this is.** The honest baseline for the proof experiment:
the machinery exists end to end and the number is zero, which is the
number the kill rule of stage 1a will be measured against (automation under
a third of a dozen obligations at acceptable cost). What is missing is
named: typed entry conditions, adequacy/range/bitwise lemmas, loop
invariants as hypotheses (Build 5b's surface), the codec induction. The
review pattern repeated: the first report's six proofs were artifacts of
the statements, and a blind reviewer, not the ladder, said so.

### Specification surface follow-up — 2026-10-24 (P63)

[observed] **Scope.** A bounded lane (`lane-spec-followup`, Sol at high then
xhigh; three rounds) took the four issues Grok's review left on the
specification surface: ghost bindings now have frame slots under `--ghost`
(mode-specific layouts; native refuses `--ghost` explicitly); each property
runs in an isolated test world, and a failing property exits 1 rather than
as an entry error; a clause or ghost expression that re-enters its owning
function is rejected by the checker with `E_SPEC_RECURSION`; and P63 records
the two design questions, pending ratification: a loop's decreases measure is
checked only for iterations that run (a loop that runs zero times checks
nothing, as Dafny does), and a while condition that moves a clause operand
stays conservatively rejected.

[observed] **Review**, three families. Round 1's recursion rule was too
blunt: a fresh Fable reviewer, running probe programs against the lane's
binary and main's, showed it rejected programs main accepts (any property
calling a higher-order helper, even without `--ghost`; every known harmless
callback; unrelated call sites anywhere in the package), and Sol found the
same callback-edge imprecision. Round 2 rewrote the rule to resolve callback
targets per call edge, skip properties and tests, and error only on
unconditional re-entry for ghost and loop clauses; it also lowered scalar
function-item callbacks natively. Grok, answering this time, found two more
(an unresolved call written directly in a clause could overflow the host
stack; a cycle through another function's clauses went undetected), fixed in
round 3. 701 tests; every example and ladder program unchanged on Pilot, C
and Rust; corpus 0 divergent.

[inferred] **What this is.** A rule that started as "reject recursion in
clauses" and became precise only because a reviewer ran programs instead of
reading code: the first version would have quietly broken properties that
call ordinary helpers. The rule now matches what Pilot can actually re-enter,
which is what stage 1a needs when it turns these clauses into obligations.

### Rung 5 — 2026-10-24, a B-tree record store with cursors, three arms

[observed] **Scope.** The rung plan's in-memory data-structure rung, serving
the SQLite-class and TigerBeetle-class targets, with retrospective 2's
schema-evolution test of C13 folded in as a change task. A frozen spec
(`ladder/05-btree/SPEC.md`: a CLRS B-tree of minimum degree 4 whose `stats`
line makes the structure part of the output, cursors invalidated by
mutation, a binary image format), a Python oracle self-tested against a
dictionary model, 16 public and 16 withheld fixtures, a 500,000-operation
benchmark, and a Sol review of the spec against the oracle before any author
ran (it found two oracle bugs and five unstated input rules, all fixed and
pinned by new fixtures). Fresh `claude-opus-5-5` authors at high effort, one
per arm, in sandboxes holding only the spec, the public fixtures, the
benchmark and (Laser) the toolchain, guide, prelude and examples.

[observed] **Construction.** All three arms pass every public and withheld
fixture and reproduce the benchmark byte for byte.

| Construction | Laser (native C) | Rust | Zig |
|---|---|---|---|
| author wall / cost / output tokens | 19 min / $4.74 / 83 K | 7 min / $1.36 / 32 K | 22 min / $1.87 / 38 K |
| benchmark CPU / peak RSS (median of 5) | 130 ms / 28 MB | 390 ms / 12 MB | 80 ms / 10 MB |
| lines | 1,500 | 952 | 1,042 |
| frictions: language / prior clash / lookup / tooling | 2 / 3 / 1 / 5 | 1 / 0 / 1 / 2 | 0 / 2 / 2 / 3 |

The Laser program also runs identically on the Rust emitter (130 ms). The
runtime ordering follows the authors' designs, not the languages: the Laser
author packed keys and node metadata into one strided array and kept record
text in a byte arena, the Rust author boxed each record's canonical text,
the Zig author did both. The Rust author's one language friction was the
borrow checker refusing simultaneous mutable access to a parent, child and
sibling during split, merge and rotate (it copied nodes in and out of the
arena); the Laser author's two were a missing argument capability and `u64
as size` refused. Most of the Laser author's time went to tooling: the
native path refused string templates and `bytes.slice`, and the C emitter
cloned a string field of an `inout` record on every call to a read-only
parameter, which made the benchmark quadratic until the author found it with
a profiler. Those are Build 7.

[observed] **Change tasks**, fresh authors per arm and task, each starting
from its own arm's program; all nine results pass the base fixtures (T3's
base goldens regenerated for image version 2), the change's public and
withheld fixtures, and the benchmark.

| Change task | Laser wall / cost | Rust wall / cost | Zig wall / cost |
|---|---|---|---|
| T1 reverse cursor | 132 s / $0.54 | 145 s / $0.48 | 256 s / $0.69 |
| T2 seeded bug (left rotation drops a child) | 180 s / $0.53 | 275 s / $0.44 | 316 s / $0.58 |
| T3 optional note, image version 2 | 262 s / $1.14 | 349 s / $0.91 | 409 s / $1.07 |
| total | 574 s / $2.21 | 769 s / $1.82 | 981 s / $2.34 |

Laser against Rust on maintenance: 0.75× wall, 1.21× cost; against Zig:
0.59× wall, 0.94× cost. Language-tagged frictions across the nine: Laser 0,
Rust 2, Zig 1. T3 is the schema-evolution test retrospective 2 deferred C13
to: the Laser author added the optional field, the version-2 image and the
version-1 loader with no language friction and faster than both incumbents.

[inferred] **What this is.** The first rung where Laser's maintenance is
faster than Rust's on wall time across a whole change set, and the first
data-structure rung of the targets' kind. Construction is still the weak
half (3.5× Rust's cost on one trial), and the diary says why: native-compiler
gaps and hidden copies, which are bounded and queued, not language
obstacles. For the stop rule, the first condition did not fire (no `unsafe`,
no trusted adapters; both Laser and Rust used index arenas, which is the
idiomatic B-tree shape in both, not plumbing forced by Laser), the language
line is at or below the incumbents', and the runtime line is design-bound on
this workload. C13: no field defaults are needed for this schema evolution;
held for a program whose records are constructed at many sites, as rung 1's
were. Single trials; the calibration band (±7% wall, ±9% cost) is narrower
than the construction gap and wider than some of the change-task gaps.

### Build 5c — 2026-10-24, stage 1a's first honest proofs

[observed] **Scope.** Stage 1a's second slice (`lane-prove-2`, then
`lane-prove-3`; Sol at xhigh; four fix rounds and a follow-up, one resumed
after a capacity error) modeled the specification surface's loop clauses in
the deep and shallow semantics and turned them into obligations (invariant
establishment and preservation, decreases non-negative and strict, trap
sites with the loop's premises), closed the five `laser prove` issues, and
gated every promotion on the Lean-vs-Pilot differential comparison of the
package's tests.

[observed] **Result.** `laser prove examples/key_encoder`: 134 obligations,
**5 proved-under, 129 unknown**, all five by `omega`, each with its exact
statement over the program term, its named assumptions (the loop condition
and invariants it uses, typed reads, the open frame and reachability
premises) and a kernel-checked concrete witness that its hypotheses can hold
together: the measures `8 - i`, `input.len() - offset` (twice) and `7 - i`
are non-negative, and `7 - i` cannot overflow. Nothing is proved
unconditionally; reachability, invariant establishment and preservation,
adequacy and the codec induction stay open.

[observed] **Review.** This is the lane where review mattered most. A
skeptical Fable reviewer regenerated the obligations and found the first
round's five proofs included one over-claim and one coincidence, and that
the tool could report a trap site proved while Pilot traps there (a loop
condition assumed after the body wrote its variables); Grok found condition
and body run on the same store. Round 2 fixed those; a second break attempt
got through again by a nested loop's back edge; round 3 made the rule
conservative (no enclosing-loop premise inside any nested loop, after any
write, or across any call). A third break attempt found a construct where
the Lean model and Pilot disagreed (a cast to a type alias) and that `prove`
never compared them; the follow-up fixed Pilot's cast, gated promotion on
agreement, and aligned two latent mismatches (index evaluation order, `i53`
shift width). A fourth break attempt could not produce a contradicted
promotion, but showed the agreement gate is weaker than it looks: the
comparison projects away return values and trap sites, and the model
compares ranges as always equal, so `laser verify` can report a false
`equal`. Those are filed and are the next semantics slice's first work.

[inferred] **What this is.** The proof experiment's honest starting point,
and a lesson about where the risk is: every unsound promotion came from the
obligation generator or the model, never from Lean, and every one was found
by a reviewer running programs, not by reading. What keeps contradicted
promotions out today is partly the gate and partly how little the tactics
can prove; as the ladder strengthens, the gate's projection has to become
exact first.

### Build 7 — 2026-10-24, the rung 5 author's native frictions (P64–P66)

[observed] **Scope.** From the rung 5 Laser author's diary (`lane-build7`,
Sol at xhigh; three rounds, the first resumed after a capacity error): the
native emitters stop copying where the value is dead (owned match payloads
consumed, `string.from_utf8` arguments transferred, live match subjects
borrowed with only the consumed binding cloned, guards given a shallow alias,
loop-body locals transferred), string templates and `bytes.slice` lower
natively (template holes by reference; a template that appends to its own
target reuses storage like `concat`), and a command-line argument capability
`caps.args.list()` exists across checker, Pilot (fakes, `laser run -- args`)
and both emitters, with `trap` in its effect row for non-UTF-8 arguments.

[observed] **Effect.** The historical copy pattern the author first hit (a
string field of an `inout` record passed to a read-only parameter in a loop)
runs 50× faster (324 → 6.4 ms); 1,000 record matches allocate 2,009 times
instead of 1,003,009; a 100-append template loop allocates 9 times instead of
200. The rung 5 program itself is unchanged at 130 ms (its author had already
restructured around the copies), with all 32 goldens on both emitters.

[observed] **Review.** Round 1: a fresh Fable reviewer, probing on Pilot, C
under the sanitizers and Rust, found a regression (any program keeping `Caps`
or `Args` inside a record, tuple, option or list no longer compiled in C),
a Pilot CLI panic on non-UTF-8 arguments, and two copy regressions; Sol found
a view returned through a borrowed match losing its scrutinee's fence (a
use-after-free in C). Grok produced only a preamble. Round 2 fixed all five;
the probing re-review found no correctness difference and two more copy
problems (guards cloning, template self-append quadratic), fixed in round 3.
730 tests on the tree merged with main.

[inferred] **What this is.** Most of the rung 5 Laser author's construction
cost was spent discovering compiler behavior a user should never see; this
build removes the instances found. The measure of it is the next fresh
author's diary, not a benchmark.

### Retrospective 3 — 2026-10-24, after rung 5 and Builds 4 to 7

[observed] Packet: [`0008-retro-03.panel-input.md`](reviews/0008-retro-03.panel-input.md).
Seats: [GPT](reviews/0008-retro-03.astra.md), [Claude](reviews/0008-retro-03.fable.md),
[Grok](reviews/0008-retro-03.grok.md); all three answered (Muse quota-exhausted).

**Q1, stop verdict: CONTINUE**, unanimous (Astra 80, Fable 80, Grok 64). The
first condition did not fire (index arenas are the idiomatic B-tree shape in
both languages); the language line is at or below the incumbents'. Agreed by
all three and adopted: (1) the runtime line was misread: "design-bound"
explains CPU, not memory; the Laser arm used a compact design and still took
28 MB against Zig's 10 MB with the same strategy, so rung 5's runtime line is
DEFER until the orchestrator measures resident bytes per record per arm, and
§9.6's third line now compares against the best incumbent arm on the rung,
with a written memory budget; (2) the construction reading is a hypothesis,
not a finding: the tooling set-aside carries a falling-trend requirement the
packet omitted (Laser tooling tags 7/16 at T4, 5/11 at rung 5: flat), so
every packet now reports the familiarity, tooling and language shares as a
series, and a post-build construction cost above 2× Rust's enters the verdict
as a product result (Grok's pre-registered threshold); (3) the maintenance win
is one unreplicated total on wall time, which tool latency confounds (Fable):
cost and turns become the primary maintenance measure, wall secondary.
Single-seat, adopted: seed at least one bug per rung in the thesis's domain
(a cursor used after invalidation, an omitted effect, a retention leak) and
record whether each arm's toolchain rejects it before a fixture fails
(Fable, Astra); T3 did not test C13, which stays open for a many-site record
change in rung 6's spec (Grok).

**Q2, next rung.** Unanimous: re-run rung 5's construction first, with fresh
authors on the post-Build-7 toolchain (Laser, and a fresh Rust control, as
Astra and Fable ask), pre-registered: the attribution to compiler gaps is
falsified if Laser's cost stays above 2× Rust's with tooling tags near half,
or the session is again spent around native copies or missing lowerings. Then
rung 6 (page store, write-ahead log, crash recovery) with Fable's pre-flight:
an in-house lane implements the frozen spec on the native path and fixes the
lowering gaps it hits before the fresh author runs, so the author's tooling
tags measure residual tooling. Ports wait.

**Q3, proof work.** Unanimous: make the agreement gate exact first (Astra 99,
Grok 86, Fable 80), which the semantics follow-up (exact comparison, full
observations, per-obligation coverage) has done and is under review; then,
Fable's extension adopted, a four-way differential (Pilot, C under the
sanitizers, Rust, Lean model) as the promotion gate and as CI for every
build, treating a rustc rejection of emitted Rust as a soundness failure of
the copy-elision proofs; then the exact2 lexer arm; tactics last.

### Rung 5 construction re-run — 2026-10-24, retrospective 3's pre-registered test

[observed] Fresh `claude-opus-5-5` authors on the frozen rung 5 spec, Laser on
the post-Build-7 toolchain (with `caps.args`), and a fresh Rust control. Both
pass all 16 public and 16 withheld fixtures and reproduce the benchmark.

| Construction | Laser trial 1 | Laser trial 2 | Rust trial 1 | Rust trial 2 |
|---|---|---|---|---|
| wall / cost / output tokens | 19 min / $4.74 / 83 K | 13 min / $3.51 / 63 K | 7 min / $1.36 / 32 K | 7 min / $1.44 / 33 K |
| CPU / peak RSS | 130 ms / 28 MB | 710 ms / 27 MB | 390 ms / 12 MB | 390 ms / 27 MB |
| frictions: language / tooling / lookup / prior clash | 2 / 5 / 1 / 3 | 5 / 2 / 3 / 1 | 1 / 2 / 1 / 0 | 1 / 2 / 2 / 0 |

[observed] **Against the pre-registration.** Laser's construction cost is
2.4× the Rust control's ($3.51 against $1.44; trial 1 was 3.5×). That is
above the 2× threshold, so construction cost enters the stop verdict as a
product result. The attribution to compiler gaps is partly confirmed and
partly falsified: the tooling share fell (5 of 11 to 2 of 11) and the
session was not spent on native copies, but the gap did not close, and the
second author's frictions are language-tagged: an `inout` argument beside a
read of the same root in another argument traps `E_ACCESS_CONFLICT` at run
time instead of being refused by the checker (the author hoisted reads into
locals, one runtime trap per discovery); `read_dir` refuses relative paths;
`List.remove` does not lower natively; `List<u8>` has no `to_bytes`; there
is no `u64` parse or format; `Caps.fake` and console output keep native tests
from running. Runtime: both Laser authors and the second Rust author land
near 27 MB while the first Rust author used 12 MB, so memory varies with the
author's design about as much as with the language; the second Laser author's
710 ms CPU (against the first's 130) is the same kind of spread. Resident
bytes per record were measured on the trial-1 arms: Laser 259, Rust 111,
Zig 83; part of Laser's is the whole-file read (Build 8).

[inferred] **Reading.** Two trials make the construction gap real at about
2.4 to 3.5× cost, and its cause now reads as a mix: native gaps (closing)
and a small set of language-surface frictions, of which one is a design
question (a statically detectable access conflict reported only at run
time). Build 9 takes the bounded ones; the access-conflict question is
whether the checker should refuse what Pilot would trap, which is the kind of
earlier detection the thesis claims.

### P43 revisited — 2026-10-24, two-phase argument reservations (decided, to implement)

[observed] The second rung 5 Laser author hit P43 repeatedly (`op_put(st,
st.fs[2])` with `inout st` traps at run time; the native trap carried no
location). Decision packet and seats:
[packet](reviews/0007-p43-argument-reservations.panel-input.md),
[GPT](reviews/0007-p43-argument-reservations.astra.md),
[Claude](reviews/0007-p43-argument-reservations.fable.md),
[Grok](reviews/0007-p43-argument-reservations.grok.md).

[observed] Astra B with A (86), Fable B with A (80), Grok A (74, conceding
B with A is the better long-term language if copies cannot carry aliases).
[inferred] **Disposition**, orchestrator under the operating rule, two seats
to one with the third's agreement on A: adopt **B with A**. An `inout`
argument's place is reserved when evaluated and its exclusive access
activates when the call begins; between reservation and activation, reads
(including transient read lends such as `ys.len()`) are allowed and copyable
results snapshot, while writes, moves and competing mutable reservations to
an overlapping place conflict at once; at activation, any read lend still
live on an overlapping place conflicts (Astra and Fable both rejected the
packet's "non-copyable lends still conflict" wording, which would refuse the
headline example). The checker refuses the decidable residue (overlapping
`inout`/`inout`, a lend live at the call, a write in a later argument) with a
fix-it, treating every projection of a reserved local as overlapping (Grok:
`inout t` overlaps `t.leaf[y]` for every `y`); Pilot traps the rest with a
location; the native emitters emit the same dynamic checks instead of refusing
calls whose overlap depends on run-time indices, so one program means one
thing on every target (Fable). B is a strict relaxation: no program that ran
under P43 changes behavior, only traps become successes. Grok's dissent,
recorded: the rule "exclusivity starts when the argument is evaluated" is one
sentence, B opens a window agents will probe, and Rust's two-phase borrows
are a standing source of mistakes. To be recorded as LLP 0007 P69 by the
implementing lane, pending ccheever's ratification.

### Build 5d — 2026-10-24, the differential tester made exact

[observed] **Scope.** Retrospective 3's first proof-work priority, unanimous:
make the agreement gate exact before widening anything. The lane
(`lane-semantics-5`, Sol at xhigh; three rounds, one restart after a capacity
error) made the model's value comparison total (ranges added; no fallback to
equal), added each test's final result, trap span, assertion identity, the
failing conjunct of `&&`/`||` assertions and contract/refinement operand
pairs to both observations, compared float operands by bits, built Lean
prerequisites inside the tests (a fresh checkout's `cargo test --workspace`
now passes), and replaced `laser prove`'s package-wide gate with
per-obligation coverage: a site counts only if Pilot performed its operation,
loop-body obligations need a back edge, property goals need every source
function they mention to have run, and replayed counterexamples say so.

[observed] **Review.** A first break attempt found the false `equal` the
retrospective named; a second, against the fixed comparator, confirmed one
more (a NaN's sign lost in assertion evidence compared as text) and four
coverage gaps that only weak tactics kept harmless; all fixed with
regressions. The landing gate then caught a detached task thread panicking
during scheduler teardown (a coverage write after the world was handed back);
round 3 fixed it and made the scheduler and instance harnesses fail on any
task-thread panic. Making the comparison exact surfaced divergences that had
been hidden: **D3**, Pilot rejecting equality of identical ranges (a Pilot
bug, filed), and **D4**, NaN propagation (Pilot keeps a NaN's sign through
arithmetic, the model canonicalizes it; the specs do not pin it), both
recorded, not decided. Corpus: 371 inputs, 110 equal packages, 4 divergent,
0 harness errors; the key encoder keeps its five proved-under obligations.

[inferred] **What this is.** The tester is now the instrument the loop
wanted: it found divergences the inexact comparison had been calling equal.
The four-way differential (adding C under the sanitizers and the Rust
emitter) is the next step on this line.

## 11. Panel review and disposition — 2026-10-23

[observed] The first draft went to the panel the day it was written. Astra
(`gpt-6-astra`, max) and Fable (`claude-fable-5-1`, xhigh) sat; Grok
(`grok-4.7`) could not start because the CLI was signed out, and Muse
refused the skill's model id and then reported its subscription quota
exhausted until 2026-10-26. The packet and both responses are under
`llp/reviews/0008-improvement-loop.*`. The Fable seat is of the author's
family, run as a fresh process on the frozen packet alone; its findings are
weighed as one family's, and the two seats' agreement is one GPT–Claude
agreement, not three families'. Stated confidence that ten rungs as drafted
beat ten ad hoc iterations: 78 and 60.

| # | Finding | Seats | Disposition |
|---|---|---|---|
| 1 | The draft measured fresh construction; the targets depend on changing and composing existing code, which is where LLP 0001.017's central risk and Laser's claimed advantages both live | Both | Adopted. Change tasks on existing programs are the primary authoring signal (§3.1, §3.3); construction ratios are descriptive (§3.2, §6.1) |
| 2 | Cross-rung ratios cannot attribute movement to a language change when the program, author, and toolchain all move; one author per arm adopts and reverts on noise | Both | Adopted. A fixed reference set decides adoption (§6.1); three trials when an authoring metric decides; mandatory re-authoring for authoring claims (§3.9); capability evidence reported separately |
| 3 | Differential agreement is too weak an oracle: same-model authors share misreadings, and identical outputs hide different retention, cancellation, and recovery behavior | Astra | Adopted. Withheld fixtures, property tests, fault and crash schedules in the acceptance relation, incumbent tests through the shadow pipe; differential testing kept as a defect finder (§3.4) |
| 4 | The signal is the training-data gap, and the bounded bin would file Laser down to a Rust a Rust-trained model expects | Fable | Adopted. Friction is classified before it can motivate a change, and only expressiveness-class evidence can motivate a language rule (§3.6); §2 names the fixed point so the loop watches for it |
| 5 | A rung's budget (hours to a day) cannot contain a language feature (a multi-lane build day each in LLP 0007), so measurement is what gets starved; Pilot-versus-compiled ratios say nothing about the design | Fable | Adopted. Two cadences: rungs measure on the implemented subset, builds grow it from a queue the rungs order (§3, §4); performance is native with Pilot on its own line (§3.5) |
| 6 | The draft superseded confirmed decisions without saying so (the design-document freeze; the application slice first beside the Rust-shaped slice) and had no condition under which it concludes its premise is false | Fable | Adopted. Rungs 0–2 are the v0.1a plan (§5); both §1.2 stop conditions are a required retrospective output and can end the loop (§9.5). The freeze conflict is named below for ccheever |
| 7 | The loop only adds; no kept metric penalizes language, library, spec, or compiler size | Fable | Adopted. A size vector is a kept metric under the no-silent-regression rule; each candidate names what it displaces; retrospectives carry a removal packet (§6.2) |
| 8 | A simpler shape: the diary, fixtures, and measuring script bolted onto the confirmed v0.1a plan, with the ladder added once rung 1 shows the diary signal is attributable | Fable | Adopted in part. Rungs 0–2 are exactly that; the exploratory ladder waits for the first retrospective (§5). The bins and the per-rung panel stay, because the user asked for the panel to review proposed changes and the bins are what keep it to directional ones |

### Second pass — 2026-10-23

[observed] After ccheever's confirmations, the revised document went back to
the panel. Astra (max) and Fable (xhigh) sat; Grok (`grok-4.7`, xhigh) was
signed back in by ccheever and sat on a second attempt, after its first run
in plan mode exited on a shell command a headless session could not
approve; Muse remained quota-exhausted. The three responses are under
`llp/reviews/0008-improvement-loop.panel2-*.md`. Stated confidence that ten rungs as
revised beat ten ad hoc iterations: Astra 85, Fable 68 (about 80 with its
three findings addressed), Grok 58. All three found the cadence split, the
withheld fixtures, the size vector, and rungs 0–2 sound, and all three
found the same flaw in the success rule. Dispositions:

| # | Finding | Seats | Disposition |
|---|---|---|---|
| 9 | Adoption gated on a reference-task ratio moving rejects real progress (a crash-recovery fix, a new capability, a build that unblocks a target) and, at affordable trial counts, either reverts on noise or is decorative; the deterministic signal the spec already defines (the §1.2 symptoms) was used only to classify friction | All three | Adopted. Adoption is split from credit with five grounds (§3.9); the expressiveness symptom count is a kept metric with a target of zero and the adoption test for language changes (§6.1); authoring ratios are credit, measured in batches at retrospectives with trial counts sized from the recorded spread (§3.3, §9.5); re-authoring leaves the rung's critical path; a reference plateau alone forces nothing |
| 10 | The inherited second stop condition fires on the familiarity gap at the first retrospective or is waived by the author's own family; it would also read a teaching example against a production module, and read Pilot as the ceiling | Fable, Grok | Adopted. §9.6 restates it on the §4.8 attribution lines, replaces "ceiling advantage" with the §8.3 native-within-budget criterion, pre-registers deferral when more than half of repair turns are familiarity, makes that share its own stop condition, and sends the verdict to the panel |
| 11 | Six of ten rungs sit between builds whose order is already known and steer nothing; rungs 8–9 pull v1/M3 deferrals in as if they were queue reorderings | Fable | Adopted. Event-driven cadence after rung 3: consecutive builds, each preceded by a one-author probe, full rungs on events (§3, §4, §5); the rung 8–9 builds are directional and go to the panel with the return conditions (§4) |
| 12 | The authoring statistic does not measure the language: the corpus's own learnability pilot (124 trials) and repair study (24 sessions, a grader artifact) show three trials cannot find an effect of the size expected, and the box's load moves wall-clock | Grok | Adopted. A calibration run publishes the noise band before any authoring ratio can adopt, revert, or stop (§3.3); until an effect clears it, authoring stays in the diary and the attribution counts |
| 13 | The "over budget" and "index plumbing" symptoms have no denominator until the §7.0 copy budget exists, so a designed stored view could be scored as a symptom | Grok | Adopted. The §7.0 classification and copy budget per reference module are a rung 1 deliverable; those two classes are candidates, not counts, until a module has them (§6.1) |
| — | Below the bar: snapback4's location; migration of reference programs under adopted changes; the rung budget | Fable | Fixed in text: the checkout path is named; migration is a counted change task (§3.9); the budget note in §10 records why a rung now fits |

[inferred] One confirmed decision this RFC touches and does not change:
[LLP 0001.018 §10](0001.018-laser-v0-implementation.spec.md#10-decisions-confirmed-by-ccheever)
freezes **new design documents** until the v0.1a slices execute. This RFC
is a new document, requested by ccheever on 2026-10-23, that proposes
process and sequencing and no language design; its ladder begins with the
v0.1a slices themselves. The author reads it as outside the freeze's
intent, which targets speculative subsystem documents, and asks ccheever to
confirm or exempt it explicitly rather than by implication.

## 12. Open questions

[inferred] Resolved by ccheever on 2026-10-23: the freeze exemption, Zig,
budgets, rung order, author-family inclusion (§10). Still open, for the
loop to answer with evidence and for ccheever to veto:

- Whether the trial counts the retrospective batches can afford will ever
  resolve an authoring effect of a few percent, or whether authoring credit
  stays qualitative (diaries and attribution counts) for the life of the
  loop.
- Whether the symptom count can be taken mechanically from the `storage`
  and `access` queries alone, or needs a reader, which would make it
  slower and less deterministic than §6.1 assumes.
- Whether the panel skill's Muse seat should name the configured default
  model (`muse-wonder-full-1.0`), since the id it names is refused, and
  whether a Grok seat should run in `dontAsk` mode by default, since plan
  mode exits on the first shell command.
