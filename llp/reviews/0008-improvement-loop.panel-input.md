You are one reviewer on a panel. Do not spawn agents, clone anything, run remote
commands, or edit files. Read only. Your working directory is the Laser language
design repository (a git checkout); you may read files in it.

The document below is a Draft RFC, llp/0008-improvement-loop.rfc.md. It proposes
an open-ended improvement loop for the Laser language: author progressively more
substantive programs in Laser and in comparison languages (Rust, Zig, TypeScript)
blind and in parallel from one spec, run them differentially, keep authoring
diaries, measure performance and authoring cost, turn the evidence into changes,
panel the directional ones, adopt what survives re-measurement, and let the loop
revise its own process within stated invariants. The six target programs the
language must become great for are exact2, snapback4, a SQLite-replacement
database, a game engine, TigerBeetle, and an AOT TypeScript compiler.

Context you may read: llp/0007-v0-implementation.plan.md (what exists today and
how it was built), llp/0001-fire-language-design.rfc.md Part 8 (the milestone
ladder this loop would run), llp/0001.017-remaining-design-weaknesses.research.md
(the ranked risks), rules/RULES.md and rules/NOT-DOING.md (the process budgets
and scope fence the loop must respect), and the panel and orchestrate skills in
.claude/skills/.

Report only fundamental issues: wrong problem, wrong approach, a load-bearing
assumption that does not hold, a materially simpler design that does the same
job, a constraint that breaks it, a way the loop as written would optimize the
wrong thing or fail to converge. At most five, most serious first. For each: the
issue, why it is fundamental, and what you would do instead.

Do not report nitpicks, naming, edge cases, or details that running the first
rung will surface. If you have no fundamental concerns, say so; that is a useful
answer. End with your confidence (0–100) that this loop, run competently for ten
rungs, would leave Laser measurably closer to the six targets than ten rungs of
the ad hoc iteration LLP 0007 records.

----- BEGIN DOCUMENT -----
<a id="llp-0008-improvement-loop"></a>

# LLP 0008: The improvement loop

**Type:** RFC
**Status:** Draft
**Systems:** Language, Compiler, Pilot, Sunfish, Interop, Repository
**Author:** Claude (Fable 5.1); requested by ccheever
**Date:** 2026-10-23
**Related:** LLP 0007, LLP 0001, LLP 0001.006, LLP 0001.008, LLP 0001.009, LLP 0001.012, LLP 0001.017, LLP 0001.018, LLP 0006.040, LLP 0003.016, LLP 0003.017
**Implementer:** unassigned; this document proposes the process, and the first rung starts only when ccheever says so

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

[inferred] The loop is a program whose state is the repository. Each
iteration, a **rung**, authors one program from a **ladder** that climbs
toward the six targets, in Laser and in comparison languages, blind and in
parallel, from one shared specification. Differential testing between the
arms is the correctness oracle; the diaries and the measurement ledger are
the evidence; the gap between the Laser arm and the best incumbent arm on
each kept metric is the score. A rung ends by turning that evidence into
changes, adopting the ones that survive review and re-measurement, and
recording the rung in this document's status log. A fresh orchestrator starts
every rung from the repository, not from an accumulated conversation, so the
loop is restartable and its context does not grow without bound.

[inferred] Six things are fixed while the loop runs and everything else is
revisable by the loop itself (§9): measurements are observed or absent,
never estimated; the Laser author never sees the corpus a user would not
have; every defect becomes a fixture; no kept metric regresses silently; the
repository rules hold; and ccheever can veto any decision from the status
log. The loop should expect to revise its own ladder, scoring, and routing
within the first three rungs, and this document says how.

## 1. Motivation

