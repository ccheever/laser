You are one reviewer on a panel. Do not spawn agents, clone anything, run remote
commands, or edit files. Read only. Your working directory is the Laser language
design repository (a git checkout); you may read files in it.

This is the second pass on llp/0007-v0-implementation.plan.md. The first pass
(three seats, blind) found that the plan defined v0 as the whole portable language
rather than the subscription slice M1 asks for, that a root-reachability retention
oracle cannot see an orphan reference-counted cycle, and that a bytecode VM was
avoidable; one seat found the lanes cut by pipeline stage were serial and the
static-rule list over-committed. The revised document below adopts those
findings: v0 is the subscription slice plus its named counterexamples; Pilot is a
tree-walking evaluator over the checked AST with each task on its own OS thread
and the world passed as a baton over a channel; retention adds a reference-count
fixpoint census; enforcement gains an `unsupported` mode; lanes are recut into a
vertical slice then feature lanes. Implementation lanes have already started
from this revision, so the useful answer now is whether the revised direction has
a fundamental flaw, not whether details could be polished.

The design is in llp/0001-fire-language-design.rfc.md (Part 8 has the milestones),
llp/0001.002-fire-language.spec.md (the language), llp/0001.003-fire-toolchain.spec.md
(the toolchain and Pilot). The shared code interfaces the lanes build on are in
crates/laser-core/src, crates/laser-syntax/src/ast.rs, crates/laser-sema/src/tables.rs,
and the library contract std/prelude.lsr; read them if judging the execution model.

Report only fundamental issues with the revised direction: a load-bearing
assumption that does not hold, a materially simpler design, a constraint that
breaks it. At most three, most serious first. For each: the issue, why it is
fundamental, and what you would do instead. If you have no fundamental concerns,
say so; that is a useful answer. State your confidence (0–100) that the revised
plan, executed competently, yields the running subscription slice it defines as done.

Write your answer as markdown with headings "Fundamental issues" and "Verdict".
Begin your answer with a line naming the model you are.

--- BEGIN llp/0007-v0-implementation.plan.md (revised) ---
<a id="llp-0007-laser-v0-implementation"></a>

# LLP 0007: Laser v0 implementation

**Type:** Plan
**Status:** Draft
**Systems:** Language, Compiler, Pilot, Sunfish, Interop, Repository
**Author:** Claude (Fable 5.1), orchestrating codex (gpt-6-astra, gpt-6.1-sol) implementation lanes; requested by ccheever
**Date:** 2026-10-21
**Revision:** Claude (Fable 5.1), 2026-10-21, after the first panel pass: v0 narrowed to the subscription slice, bytecode VM replaced by a tree-walking evaluator with baton-passed task threads, retention oracle extended with a reference-count census, lanes recut.
**Related:** LLP 0000, LLP 0000.000, LLP 0001, LLP 0001.002, LLP 0001.003, LLP 0001.004, LLP 0005
**Implementer:** Claude (Fable 5.1) with codex lanes, starting 2026-10-21. This document assigns the first implementation; under [RULES](../rules/RULES.md) the parts of LLP 0001.002–0001.004 that v0 implements become binding for v0 only when the code and its fixtures land.

## Summary

[confirmed] ccheever, 2026-10-21: "execute the plan to build the first version
(v0) of laser, as described in the LLPs", using a variety of models, with the
orchestrator free to amend the plan and to decide without waiting. The goal
set for the session: complete a working v0 of Laser.

