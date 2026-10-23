You are one reviewer on a panel. Do not spawn agents, clone anything, run remote
commands, or edit files. Read only. Your working directory is the Laser language
design repository (a git checkout); you may read files in it.

This is the second pass on llp/0008-improvement-loop.rfc.md, an RFC for an
open-ended improvement loop for the Laser language toward six target programs
(exact2, snapback4, a SQLite-replacement database, a game engine, TigerBeetle, an
AOT TypeScript compiler). The first pass (two seats, GPT and Claude, blind) found
that the draft measured fresh construction while the targets depend on changing
existing code; that cross-rung ratios could not attribute movement to a language
change; that differential agreement was too weak an oracle; that a rung's budget
could not contain a feature build; that the ladder conflicted with confirmed
sequencing decisions and had no stop condition; and that the loop only added.
The revised document below adopts all of it: change tasks on existing programs
are the primary signal; a fixed reference set decides adoption; measurement and
build-out run on separate cadences; withheld fixtures and observed lifecycle
behavior join the oracle; size is a kept metric; the stop conditions of LLP
0001.018 §1.2 are a required retrospective output; rungs 0–2 are the v0.1a plan.
ccheever has since exempted the document from the design-document freeze and
asked the loop to start after this pass, so the useful answer now is whether the
revised direction has a fundamental flaw or a materially simpler shape, not
whether details could be polished; implementation will surface those.

Context you may read: llp/0007-v0-implementation.plan.md (what exists today),
llp/0001.018-laser-v0-implementation.spec.md §1.2, §7, §8, §10 (the stop
conditions, slices, build order, and confirmed decisions the loop runs on),
llp/0001-fire-language-design.rfc.md Part 8, llp/0001.017-remaining-design-weaknesses.research.md,
rules/RULES.md and rules/NOT-DOING.md, the two first-pass reviews under
llp/reviews/0008-improvement-loop.{astra,fable}.md, and the panel and orchestrate
skills in .claude/skills/.

Report only fundamental issues with the revised direction: a load-bearing
assumption that does not hold, a materially simpler design that does the same
job, a constraint that breaks it, a way the loop as written would optimize the
wrong thing or fail to converge. At most three, most serious first. For each: the
issue, why it is fundamental, and what you would do instead. If you have no
fundamental concerns, say so; that is a useful answer. End with your confidence
(0–100) that this loop, run competently for ten rungs, would leave Laser
measurably closer to the six targets than ten rungs of the ad hoc iteration LLP
0007 records.

----- BEGIN DOCUMENT -----
<a id="llp-0008-improvement-loop"></a>

# LLP 0008: The improvement loop

**Type:** RFC
**Status:** Draft
**Systems:** Language, Compiler, Pilot, Sunfish, Interop, Repository
**Author:** Claude (Fable 5.1); requested by ccheever
**Date:** 2026-10-23
**Revision:** Claude (Fable 5.1), 2026-10-23, after the first panel pass (two seats): change tasks on existing programs become the primary authoring signal; a fixed set of reference tasks separates comparative improvement from capability progress; measurement and build-out run on separate cadences; the oracle gains withheld fixtures and observed lifecycle behavior; a size vector joins the kept metrics; the stop conditions of LLP 0001.018 §1.2 become a required retrospective output; the first three rungs are the v0.1a plan.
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
score, and they are the only numbers that decide whether a change is
adopted. The exploratory programs that climb toward the six targets produce
capability evidence and diaries, not the score.