[observed] After three build days Laser has a checker, Pilot, a first native
path for one program's subset, 566 workspace tests, and five examples, each
under 150 ms ([LLP 0007](0007-v0-implementation.plan.md#first-native-path--2026-10-22)).
The programs that exist were written by the agents who wrote the compiler,
with the whole corpus in context. Nothing yet measures what a user with the
README and the error messages experiences, and nothing compares a Laser
program to the same program in the language it is meant to replace.

[observed] [LLP 0001.017](0001.017-remaining-design-weaknesses.research.md)
ranks the open risks: ownership and generic composition, everyday data
APIs, ordinary runtime and compilation costs, failure containment, and the
unproven agent advantage. [LLP 0001.016](0001.016-prior-art-integration.rfc.md)
preserved a negative result on agent efficiency. [LLP 0006.040](0006.040-language-model-codesign.rfc.md)
proposes designing the language against models as well as people. All three
ask for the same instrument: real programs, authored under realistic
conditions, measured against incumbents, repeatedly.

[inferred] The milestone ladder of [LLP 0001 §8.2](0001-fire-language-design.rfc.md#82-milestones-and-falsifiers)
is a sequence of experiments; this RFC is the engine that runs them. M1 is
done for the slice; M2 and M3 are partly started by the native path; the
six targets are M3–M5 workloads. The loop replaces "pick the next milestone"
with "pick the next program the evidence says we cannot yet write well."

## 2. The six targets and what each demands

[inferred] The targets are different shapes, which is the point: a language
tuned to one shape will show it on the others.

| Target | Shape | Covering design | What a rung toward it exercises |
|---|---|---|---|
| exact2 | Application: retained state, subscriptions, decode/validate contracts, a web and native host | [LLP 0003.016](0003.016-exact2-contract.research.md), [LLP 0001 §8.1](0001-fire-language-design.rfc.md#81-workload-inventory-and-replacement-boundary) | Objects and callbacks, async, JSON and schema codecs, the agent repair loop on application code |
| snapback4 | Application plus a typed query layer (Quarry) and generated TypeScript | [LLP 0003.017](0003.017-snapback4-quarry.research.md), [LLP 0003.021](0003.021-quarry-types-and-generated-typescript.research.md) | Generic data APIs, code generation, two hosts for one semantics |
| SQLite replacement | Systems: pages, B-trees, cursors, WAL, crash recovery, embedding | [LLP 0001.009](0001.009-sqlite-and-embedded-databases.rfc.md) | Disjoint access, fallible allocation, `bytes`, storage capabilities, native throughput |
| Game engine | Systems: ECS, fixed tick, deterministic math, scoped jobs, reload, GPU interface | [LLP 0001.006](0001.006-game-and-engine-workloads.rfc.md) | Aggregates and disjoint mutation, frame-boundary restrictions, FFI to a renderer |
| TigerBeetle | Systems: fixed memory, operating phases, buffer leases, explicit completions, simulation | [LLP 0001.008](0001.008-tigerbeetle-systems-fit.rfc.md), [LLP 0003.011](0003.011-tigerbeetle-tiger-style.research.md) | No allocation after startup, deterministic simulation of production code, binary contracts |
| AOT TypeScript compiler | Compiler: lexer, parser, checker, emitter, a guest heap, high throughput | [LLP 0001.012](0001.012-aot-typescript-runtime.rfc.md), [LLP 0003.001](0003.001-bun-and-aot-typescript.research.md) | Large sum types, pattern matching, arenas and interning, string handling at scale, compile speed of Laser itself |

[observed] Exposé stays in the goal set under
[NOT-DOING](../rules/NOT-DOING.md#scope-extension--expos%C3%A9-2026-10-20); the
systems rungs (fixed memory, leases, I/O boundaries) serve it without a
rung of its own. [inferred] This RFC adds no target and removes none.

## 3. One rung

[inferred] A rung is the unit of the loop. It has nine steps; the orchestrator
may merge or skip a step for a rung and must say so in the rung record.

### 3.1 Choose the program

Take the lowest unclimbed rung of the ladder (§4) whose prerequisites the
implementation meets, or whose missing prerequisites are the features the
rung is meant to force. Write `SPEC.md`: the program's behavior, its inputs
and expected outputs as fixtures, the performance workload (sizes, iteration
counts), and the acceptance tests every arm must pass. The spec names no
language. It is frozen before any arm starts, and a spec change after that
restarts the rung's arms.

### 3.2 Author the arms, blind and in parallel

The **Laser arm** is authored by an agent with a fresh context, given only
what a user has: the README, the language guide and why pages `laser`
ships, `laser --help`, the examples, and the spec. It never sees `llp/`,
`crates/`, or this document. It is told to keep a diary (§5). Its model and
effort are recorded; the family rotates across rungs (§7) so the language is
not tuned to one model's priors.

The **comparison arms** are authored by agents of the same model and effort
as the Laser arm, from the same spec, at the same time, blind to each other.
Rust is always written: it is the incumbent being replaced and the native
emitter's own target. Zig is written for systems-shaped rungs (database,
TigerBeetle, engine); TypeScript under Bun for application-shaped and
compiler-shaped rungs. A rung may carry all three when it sits on a shape
boundary. Each arm records the same diary fields and the same authoring
metrics.

Each arm stops at **green**: all acceptance tests pass. Then one bounded
pass, same budget for every arm, to make it idiomatic and fast. The two
checkpoints are measured separately; the gap between them is itself a
finding about how much the language makes the first draft fast.

### 3.3 Run, differentially

Every arm runs the same fixtures. Outputs are compared byte for byte, and
the performance workload is compared on its declared result. A disagreement
is a defect in at least one arm; the orchestrator finds which and records
it. A defect in the Laser arm that the checker should have caught becomes a
negative conformance fixture; one the diagnostics made hard to find becomes
a diagnostics issue. Fixtures outlive the rung.

### 3.4 Measure

The ledger (§6) gets one line per measurement. Performance: wall, CPU, peak
resident memory, binary size, and compile time, for Pilot and for each
native emitter, and for each comparison arm, interleaved on the same box in
the same hour, reported as medians of at least five runs with the load
average recorded. Authoring: wall-clock to green and to done, tokens and
dollars per arm from the CLI's own usage output (§6.2), number of
check-or-run rounds, and the count of distinct diagnostics hit. Ergonomics:
a rubric scored by a grader of a model family that authored none of this
rung's arms, from the code and the diaries (§6.3).

### 3.5 List the changes

The orchestrator reads every diary, every differential defect, every
diagnostic hit, and the measurements, and writes the rung's change list in
`CHANGES.md`: one line per candidate, with the evidence that motivates it and
the metric it should move. Candidates are sorted into three bins.

| Bin | Examples | Who decides |
|---|---|---|
| Bug | Wrong behavior, a crash, a diagnostic that lies, a copy the profile shows is accidental | Fix in the rung; no panel |
| Bounded improvement | A library function, a diagnostic's wording and fix hint, a formatter rule, a representation change behind the same semantics, a feature already specified in LLP 0001.002–0001.004 or 0001.018 that the next rung needs | The orchestrator, above 80% confidence, logged as decided without asking |
| Directional | A new language rule, a change to a confirmed decision of [LLP 0001.018 §10](0001.018-laser-v0-implementation.spec.md#10-decisions-confirmed-by-ccheever), a new dependency, removing something, an item on the NOT-DOING list, a change to this loop's invariants | The panel (§3.6), then ccheever at the next digest; invariants and §10 decisions need ccheever |

### 3.6 Panel the directional changes

The directional bin goes to the panel as one packet, in the `panel` skill's
scope: wrong problem, wrong approach, a load-bearing assumption that fails, a
simpler shape. One pass; a second only if the first changed direction. The
packet and each seat's response are recorded under `llp/reviews/0008-rung-NN.*`
as the `llp-review` convention requires, never summarized into one. The
panel does not see the bug and bounded bins; it would spend its attention on
them.

### 3.7 Make the changes

Implementation follows the `orchestrate` skill: lanes on warm worktrees, one
model per lane chosen for the task (§7), small chunks at high effort, two
blind code reviews from different families on each diff, three fix rounds
then descope. Every change that implements a specified rule carries an
`@ref` to the section it implements, and the spec section is amended in the
same change when the code decides something the spec left open, as LLP 0007
did with P1–P38. The policy numbering continues from the last decision LLP 0007 records.

### 3.8 Re-measure and decide

The same Laser program is re-run unchanged on the changed toolchain, and the
whole ladder so far is re-run as a regression. The rung's changes are
**adopted** when every existing test and fixture passes, the review findings
are dispositioned, no kept metric moved against Laser beyond its noise band,
and either a targeted metric moved toward the incumbents or the change is a
planned feature whose test is the next rung. Adopted changes merge to
`main` and are pushed. A change that regresses a kept metric is reverted,
or accepted with the regression named in the rung record and a reason; a
silent acceptance is a process defect.

A rung may also **re-author**: once the changes land, a fresh Laser author
writes the program again from the same spec, and the before and after diary
and metrics are compared. This is the only direct measurement of whether
the authoring experience improved; it costs one more arm and is done when
the rung's changes targeted authoring rather than performance.

### 3.9 Record and hand off

The rung record is a section of this document's status log (§10): the
program, the arms and their models, the ledger summary as a table, defects
found and where they went, the change list and each item's disposition, the
panel's report, what was decided without asking, open questions for
ccheever, and the next rung chosen with a reason. The orchestrator's
conversation ends. The next rung begins from the repository.

## 4. The ladder

[inferred] A proposed first ladder, ordered by what each rung forces the
implementation to grow. The loop reorders, splits, and adds rungs as the
evidence says; it records every change to the ladder in the status log with
the reason. Rung 0 is the baseline. A rung's prerequisites are the
constructs or library the Laser arm will need and the implementation lacks
today; forcing them is the rung's purpose, and a rung whose author has to
stop at `E_UNSUPPORTED` is a finding, not a failure.

| Rung | Program | Serves | Arms | Forces |
|---|---|---|---|---|
| 0 | The five existing examples, measured, and the key encoder re-authored by a fresh agent from the README alone | All | Rust | Nothing; establishes the baseline and the first authoring diary |
| 1 | Bytes and text utilities: varint and CRC32, a JSON parser and printer that round-trips a fixture corpus, a log analyzer that groups and counts | All | Rust, TS | `bytes` and `string` at scale, error values, `HashMap`, iterators, the formatter |
| 2 | A lexer and recursive-descent parser for an expression language with a pretty-printer and an evaluator, then the same lexer over a TypeScript token corpus | AOT TS, exact2, snapback4 | Rust, TS | Large enums, nested matching, interning, arenas for ASTs, native lowering of records and enums |
| 3 | In-memory data structures from scratch: a B-tree with cursors, a sorted-run merge, an open-addressing hash table, an arena with reset | Database, TigerBeetle | Rust, Zig | Disjoint access, `inout` through containers, generics over element types, native memory layout |
| 4 | The page store with a write-ahead log and crash recovery, as [LLP 0001.009 §3](0001.009-sqlite-and-embedded-databases.rfc.md#3-first-experiment-and-acceptance-criteria) specifies, with crash schedules | Database | Rust, Zig | Storage capabilities, fallible allocation, retained cursors, the native path on real I/O |
| 5 | A deterministic state machine over fixed memory with a simulation harness that injects faults, as [LLP 0001.008 §4](0001.008-tigerbeetle-systems-fit.rfc.md#4-evaluation-plan-and-falsifiers) asks | TigerBeetle | Rust, Zig | No allocation after startup, operating phases, buffer leases, explicit completions, numeric contracts |
| 6 | A headless game simulation: ECS storage, a fixed tick, deterministic math, a scoped job system, a replay test | Game engine | Rust, Zig | Aggregates, frame-boundary restrictions, scoped jobs, later an FFI boundary to a renderer |
| 7 | An application slice: the subscription example grown into optimistic retained state with a schema-checked decoder and a typed query layer shaped like Quarry, on Pilot and native | exact2, snapback4 | Rust, TS | Objects and callbacks under native reclamation, codecs, generics in everyday APIs, the agent repair loop |
| 8 | A TypeScript type-checker subset and an emitter for a strict profile, over a corpus of real files | AOT TS | Rust, TS | Everything rung 2 forced, at scale; Laser's own compile time; the guest-heap model of LLP 0001.012 |
| 9 | A SQL front end and executor over rung 4's page store, compared against SQLite on the same queries | Database | Rust, Zig | Query planning data structures, the embedding boundary, throughput |
| 10+ | Ports of real modules from `exact2` and `snapback4`, the repositories beside this one, behind their existing tests | exact2, snapback4 | The incumbent module itself | The shadow pipe of decision 37, interop, migration tooling: M4 |

[inferred] The ladder deliberately alternates shapes so that no two
consecutive rungs tune the same part of the language. A rung is one
program, not a milestone; the loop should expect a rung to take between a
few hours and a day of wall-clock, and a rung that cannot reach green in its
budget is split.

## 5. The diary

[inferred] The diary is the loop's primary qualitative instrument, so its
form is fixed enough to compare across rungs and languages. Each arm's
author appends to `DIARY.md` as it works, never after the fact, with
timestamps. Entries are one of:

- **Friction**: what I tried, what happened, what I expected, what I did
  instead, and how long it cost. Every diagnostic hit is a friction entry
  quoting the diagnostic.
- **Lookup**: something I had to find out, where I looked, whether I found
  it. A lookup that failed is a documentation defect.
- **Surprise**: behavior that differed from what the code appeared to say,
  for good or ill.
- **Pleasure**: something the language made easier than expected. The
  loop must not only collect complaints; it needs to know what to keep.
- **Checkpoint**: green reached; done reached; with the command that
  proved it.

The author is told the diary is read by the people who build the language
and that specificity is the only thing that matters in it. Authors are not
told what the loop will do with the diary and are not asked to propose
language changes; proposals come from the orchestrator reading all arms'
diaries together, so a Laser friction entry can be checked against whether
the Rust author hit the same wall.

## 6. Measurement and scoring

### 6.1 The ledger

Each rung directory holds `measures.jsonl`, one JSON object per
measurement, appended by the measuring script and never edited by hand.
Fields: rung, arm, language, toolchain commit, target and emitter, metric,
value, unit, run index, command, machine, load average, and timestamp. A
summarizing script, `scripts/ladder.mjs`, reads every rung's ledger and
prints the ladder table: for each rung and metric, Laser's value, the best
incumbent arm's value, and the ratio. The ratio is the score. It is a
vector, one entry per kept metric, and the loop does not collapse it into
one number; trend lines of the ratios across rungs are what ccheever
reads.

Kept metrics, initially:

| Dimension | Metrics | Direction |
|---|---|---|
| Runtime performance | wall, CPU, peak RSS on the spec's workload; Pilot and each native emitter | Ratio to the best incumbent → 1.0 |
| Build | compile time cold and warm; binary size | Ratio → 1.0 |
| Authoring speed | wall-clock to green, to done; rounds of check-or-run | Ratio → below 1.0 |
| Authoring cost | tokens in and out, dollars, per arm | Ratio → below 1.0 |
| Quality | differential defects per arm; defects the checker caught before run; defects found only by review | Fewer, and more caught statically |
| Ergonomics | the rubric of §6.3 | Higher than the incumbents |

### 6.2 Honest cost accounting

Tokens come from the CLIs' own machine-readable output: `codex exec --json`,
`claude -p --output-format stream-json`, `grok --output-format json`,
`muse exec --json`. Dollars are tokens times a pricing table in the
summarizing script, each price [observed] from the provider's published
page with the date it was read. A run whose usage the CLI did not report is
recorded as **unmeasured**, never estimated. Wall-clock is the arm's process
lifetime. Authoring cost includes the author's fix rounds and excludes the
orchestrator, the grader, and the panel, which are reported separately as
the loop's own overhead per rung.

### 6.3 Ergonomics rubric

A grader from a family that authored no arm of the rung reads every arm's
code, spec, and diary and scores each arm 1–5 on: fit of the language to the
problem; confidence the code is correct from reading it; clarity and
actionability of the diagnostics the diary quotes; sufficiency of the
standard library; and speed of the edit-check-run loop as the diary
records it. The grader writes one paragraph per score. Grades are
opinions and are marked [inferred] in the ledger; the differential defects
and the metrics are the facts the grades are read against.

### 6.4 Noise

[observed] The development machine ran at a load average between 35 and 96
during LLP 0007's measurements and at 74 while this document was written.
[inferred] Absolute times on this box mean little. The loop therefore
interleaves arms in the same session, reports medians, records load, and
scores ratios, which cancel most of the shared load. A performance claim
that depends on an absolute number needs a quiet machine and says so.
Changes smaller than the rung's measured run-to-run spread are noise and do
not count as improvement or regression.

## 7. Models and effort

[inferred] The loop chooses models per step and records the choice in the
rung record. Defaults, revisable by the loop:

| Step | Default | Why |
|---|---|---|
| Spec writing | Fable, high | Needs the corpus and the ladder's intent |
| Arm authors | Rotate the family per rung among Sol, Fable, Grok, and Muse; all arms of one rung use the same model at the same effort (high) | Fairness across arms; rotation avoids tuning the language to one model |
| Differential triage and change list | Fable, xhigh | Reads everything; the most consequential synthesis |
| Panel | Per the `panel` skill: Astra max, Fable xhigh, Grok 4.7 xhigh, Muse xhigh | Direction only |
| Implementation lanes | Sol, high or xhigh per chunk | Per the `orchestrate` skill |
| Code review | Grok 4.7 and Sol xhigh, blind | Two families |
| Grader | Whichever family authored no arm this rung, high | Not grading its own work |
| Measurement | Scripts, no model | Numbers come from runs |
| Orchestrator | Fable, high; xhigh at the decision steps | Judgment, not throughput |

Effort goes up for decisions and down for mechanical work. An author arm
at a higher effort than its rung's other arms invalidates the comparison
and is recorded as such.

## 8. Repository shape

[inferred] The loop adds the following; the request of 2026-10-23 authorizes
it under the agents rule, and each item is named here so nothing else is
added by implication.

- `ladder/NN-slug/` with `SPEC.md`, `CHANGES.md`, `measures.jsonl`,
  `fixtures/`, and one directory per arm (`laser/`, `rust/`, `zig/`, `ts/`)
  each holding its code and `DIARY.md`. The Laser arm is a `laser` package
  and runs under `laser test` on Pilot and native; the whole ladder is the
  regression suite and runs asynchronously once it exceeds the 60-second
  gate budget, attributed to the commit under test.
- `scripts/ladder.mjs`: measures one arm and summarizes the ledger. It is
  not a blocking check.
- `llp/reviews/0008-rung-NN.*`: panel packets and responses.
- A branch per rung, `rung-NN`, merged to `main` on adoption and pushed;
  nothing is pushed that failed re-measurement.
- The status log in this document; filesystem issues for defects that
  outlive a rung, as [docs/issues.md](../docs/issues.md) describes.

[inferred] The polished Laser arm of a rung may be promoted to `examples/`
once it is representative and documented; the ladder copy stays as the
measured artifact. Zig needs installing before rung 3. The `exact2` and
`snapback` repositories beside this one are the sources for rung 10 and
are read, never written, by the loop.

[inferred] NOT-DOING lists "scoring registry" under process not doing. The
ledger is a record of observed measurements, not a ranking of people or
lanes, and this request asks for scoring; when the first rung starts, the
scope movement is recorded there naming what it displaces: the ad hoc
scratch-package measurements LLP 0007 used.

## 9. The loop may revise itself

[confirmed] ccheever, 2026-10-23: the agent may revise the plan as it goes,
"so we're not stuck on it if a different process could help us make better
progress faster."

[inferred] Revision rules:

1. Anything in §3–§8 may change: the steps, the ladder, the arms, the
   metrics, the rubric, the routing, the repository shape. The change is
   recorded in the status log as **process change** with the evidence from
   a rung that motivated it, and this document's body is edited to match,
   so the document always describes the loop as it runs.
2. A process change that is directional, meaning it changes what the loop
   optimizes for or removes a measurement, goes to the panel with that
   rung's directional changes.
3. The **invariants** do not change without ccheever: measurements are
   observed or absent; the Laser author is fresh and sees only what a user
   sees; every differential defect becomes a fixture; no kept metric
   regresses silently; the rules in `rules/` hold, including the 60-second
   gate and three fix rounds; and every decision the loop makes without
   asking is in the status log where ccheever can veto it.
4. A dropped metric's history stays readable in the ledger; the summarizing
   script reports it as retired, not deleted.
5. Every third rung is a **retrospective** before the next program is
   chosen: did the ratios move, did the changes the loop predicted would
   move them actually do so, is the ladder still pointed at the six
   targets, and is the loop's own overhead per rung (§6.2) acceptable. A
   retrospective that finds the loop has not improved a ratio in three
   rungs must change the process, not try harder.

## 10. Status log

[observed] No rung has run. This document is a Draft RFC with no
implementer; rung 0 starts when ccheever says so, and the orchestrator that
runs it appends the first record here.

## 11. Open questions

[inferred] For ccheever:

- Whether the loop may install Zig and Bun toolchains for the comparison
  arms (Bun is present; Zig is not), and whether a comparison arm may use
  third-party crates and packages where an incumbent engineer would, which
  makes the comparison fair to the incumbent and harder on Laser.
- Whether the per-rung budget should be a dollar cap, a wall-clock cap, or
  both, and at what level; the loop's overhead (orchestrator, grader, panel)
  will be the larger share early, and the retrospective reports it.
- Whether rung 10 may begin before rungs 8 and 9, since exact2 and
  snapback4 are the named products and the systems rungs serve the other
  four targets.
- Whether the rotated author families should include the model that wrote
  most of the compiler, or whether that seat is excluded as not fresh
  enough.
- Whether a grade should ever gate adoption, or stay advisory as written.

----- END DOCUMENT -----