[inferred] v0 is **M1 as [LLP 0001 §8.2](0001-fire-language-design.rfc.md#82-milestones-and-falsifiers)
defines it**: a minimal parser, checker, and Pilot for the subscription slice,
with labelled dynamic enforcement where a rule is not yet static. Done means
`examples/subscription` runs under Pilot with the deterministic scheduler and
capability fakes, every counterexample LLP 0001 §8.2 and
[LLP 0001.002 §17.1](0001.002-fire-language.spec.md#171-the-m0-slice-one-live-subscription)
name is detected, the retention oracle sees an orphan cycle, and a seeded
wrong body is caught by the fixtures. The v0 language is the closure of what
that program and its counterexamples need; everything else is rejected with
one diagnostic, `E_UNSUPPORTED`, that names the construct. The systems-profile
key encoder is conditional on remaining time. JavaScript emit is not in this
window.

[observed] A three-seat panel ([GPT](reviews/0007-v0-implementation.astra.md),
[Claude](reviews/0007-v0-implementation.fable.md),
[Grok](reviews/0007-v0-implementation.grok.md)) reviewed the first draft of
this plan blind. All three found the original acceptance list defined v0 as
the whole portable language rather than the slice; two found the proposed
root-reachability retention oracle cannot see an orphan reference-counted
cycle; two found the bytecode tier avoidable; one found the lanes cut by
pipeline stage made the critical path serial, the static-rule list
over-committed, and the prelude a blocker for the runtime lane. This revision
adopts those findings.

[inferred] Decisions this plan makes, each reversible by ccheever:

| Decision | Choice | Why |
|---|---|---|
| Implementation language | Rust, stable, edition 2024 | [LLP 0005 §4](0005-two-product-inventory-and-plan-assessment.research.md#4-recommended-changes) item 9; the products and their agents are Rust; sum types and pattern matching fit a compiler. Panel: keep, 80–96 |
| External crates | None | Builds in seconds with no network on lanes; JSON and SHA-256 are hand-written in `laser-core`. Panel: two keep, one would allow a small pinned set; kept because it is already written |
| Execution model | A tree-walking evaluator over the checked AST and sema tables. Each task runs on its own OS thread; the world (heap arena, scheduler, trace) is passed to the running task as a baton over a channel, so exactly one thread executes at a time. `await` is a baton exchange | Removes the IR, the lowering pass, and a second semantics to keep aligned with the checker. Resumable tasks, `step`, and scripted completions still hold. The checked AST with tables is the "checked IR" [LLP 0001.003 §3](0001.003-fire-toolchain.spec.md#3-pilot) names. Bytecode returns when Pilot speed is measured to matter |
| Heap | An index-based arena; values are plain data holding indices, so they cross the baton. No in-evaluator reference counting | Keeps the evaluator simple and makes the census below exact |
| Retention oracle | Root reachability plus a reference-count census: after drain, simulate counts from roots and live objects to a fixpoint; objects that are unreachable but still counted are orphan cycles and fail the fixture | [LLP 0001.002 §8.7](0001.002-fire-language.spec.md#87-cycles-retention-and-what-the-program-cannot-observe) distinguishes root reachability from allocator accounting; the panel showed the root walk alone passes a leaking program |
| Static versus dynamic enforcement | Static: types, declared effects on `pub`, `uses`/`provide`, straight-line moves, the containment table, region escape, unclosed resources. Dynamic, labelled: access reservations, iterator invalidation, `Err(Closed)`, integer traps, retention. `unsupported`, labelled: closure-capture escape and view-across-await analyses beyond the straight-line cases the slice needs; Pilot refuses such programs | The M1 allowance, with the honest third mode the panel asked for. Region escape stays static ahead of M2 |
| Library | A Rust-side builtin signature table in `laser-sema` first; `std/prelude.lsr` with `#[builtin]`/`#[intrinsic]` lands when the checker accepts it, with a test that the two agree | Takes generics and impl resolution off the runtime lane's critical path |
| Tests | `test "name" { }` bodies run as one task under the deterministic scheduler; `await` is allowed in them; `Caps.fake()` is a test-only root of fake capabilities | The slice needs async tests with scripted completions. Panel: keep, 68–96 |
| Repository | Cargo workspace at the repo root, `crates/*`, fixtures under `tests/conformance/`, examples under `examples/`; every `.rs` file under the 1,500-line cap | One executable; the existing gate applies. Panel: keep, 74–97 |

## Scope

### The slice defines the language

[inferred] `examples/subscription` is the program of LLP 0001.002 §17.1 made
executable: a client object holding link state, a map of watches, pending
writes, and listeners; `observe` registering a listener and spawning a task
that fetches into an operation-owned buffer, decodes inside a scratch region,
promotes the retained rows, fences late reads with a generation counter, and
notifies listeners in registration order; `unsubscribe` closing the
registration, detaching captures, and requesting cancellation while I/O is
pending; repeated updates while subscribed. Its tests use `Caps.fake()`, a
scripted `Net` fake whose completions the test releases explicitly, a
simulated `Clock`, and the trace.

[inferred] Its counterexamples, each a fixture that must fail with the named
outcome: a region reference retained after the block (`E_REGION_ESCAPE`,
static); a view captured by the spawned task (`E_CLOSURE_CAPTURES_VIEW`,
static for the straight-line case); callback mutation through a second object
handle while a buffer view is live (`E_ACCESS_CONFLICT`, dynamic); listener A
closing B during delivery (B is not invoked); an ended scope's handle
(`Err(Closed)`); a late completion after close (no listener invocation, trace
shows the fenced retirement); an orphan reference-counted cycle (the census
fails); a trap after partial shared-state mutation (re-entry refused, restart
reported); a no-op mutator versus the real mutator (traces differ); a seeded
wrong listener body (its fixture fails).

[inferred] The constructs those programs use are the v0 language. Listed so
the lanes and the `E_UNSUPPORTED` boundary agree:

- Lexical: newline termination and continuation, comments, integer, string,
  template, bytes, boolean, and unit literals.
- Items: `fn`, `async fn`, `type` in the three forms with the profile
  default, `enum`, `resource` with fields and `close`, `impl` of inherent
  methods, `const`, `test`, `import` within one package. No `trait`
  declarations by users; the builtin traits `Eq`, `Ord`, `Clone`, `Debug`,
  `Display` exist for derives and operators only.
- Types: `bool`, `i53`, `size`, `u8`, `i64`, `f64`, `string`, `bytes`, `()`,
  `Never`; records; enums with payloads; tuples; `List`, `Map`, `Option`,
  `Result`, `Frozen`, `Handle`, `Region`, `Scope`, `Task`, `Future`; views
  `[]T`; function types with effect rows; generic functions with the builtin
  bounds.
- Expressions: blocks, `if`, exhaustive `match` with literal, constructor,
  record, tuple, binding, wildcard, and guard patterns; `for` over lists,
  maps, and ranges; `while`; `loop`; `let`/`let mut`; assignment; `?`;
  method calls; closures; `await`; `async` blocks; `region`; `using`;
  `provide`; templates; `assert`.
- Memory model: the three forms, parameter modes, second-class views, owned
  and region storage with `promote`, resources with `Handle<R>` and
  `Err(Closed)`, managed cycles broken by the program.
- Effects and capabilities: the six effects inferred privately and declared
  publicly; `Caps`; `provide`/`uses`; `Clock`, `Net`, `Console` with fakes.
- Errors and traps: `Result`/`Option`/`?`, `assert`, checked arithmetic.
- Async: `Scope`, `spawn`, `await`, cooperative cancellation as
  `Err(Cancelled)`, orderly scope exit, late-completion fencing, one event
  loop, a `yield_now` builtin so tests can let other tasks run.
- Determinism: left-to-right evaluation, defined iteration order, identical
  traces on replay.

[inferred] Toolchain: `laser check`, `laser run`, `laser test`, `laser fmt
[--check]`, `laser why`, `laser query symbols|type|effects`, and
`laser pilot --session` with `load`, `eval`, `test`, `trace`, `clock`,
`fakes`, `schedule scripted`, `state`, `step`, `retention`, `reset`. JSON
lines by default with `--human`; every result carries the source revision
hash. Diagnostics have stable codes, spans, `why` pages, and rewrites where
mechanical. The trace emits the records of
[LLP 0001.003 §3.2](0001.003-fire-toolchain.spec.md#32-the-trace) that the
slice produces: `value`, `error`, `trap`, `domain`, `effect`, `notify`,
`resource`, `retire`, `task`, `region`, `promote`, `retention`.

### Conditional and out

[inferred] Conditional on the slice being green: `examples/key_encoder` under
`#[profile(systems)]` with order-preservation tests; user-declared traits and
`impl Trait for`; `HashMap` and `Set`; `laser query capabilities`; refinements;
`requires`/`ensures`; `i8`–`u64` beyond `u8` and `i64`; `f32`; `[N]T`;
`Fixed`; `Box`; `Fs`, `Env`, `Random`; doc-comment examples; the per-rule
conformance corpus for the sections above. Each is added behind the
`E_UNSUPPORTED` boundary as it lands.

[inferred] Out of v0: JavaScript emit; Sunfish caching beyond an in-process
check cache; Chandler; `laser translate`, `diff`, `doc`, `pack`, `audit`,
`edit`; `--schedules random`, `--lockstep`, `--record`/`--accept`; threads;
`Schema`; narrowing constructors and package ceilings; guest heaps; GPU; C
lowering; Wasm; `#[layout]`, raw pointers, `unsafe`, `extern`; check elision;
hot reload beyond `load` resetting state. Each stays where its LLP left it.

## Architecture

[inferred] Pipeline: source files → `laser-syntax` (tokens, AST with a
`NodeId` per node, canonical printer) → `laser-sema` (resolution, types,
effects, capabilities, ownership; output is `Tables` keyed by `NodeId` plus
diagnostics) → `laser-pilot` (evaluator over AST and `Tables`, arena heap,
scheduler, trace, fakes, retention, session) → `laser-cli` (commands, JSON
output, `why` pages, conformance runner). `laser-core` holds spans,
diagnostics, JSON, SHA-256, and identities. The parser covers the full §16
grammar because parsing is cheap and independent of semantics; sema and Pilot
cover the slice and reject the rest.

[inferred] Each phase reports every independent failure in one run. A parse
error in one item does not hide diagnostics on another; a type error in one
function does not prevent checking the next. Queries on an invalid file return
the declared interfaces that parsed and label the rest unknown.

[inferred] Evaluator: values are a Rust enum of plain data. Value-form data
is owned inline and moved; objects, frozen payloads, resources, and task
state live in the arena behind indices; closures capture values or indices.
A task is an OS thread blocked on its channel until the scheduler hands it
the world; it runs until it awaits, finishes, or traps, then hands the world
back with the reason. The scheduler delivers scripted completions in the order
the test releases them, then timers in simulated-clock order, and never
advances between session operations. A trap unwinds the task's thread and
invalidates its domain; a trap in retained session state invalidates that
state until `reset`.

## Acceptance list

[inferred] v0 is done when each item below holds, checked by a fixture or a
command that runs in `cargo test` under one minute warm. Progress reports
count these items; the first eight are the vertical slice and come first.

1. `cargo build` produces `laser` with zero external crates.
2. The full §16 grammar parses; the printer round-trips every fixture.
3. A first program with functions, `i53` arithmetic, records, enums, `match`, and `List` checks and runs under `laser run`.
4. `laser check` reports every diagnostic in one run across several bad items; `E_UNSUPPORTED` names a construct outside the slice.
5. Effects: inferred privately, `E_EFFECT_NOT_DECLARED` on `pub`.
6. Capabilities: `Caps`, `provide`/`uses`, `E_CAPABILITY_NOT_PROVIDED`, `Console` output through a capability only.
7. `laser test` runs `test` blocks as tasks with `Caps.fake()` and reports per-test results with the revision.
8. Async: `Scope`, `spawn`, `await`, scripted `Net` completions released by the test, simulated `Clock`, `yield_now`, cancellation as `Err(Cancelled)`, orderly scope exit order in the trace.
9. Objects, values, and frozen data behave by their form; `E_OBJECT_IN_FROZEN`; `E_USE_AFTER_MOVE`; `inout` observed by the caller.
10. Views: `E_VIEW_STORED`; `E_CLOSURE_CAPTURES_VIEW` for a closure passed to `spawn`; `unsupported` is reported for the analyses v0 does not do.
11. Regions: `@r`, `promote`, static `E_REGION_ESCAPE`, `E_RESOURCE_IN_REGION`, `region` trace records.
12. Resources: `using`, `E_RESOURCE_UNCLOSED`, `Err(Closed)` through `Handle<R>` after close, close exactly once, `resource` trace records.
13. Dynamic access reservation: `E_ACCESS_CONFLICT` and `E_ITER_INVALIDATED` traps, labelled dynamic.
14. Holes: `todo` checks against its signature; a test reaching one is `incomplete`.
15. Listener delivery: registration order; A closing B during delivery prevents B; a late completion after close invokes nothing and the trace shows the fenced `retire`.
16. Retention: `retention` reports reachable objects from a root; the census detects a deliberately orphaned cycle; after drain the slice returns to its declared baseline.
17. Trap after partial mutation: re-entry refused, `domain` record, restart reported.
18. Deterministic replay: the same fixture and script produce byte-identical traces twice.
19. `examples/subscription` passes its positive tests; every counterexample above fails as named; the no-op-mutator and seeded-wrong-listener fixtures fail.
20. `laser fmt` assigns `#[id]` once and `--check` detects drift.
21. `laser why` has a page for every code the compiler can emit.
22. `laser query symbols|type|effects` answer on the example, including on a file with one invalid item.
23. `laser pilot --session` executes a scripted session covering every v0 operation.
24. Warm `laser check` of the example under one second and warm Pilot evaluation of a small pure expression under 100 ms, measured and recorded.
25. Conditional: `examples/key_encoder` passes order-preservation tests against recorded byte fixtures.

## Lanes and model routing

[inferred] Following the [orchestrate](../.claude/skills/orchestrate/SKILL.md)
routing: implementation lanes run codex `gpt-6-astra` or `gpt-6.1-sol` at
xhigh in their own git worktrees on this machine; reviews of each landed
lane are blind, by `grok-4.7` and `gpt-6.1-sol`; the orchestrator writes the
shared interfaces, integrates, runs everything, and lands on `main`.

[inferred] Phase A builds the vertical slice (items 1–8) with four lanes that
share the AST and `Tables` interfaces the orchestrator wrote first. Phase B
cuts lanes by feature, each owning its checker pass, evaluator cases, and
fixtures across the pipeline.

| Phase | Lane | Owns |
|---|---|---|
| A | syntax | Lexer, parser with per-item recovery for the full grammar, printer, `#[id]` assignment |
| A | sema core | Builtin table, resolution, types for the slice's constructs, effects and `uses`, `E_UNSUPPORTED` boundary |
| A | pilot core | Arena, values, evaluator for the slice's constructs, builtins, scheduler with baton threads, trace, test runner |
| A | cli, fixtures, examples | Commands, JSON output, `why` pages, conformance runner, the subscription program and its counterexample fixtures written against the spec before the checker accepts them |
| B | ownership | Moves, views, regions, resources, frozen, containment table, cleanups |
| B | lifecycle | Listener delivery, late-completion fencing, cancellation order, retention census, trap domains |
| B | tools | `fmt`, queries, session protocol, measurements |
| B | conditional | Key encoder, traits, remaining library |

## What this displaces and unblocks

[inferred] This moves "a compiler, runtime, or backend" and "claims that
sample syntax is accepted" off the [NOT-DOING](../rules/NOT-DOING.md) list for
the v0 subset only, under ccheever's 2026-10-21 request. It unblocks M1
evidence and the M0 oracle. It displaces nothing already allocated; the C
lowering, Wasm, caching, registry, and verification items stay deferred. A
build/test gate for the compiler joins `caps` only if it fits the 60-second
budget; otherwise it runs asynchronously and is attributed to the commit.

## Open questions

[inferred] For ccheever on waking: whether Rust and zero dependencies stand;
whether the thread-baton evaluator should be replaced by bytecode once Pilot
speed is measured; whether the test-block `Caps.fake()` root is the right
shape or tests should declare their fakes in the manifest; and which of the
v0 query kinds to delete after seeing which ones the example's repairs used.
--- END ---