[inferred] Seven things are fixed while the loop runs, and everything else
is revisable by the loop itself (§9): measurements are observed or absent,
never estimated; the Laser author never sees what a user would not have;
every defect becomes a fixture; no kept metric regresses silently, and size
is a kept metric; the stop conditions of [LLP 0001.018 §1.2](0001.018-laser-v0-implementation.spec.md#12-the-stop-condition-applied-where-it-can-fire)
are evaluated at every retrospective and can end the loop; the repository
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
reason for the rung to build the feature.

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

When the authoring metrics of a change task are to decide adoption, each
arm is authored at least **three times** by different authors (rotating the
family within the rung where budget allows), and the spread is reported
with the median. One author per arm is a diary, not a measurement.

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
scope. One pass; a second only if the first changed direction. The packet
and each seat's response are recorded under `llp/reviews/0008-rung-NN.*`,
never summarized into one. The panel does not see the other bins.

### 3.8 Make the bug and bounded changes

Bug and bounded changes land in the rung, following the `orchestrate`
skill: small chunks, two blind code reviews from different families, three
fix rounds then descope. Each change that implements a specified rule
carries an `@ref` to the section; when the code decides what the spec left
open, the spec is amended in the same change, as LLP 0007 did with P1–P38,
and the policy numbering continues from the last decision LLP 0007 records.
Directional changes that survive the panel and ccheever's veto window land
in the next build (§4), not in the rung.

### 3.9 Re-measure and decide

The **reference tasks** (§6.1) are re-run on the changed toolchain; the
whole ladder so far is re-run as a regression. The rung's changes are
**adopted** when every existing test and fixture passes, the review findings
are dispositioned, no kept metric moved against Laser beyond its noise band,
and a targeted metric moved toward the incumbents on a reference task.
Runtime and size metrics attribute cleanly, because the program is
unchanged. An **authoring** claim attributes only through re-authoring: when
a rung's changes touch the language or library, the affected reference
change tasks are authored again, same spec, same model, same number of
trials, before and after. Re-authoring is mandatory for an authoring claim
and optional otherwise.

Adopted changes merge to `main` and are pushed. A change that regresses a
kept metric is reverted, or accepted with the regression named in the rung
record and a reason; a silent acceptance is a process defect.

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

A build ends the way a rung does: the reference tasks and the ladder re-run,
the size vector measured, no silent regression, the spec amended alongside
the code, pushed or reverted. A build's success is measured by the next
rung: the programs it was meant to unblock get written.

[inferred] Today's queue, from LLP 0007's status and before any rung has
run: native lowering of records (done in part), objects and reference
counting, generics, closures, async and the host interface, `Caps` fakes
in native tests, debug-line mapping; then Sunfish caching and the evidence
record (v0.1b). Rung evidence reorders this; it does not add to it without
passing through §3.6.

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

| Rung | Program and change set | Serves | Arms | Builds it may need first |
|---|---|---|---|---|
| 0 | Baseline: the five examples measured on Pilot and native; the measuring script; the key encoder re-authored by a fresh agent from the README alone; the language guide written from that author's lookups | All | Rust | None |
| 1 | The subscription slice as the application reference task: change tasks (feature, seeded bug, schema evolution) on `examples/subscription` and on its TypeScript incumbent in snapback4 and exact2 with inexpensive tooling improvements; the behavioral review on each change. This is [§7.3](0001.018-laser-v0-implementation.spec.md#73-the-agent-loop-comparison) and [§7.4](0001.018-laser-v0-implementation.spec.md#74-the-behavioral-review-experiment) on the first slice | exact2, snapback4 | TS | Possibly none; the slice runs today |
| 2 | The Rust-shaped parser slice: exact2's lexer, one parser production family, its AST with spans into a retained buffer, and the symbol table, with the Rust tests as fixtures, as [§7.1](0001.018-laser-v0-implementation.spec.md#71-the-slices) specifies; the first stop condition of §1.2 evaluated on it; change tasks against the Rust incumbent | AOT TS, exact2, database | Rust | Stored relationships, retained cursors, several simultaneous borrows; native records and enums |
| 3 | **Retrospective** (§9.5), then the exact2 data module and field-evolution change tasks on `examples/data_module` and `examples/field_evolution` against the incumbent seam | exact2 | TS | None expected |
| 4 | In-memory data structures from scratch: a B-tree with cursors, a sorted-run merge, an open-addressing hash table, an arena with reset | Database, TigerBeetle | Rust, Zig | Generics over element types; `inout` through containers natively |
| 5 | The application slice grown: optimistic retained state, a schema-checked decoder, a typed query layer shaped like Quarry, on Pilot and native | exact2, snapback4 | TS, Rust | Native objects and reference counting; async |
| 6 | **Retrospective**, then the page store with a write-ahead log and crash recovery, as [LLP 0001.009 §3](0001.009-sqlite-and-embedded-databases.rfc.md#3-first-experiment-and-acceptance-criteria) specifies, with crash schedules in the oracle | Database | Rust, Zig | Storage capabilities natively; fallible allocation |
| 7 | A TypeScript type-checker subset and emitter for a strict profile, over real files; Laser's own compile time on it | AOT TS | Rust, TS | Whatever rung 2 left unsupported, at scale |
| 8 | A deterministic state machine over fixed memory with a fault-injecting simulation harness, as [LLP 0001.008 §4](0001.008-tigerbeetle-systems-fit.rfc.md#4-evaluation-plan-and-falsifiers) asks | TigerBeetle | Rust, Zig | No allocation after startup; buffer leases; explicit completions |
| 9 | **Retrospective**, then a headless game simulation: ECS storage, a fixed tick, deterministic math, a scoped job system, a replay test | Game engine | Rust, Zig | Scoped jobs; later an FFI boundary to a renderer |
| 10 | A SQL front end and executor over rung 6's page store, against SQLite on the same queries | Database | Rust, Zig | The embedding boundary |
| 11+ | Ports of real modules from `exact2` and `snapback4`, the repositories beside this one, behind their existing tests, through the shadow pipe of decision 37 | exact2, snapback4 | The incumbent module | Interop and migration tooling: M4 |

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
once per toolchain of theirs, not per rung. Only reference-task movement
decides adoption (§3.9).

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
| Change tasks | completion; escaped defects against withheld tests; repair turns by attribution; wall-clock; tokens and dollars; behavioral-review detection rate and effort | Ratio → below 1.0; detection → higher |
| Construction | wall-clock to green and to done; rounds; tokens and dollars | Descriptive only |
| Quality | withheld-fixture and differential defects per arm; defects the checker caught before run; defects found only by review | Fewer, and more caught statically |
| Size | prelude items, diagnostic codes, grammar productions, spec words of LLP 0001.002–0001.004 and 0001.018, compiler lines | No growth without a named displacement or a recorded justification; never a silent regression |
| Ergonomics | the rubric of §6.3 | Advisory |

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
| Change-task authors | Three trials per arm when the metric decides adoption, rotating the family within the rung | The spread is the measurement; rotation estimates the family effect instead of confounding it with the rung |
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
   no kept metric regresses silently, and size is a kept metric; the stop
   conditions of §9.5 are evaluated at every retrospective; the rules in
   `rules/` hold, including the 60-second gate and three fix rounds; and
   every decision made without asking is in the status log where ccheever
   can veto it.
4. A dropped metric's history stays in the ledger as retired.
5. Every third rung is a **retrospective** before the next program is
   chosen. It must answer, in the status log: did the reference-task ratios
   move, and did the changes the loop predicted would move them do so; is
   the friction signal attributable (do re-authored tasks move when the
   language changes and hold still when it does not); is the ladder still
   pointed at the six targets; is the loop's overhead per rung acceptable;
   what the removal packet deletes; and **whether either stop condition of
   [LLP 0001.018 §1.2](0001.018-laser-v0-implementation.spec.md#12-the-stop-condition-applied-where-it-can-fire)
   has fired**: the Rust-shaped slice needing pervasive `unsafe`, index
   plumbing, over-budget copies, or trusted adapters, which sends the
   memory model back to design before any further build; or the incumbent
   control arms with cheap tooling matching Laser on completion and wall
   time with no ceiling advantage on the Rust-shaped slice, which means
   improving the incumbents is the better investment and the loop reports
   that to ccheever as its recommendation to stop. A retrospective that
   finds no reference ratio improved in three rungs changes the process,
   not the effort.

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
extended; rungs run in ladder order with rung 11 not pulled forward until
rung 5 has shown native objects on the application slice; the compiler's
main author family (Claude) may sit as a construction author only when the
rung's spec touches nothing that family built in the preceding build, and
is always eligible for change tasks, where familiarity with the compiler's
internals does not help an author who sees only the program.

[observed] No rung has run; the second panel pass is recorded in §11 and
rung 0's record follows it here.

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

[inferred] One confirmed decision this RFC touches and does not change:
[LLP 0001.018 §10](0001.018-laser-v0-implementation.spec.md#10-decisions-confirmed-by-ccheever)
freezes **new design documents** until the v0.1a slices execute. This RFC
is a new document, requested by ccheever on 2026-10-23, that proposes
process and sequencing and no language design; its ladder begins with the
v0.1a slices themselves. The author reads it as outside the freeze's
intent, which targets speculative subsystem documents, and asks ccheever to
confirm or exempt it explicitly rather than by implication.

## 12. Open questions

[inferred] For ccheever:

- Whether this document is exempt from the design-document freeze of
  LLP 0001.018 §10, as §11 argues, or waits.
- Whether the loop may install Zig for the systems comparison arms (Bun is
  present; Zig is not).
- Whether the per-rung and per-build budgets should be a dollar cap, a
  wall-clock cap, or both, and at what level. Three trials per arm on the
  change tasks roughly triples the authoring cost of a rung; the
  retrospective reports the loop's overhead so this can be revisited.
- Whether rung 11 may begin before rungs 7–10, since exact2 and snapback4
  are the named products and the systems rungs serve the other four
  targets.
- Whether the rotated author families should include the model that wrote
  most of the compiler, or whether that seat is excluded as not fresh
  enough.
- Whether the panel skill's Muse seat should name the configured default
  model (`muse-wonder-full-1.0`), since the id it names is refused, and
  whether to sign the Grok CLI back in before rung 0.

----- END DOCUMENT -----
