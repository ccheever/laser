<a id="llp-0007-laser-v0-implementation"></a>

# LLP 0007: Laser v0 implementation

**Type:** Plan
**Status:** Draft
**Systems:** Language, Compiler, Pilot, Sunfish, Interop, Repository
**Author:** Claude (Fable 5.1), orchestrating codex (gpt-6-astra, gpt-6.1-sol) implementation lanes; requested by ccheever
**Date:** 2026-10-21
**Revision:** Claude (Fable 5.1), 2026-10-21, after the first panel pass: v0 narrowed to the subscription slice, bytecode VM replaced by a tree-walking evaluator with baton-passed task threads, retention oracle extended with a reference-count census, lanes recut.
**Related:** LLP 0000, LLP 0000.000, LLP 0001, LLP 0001.002, LLP 0001.003, LLP 0001.004, LLP 0005, LLP 0001.019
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

[observed] A second pass on the revision ([GPT](reviews/0007-v0-implementation.panel2-astra.md),
[Claude](reviews/0007-v0-implementation.panel2-fable.md),
[Grok](reviews/0007-v0-implementation.panel2-grok.md)) found no further
directional flaw in the slice definition, the evaluator, or the lane cut. Two
seats raised the same structural condition: the census is exact only if a
parked task's bindings live in the world rather than on its thread's Rust
stack; one of them added that the measurement must be taken at the pending
point, not only after drain, and that cancellation must resume a parked task
at once so the pending operation retains only its buffer and token. The
decision table carries those amendments. Stated confidence that competent
execution yields the slice: 89, 65, and 64.

[inferred] Decisions this plan makes, each reversible by ccheever:

| Decision | Choice | Why |
|---|---|---|
| Implementation language | Rust, stable, edition 2024 | [LLP 0005 §4](0005-two-product-inventory-and-plan-assessment.research.md#4-recommended-changes) item 9; the products and their agents are Rust; sum types and pattern matching fit a compiler. Panel: keep, 80–96 |
| External crates | None | Builds in seconds with no network on lanes; JSON and SHA-256 are hand-written in `laser-core`. Panel: two keep, one would allow a small pinned set; kept because it is already written |
| Execution model | A tree-walking evaluator over the checked AST and sema tables. Each task runs on its own OS thread; the world (heap arena, per-task frame stacks, scheduler, trace) is passed to the running task as a baton over a channel, so exactly one thread executes at a time. `await` is a baton exchange. **Every Laser binding lives in its task's frames inside the world; a task's Rust stack holds no value across an exchange** (v0 restricts `await` to statement position to guarantee it) | Removes the IR, the lowering pass, and a second semantics to keep aligned with the checker. Resumable tasks, `step`, and scripted completions still hold. The checked AST with tables is the "checked IR" [LLP 0001.003 §3](0001.003-fire-toolchain.spec.md#3-pilot) names. The frames-in-world rule is what makes the census below see a parked task's roots (pass 2). Bytecode returns when Pilot speed is measured to matter |
| Heap | An index-based arena; values are plain data holding indices, so they cross the baton. No in-evaluator reference counting | Keeps the evaluator simple and makes the census below exact, given the frames-in-world rule |
| Cancellation timing | Cancelling a parked task makes it runnable at once with `Err(Cancelled)` at its await; the host operation stays pending but detached, retaining only its buffer and a fenced token, and is retired when it completes | [LLP 0001 §8.2](0001-fire-language-design.rfc.md#82-milestones-and-falsifiers): pending operations must not retain the application graph merely to suppress a callback |
| Retention oracle | Root reachability plus a reference-count census taken at two points: the pending point (after close and one scheduler turn, before the scripted completion), where the retained set must be exactly the operation's buffer and token; and after drain, where no orphan cycle may remain. The census counts every stored index, including in parked frames and unreachable objects, and eliminates zero-count objects to a fixpoint | [LLP 0001.002 §8.7](0001.002-fire-language.spec.md#87-cycles-retention-and-what-the-program-cannot-observe) distinguishes root reachability from allocator accounting; pass 1 showed the root walk alone passes a leaking program, pass 2 that a post-drain census alone misses an in-flight one |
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
error in one file does not hide diagnostics in another; a type error in one
function does not prevent checking the next. [observed] The CLI suppresses
same-file unresolved-name and cannot-infer cascades after a parse error,
reporting their count on the last parse diagnostic
([C4 regression](../crates/laser-cli/tests/cli.rs), 2026-10-23). Queries on an
invalid file return the declared interfaces that parsed and label the rest
unknown.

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
16. Retention: `retention` reports reachable objects from a root; the census detects a deliberately orphaned cycle; at the pending point the slice retains only the operation's buffer and token; after drain it returns to its declared baseline.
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

## Checker policy decisions taken during integration — 2026-10-21

[inferred] The first end-to-end check of the independently written subscription
oracle against the checker exposed rules the spec leaves implicit. The
orchestrator decided them as follows, each reversible by ccheever and each
implemented in `laser-sema` with a fixture:

| Id | Rule |
|---|---|
| P1 | A `value` record, enum, or tuple whose members are all copyable is copyable; `List`, `Map`, `Set`, `Future`, resources, and aggregates containing them are moved |
| P2 | Function values are copyable handles over a managed capture environment |
| P3 | Object handles implement `Clone` (handle copy) and `Eq` (identity); frozen handles, `Handle<R>`, capabilities, and function values implement `Clone`; builtin containers derive the builtin traits from their members; `value`/`frozen` records and enums get structural `Eq` and `Clone` without a derive |
| P4 | A function value whose effect row is a subset of the expected row is accepted |
| P5 | A block whose value is not consumed (expression statement, `if` without `else`, loop body, unit-returning body) discards a non-unit tail |
| P6 | An integer literal takes the type of its other operand, declared type, or expected type; `i53` only when unconstrained |
| P7 | Views have `len`, `is_empty`, `get`, `to_list`, indexing, and iteration; a `List<T>` or `bytes` argument is borrowed as a view at a view parameter |
| P8 | A default-mode parameter of a copyable type is a copy, not a view |
| P9 | Inside `close(own self)`, reaching the end of the body is the close; partial moves out of an owned aggregate or `own` parameter are legal |
| P10 | `Closed` and `Cancelled` resolve unqualified to their sole variants in value and pattern position |
| P11 | Containment rules apply to declarations and stores, not transient expression types; `promote` yields the owned type |
| P12 | `main` may return `()` or `Result<(), E>` |
| P13 | A method without `self` is an associated function called as `Type.f(args)` |
| P14 | The right operand of `<<`/`>>` may be any integer type; the result has the left operand's type; an out-of-range count traps |
| P15 | Refinement of P5: the arms of a discarded `if`/`else` or `match` must still share a type; a standalone `await` (or its direct `?`) ending an unused arm is a suspension statement whose result is discarded |

[observed] Blind reviews of the checker (GPT and Grok, recorded under
`.lane/` reports and applied as lane 2c) agreed that object fields may hold a
resource only as `Handle<R>` and that floats are not `Ord`; their remaining
findings are tracked as fixes with regression tests. A second blind round over
every crate's fix diffs (lanes 1c, 2e, 3d, 4d) was applied the same way; the
session scratchpad holds the review texts and each lane's report.

## Status — 2026-10-21, end of the first build day

[observed] `main` at this revision builds `laser` with zero external crates
and passes `cargo test --workspace` (319 tests across the five crates), the
59-fixture conformance corpus (all verified), the ten subscription negative
fixtures, the
subscription oracle (10 of 10 `test` blocks, including the census at the
pending point and after drain), and the key encoder (4 of 4). The repository
gate passes. Rust source is about 35,000 lines; 67 `why` pages cover every
diagnostic code the sources can emit, checked by a test that enumerates the
codes from source.

[observed] Against the acceptance list: items 1–25 hold, each by the fixture
or command the list names. Item 23's session
protocol is verified by seven pipe-driven tests covering every operation; the
three `.session.jsonl` proposal scripts written before the protocol existed
remain unverified as files. Item 24's measurements on this machine (Apple M5
Ultra, dev profile): warm check of the subscription package 2.0 ms median,
warm session evaluation of `40 + 2` 0.41 ms median.

[observed] Every lane's delivery was reviewed blind by two families (GPT
`gpt-6.1-sol`, Grok `grok-4.7`); the agreed findings were fixed in follow-up
lanes with regression tests, and the single-family findings were verified and
fixed or shown not reproducible, as each lane's report records. Decisions taken
during integration are in the policy table above and in the amended decision
table; they remain [inferred] until ccheever ratifies them.

[inferred] Not done, deliberately: JavaScript emit, Sunfish beyond the in-process
check, Chandler, `translate`/`diff`/`doc`/`pack`/`audit`/`edit`, random
schedules, lockstep, threads, `Schema`, narrowing, guest heaps, GPU, C lowering,
Wasm, `unsafe`/`extern`/layout, check elision. The uppercase-initial heuristic
for constructor patterns is a filed issue. The `value`-default arm comparison,
incumbent comparison, and agent-cost measurements that M1 asks for have not been
run; v0 is the executable the comparison needs, not the comparison.

## Second iteration — folding in the 2026-10-21 amendments

[confirmed] ccheever, 2026-10-21 (after v0 landed): "just updated a lot of the
design docs. can you update the language?" The amendments are the LLP 0006.035
fold-in and the accepted round-three bundles in
[LLP 0001.002](0001.002-fire-language.spec.md) and
[LLP 0001.003](0001.003-fire-toolchain.spec.md), and the v0 decisions of
[LLP 0001.018](0001.018-laser-v0-implementation.spec.md) that ccheever confirmed.

[inferred] This iteration implements the language-visible amendments in the
same lane structure: record update and owned callback parameters
(LLP 0001.018 §3.2), `laser fmt` writing record forms (decision 36),
`E_RESULT_DISCARDED` with `let _ = e` as the explicit discard (bundle I8),
collision policies on collection construction (I8), the inference budget
(§3.4), unreachable graphs as garbage with the census reporting rather than
failing (§8.7, decision 10), the `OpError`/`Unresolved`/`Resolver` outcome
shape with the lost-acknowledgement path through an origin-bound `HttpClient`
(§8.8, §3.6), the `Random`, `Env`, `Fs` capabilities (§3.7), refinements and
newtypes checked at construction (decision 22), runtime contracts labelled
`asserted` (decision 23), the four intrinsics (decision 30), `HashMap`/
`HashSet`/`Patch` and the iterator and formatting helpers (§6), `Schema` with
the `json` codec under D.3 and number lexemes (decision 29, I10), the
divergence ledger with divergence-linked diagnostics (I5), assertion failures
reporting subexpression values (I13), `laser run`'s stdout contract (I2), the
`storage`/`access`/`context` queries (§4.3), and `laser fmt --package` (I1).
Not in this iteration: the Rust-shaped slice, the agent-loop comparison and
behavioral review experiment (§7.3–7.4), `--schedules random`, Sunfish
caching, the evidence record, `laser edit`, and everything in v0.2.

[inferred] Decisions taken for this iteration, each reversible:

| Id | Rule |
|---|---|
| P16 | In `{ ..base, f: v }`, `base` is borrowed, listed fields take the given values, unlisted fields are cloned (each must be `Clone`); an object base yields a new object identity |
| P17 | A newtype or refinement synthesizes `T.new(v)` (traps `E_REFINEMENT` when a refinement fails), `T.try_new(v) -> Option<T>`, and `x.inner()`; when the inner type is not copyable, `new` and `try_new` take `own v` and `inner` consumes `own self`, so no hidden clone or duplicated resource occurs; it inherits `Eq`, `Ord`, `Hash`, `Clone`, `Debug`, `Display` and copyability from its inner type; no implicit conversion either way. A refinement predicate is effect-free and total by a conservative rule: no effects, no capability use, no loops, no recursion |
| P18 | The explicit discard of a `Result` or `Option` is `let _ = e`; every other discard of those types is `E_RESULT_DISCARDED` |
| P19 | `Unresolved` is `#[must_discharge]`: `using` and `close` on it are errors; `resolve`, `transfer`, and `accept` are its only discharges; `accept` is an observable `effect` record |
| P20 | Reads through `HttpClient.get` report an ordinary `NetError`; writes (`post`, `put`, `delete`) report `OpError`; a cancelled write whose request was submitted completes as `Unknown`, never `Cancelled` |
| P21 | The typed intrinsics are methods on the integer and float types (`x.popcount()`, `a.fma(b, c)`), not a `laser.intrinsics` module path |
| P22 | `json` is a namespace type with associated functions; untyped numbers are `Number { lexeme }` with explicit checked conversions |
| P23 | The census reports unreachable cycles as information (`unreachable_cycles`), never as a run or test failure; retention fails only through a test's own assertions and the subscriber-reachability oracle |
| P24 | Filesystem paths in v0 are `string` values resolved under a directory capability with anchored resolution; bytes-backed `OsPath` values are deferred with the `Process` capability to v0.2 |
| P25 | `Unresolved.transfer(own self, to: Handle<Resolver>) -> Result<(), Unresolved>`: a closed resolver refuses the transfer and the obligation comes back as `Err(self)`, so a refused transfer never loses accountability; LLP 0001.018 §3.6 writes `transfer(own self, to) ! {}` and leaves the closed-resolver case unstated, so this is the smallest total answer [inferred] |
| P26a | `Set<T>` and `HashSet<T>` are `Schema` members when `T` is, encoded as a JSON array in iteration order and decoded by insertion; LLP 0001.000 D.3 has no set row, so this is an extension of the mapping until that table gains one. `Limits` gains `max_work: size` (parse steps), which LLP 0001.018 §3.11 requires and the first prelude omitted [inferred] |

### Status — 2026-10-21, end of the second iteration

[observed] Every amendment lane merged on `iter2` and landed on `main` the
same day: 441 workspace tests pass; 98 conformance fixtures and 12
subscription counterexamples verify against inspected goldens; the
subscription oracle passes 15/15 (five new pending-write tests covering a
committed write, a certified failure, and a lost acknowledgement discharged by
acceptance, transfer to a `Resolver`, and direct resolution), the key encoder
4/4, and the new `examples/data_module` 6/6; `laser run` leaves stdout to the
program and writes records only to `--records`; `laser query` gained
`storage`, `access`, `context`, and `divergences` (30 ledger entries);
`laser fmt` writes record forms and materializes packages; 71 why pages
exist; `npm run check` passes. Blind two-family reviews of each crate's diff
(Sol and Grok; artifacts in the session scratchpad) produced 36 findings, all
of which were reproduced, fixed with regressions, or rejected with a reason
(two: the `laser resolve` script header, which is not in v0, and the set
mapping of P26a); fix lanes `i2-cli-fix` and `i2-sema-fix` carry one commit
per finding.

[inferred] Decisions taken in this iteration beyond P16–P26a: predicate
expressions (`requires`, `ensures`, refinement `where`) are isolated Boolean
contexts that cannot `return` or propagate `?`; postcondition reads are
validated against every exit's ownership state and entry observations use
`old`; a borrowed callback may only be called or passed to a declared
non-`own` function parameter, never to a generic `T`; type parameters and
unresolved inference variables carry obligations in every dropping
operation; `Schema` is never proved for an inference variable and bounds are
rechecked after body inference; a record update holds its base borrowed
through every replacement expression (so a replacement that mutates the
base through an object handle is `E_ACCESS_CONFLICT`, which changed one
fixture's expectation). Not done: everything in the "not planned" list of
the first status section, plus the standard-library example bank for
`query context` and the `laser resolve` header.

## Third iteration — LLP 0001.019, the six composition improvements

[confirmed] ccheever, 2026-10-21: "incorporate the new RFC into the design
and implementation", after pushing
[LLP 0001.019](0001.019-six-composition-improvements.rfc.md) with its panel
pass. That authorizes applying the RFC's amendments to the covering specs and
building what the Pilot toolchain can carry; it ratifies none of the RFC's
[inferred] claims, and the specs stay Draft.

[inferred] The RFC's own sequence puts items 1–4 at v0.1b and 5–6 at v0.2,
gated on slices that do not exist yet. This iteration builds items 1–5 in the
Pilot toolchain so the falsifiers can run against Laser programs now, and
defers item 6 (the Rust bridge), which needs native emit (LLP 0001.018
decision 37). Every rule below is the RFC's; the table records only the gaps
the RFC leaves and the choices made to close them. Pilot cost is reported in
traces, never promised away.

| # | Decision (all [inferred]; see the RFC section named) |
|---|---|
| P26 | `read` mode (RFC §2). Parser: `read x: T` and `read self`. Checker: through a read binding, field reads yield read bindings and object handles reached are read handles; `inout` passing, field assignment, and calls to methods whose `self` is default or `inout` through a read path are `E_READ_WRITE`; passing a read binding that contains object handles to a default-mode parameter, storing it in a field, or capturing it in an escaping closure is `E_READ_ESCAPE`; for a value with no object handles `read` equals the default mode, passing is allowed, and `laser fmt` writes the default. `clone` through a read binding keeps nested handles read; a writable clone is allowed only for handle-free data. A private method whose body never writes through `self` is inferred `read self`; a `pub` method states it (the checker proposes the rewrite). Pilot: the first touch of an object through a read path acquires a shared-read reservation on that object, held until the read scope (the call) ends; nested read scopes hold their own; acquisition against an exclusive reservation and any write against the shared reservation are `E_ACCESS_CONFLICT`. `laser query context` reports `pure: true` when every parameter is `read` or a handle-free value, the row is empty, no closure captures anything mutable, and the authority footprint is empty |
| P27 | `@p` view results (RFC §1). A result type `[]T @p` or `[]mut T @p` names a default-mode or `inout` parameter (including `self`). Body: the returned view derives only from storage `p` owns (field access of `p`'s own value fields, slicing, calls returning `@` their argument); anything else, including a derivation across an object handle held in `p`, is `E_VIEW_ORIGIN` with the repair "return an index and let the caller slice, or copy". Caller: the result is treated exactly as a view the caller sliced from its argument at the call site, so the existing view rules (`E_VIEW_STORED`, `E_CLOSURE_CAPTURES_VIEW`, `E_VIEW_ACROSS_AWAIT`, conflicts) and Pilot's existing reservation machinery apply; the reservation (shared-read for default `p`, exclusive for `inout p`) is acquired on the backing owner before the view is exposed and before the §11 return-queue delivery, and released at the view's last use. `#[scoped]` aggregates of views (the RFC's `split`) stay deferred under decision 7. Library: `bytes.view(self) -> []u8 @self`; `Slice = { backing: bytes, start: size, len: size }` with its refinement, `view(self) -> []u8 @self`, `sub`, `len`; `Cursor = { buf: List<u8>, pos: size }` with `take(inout self, n) -> []u8 @self`, `peek(self, n) -> []u8 @self`, `remaining` |
| P28 | Projections, patches, `derive(From)` (RFC §3). Declaration forms `pub value type B = A.{ f, g: h }` and `pub value type E = A.patch { f, g }` on value or frozen records. In a projection list, `name: ident` is a rename when `ident` is a field of `A`, and a nested projection when `ident` names a declared projection of field `name`'s type (`E_UNRESOLVED_NAME` otherwise). A projection generates `impl From<A> for B { fn from(own x: A) -> B }` and nothing else; a patch generates `Patch<F>` fields, `apply(self, inout target: A)`, and the Schema mapping (omitted → `Unchanged`, explicit `null` on an `Option` field → `Set(None)`, unknown members → `Shape`). `#[derive(From)]` on an enum whose variants each carry one payload generates `impl From<Payload> for Enum` per variant; two variants with one payload type are `E_AMBIGUOUS_FROM`. `?` converts an error through a derived `From` only. `pub trait From<T> { fn from(own x: T) -> Self }` joins the prelude. Generated items are ordinary checked items that `laser query expand <item>` prints as source |
| P29 | Interface summary (RFC §4). `laser query interface <item>` prints the seven facets (types and bounds; effects; requirements, which in v0 are `creates_managed_storage` and empty restriction and foreign sets; ownership and access; callback retention; authority; obligations) and `summary_hash`, a SHA-256 of their canonical rendering. The hash is presentation: Sunfish does not exist, so nothing is keyed on it. Function types in a public position may carry `uses <caps>`; the default is unbounded and makes every containing footprint `unknown`; passing a closure that captures a capability the bound excludes is `E_CAPTURE_AUTHORITY` naming the capture and both repairs. A public type's footprint is the transitive closure over its declared fields' types and their function-type bounds, from declarations only. `Trait.of(own x) -> Trait.Fns` is generated for a trait whose methods all take `self` first and nothing generic; each field's function type carries the impl method's `uses` plus the receiver's footprint. The completeness test runs as a CLI test: `laser check --stub-bodies` replaces every function body outside the file under check with `todo`, and the subscription, key-encoder, and data-module packages must check identically with and without it |
| P30 | Child instance in Pilot (RFC §5). `Instance.spawn<S, Req, Resp>(init: fn(Caps) -> S, handle: fn(inout S, Frozen<Req>) -> Frozen<Resp>, own caps: Caps) -> Result<Instance<Req, Resp>, Fault>`; both arguments must be function items, not closures, and `Req`/`Resp` must be handle-free (no objects, views, resources, capabilities), else `E_OBJECT_ACROSS_INSTANCE`. `call(self, own request: Frozen<Req>) -> Future<Result<Frozen<Resp>, Fault>>`, `restart(self) -> Result<(), Fault>`, `close(own self)`. Amended after the corpus lane: `handle` is `async fn(inout S, Frozen<Req>) -> Frozen<Resp>`, run as the child's root task per call, so a call can leave I/O pending when it traps, which the RFC §5 falsifier requires. `Fault = Trapped { code, message, abandoned: List<RecoveryId> } \| Closed`. Pilot runs the child as its own World on its own OS thread with its own heap, scheduler, trace, and a `Caps` rebuilt by the broker from the parent's adapters; messages are deep copies. On a child trap no Laser code runs in the child: the broker retires or cancels its pending operations, lists its outstanding `Unresolved` obligations as `abandoned`, drops the child heap, and every later `call` is `Err(Fault.Closed)` until `restart` rebuilds state from `init`. The parent trace carries `instance` records (`spawn`, `fault`, `restart`, `close`) with the child's id; the child's own trace is kept separately in the session. `recoverable` holds for every v0 program (no `unsafe`, no `extern`) and the checker records it as satisfied. The subprocess mechanism is native and waits for v0.2 |
| P31 | Rust integration (RFC §6) is design-only in this iteration: the covering specs gain the reverse-shim, contract-file, and lease text; no tooling exists until decision 37's emitter measurement |

[inferred] Lanes: `i3-design` (the spec amendments in LLP 0001.002, 0001.018,
0001.004, 0001.005, each marked with its RFC source and the panel disposition);
`i3-syntax`, `i3-sema`, `i3-pilot`, `i3-cli` from the prelude contract, then
`i3-wire` and `i3-corpus` (the §7.2 fixtures the RFC adds, the field-evolution
example, the instance falsifier). Blind two-family reviews follow as before.

### Status — 2026-10-21, end of the third iteration

[observed] LLP 0001.019 items 1–5 run in the Pilot toolchain and item 6 is
written into the specs; the iteration landed on `main` the same day. 566
workspace tests pass; 133 conformance fixtures (all verified against
inspected goldens) and 12 subscription counterexamples pass; five example
packages pass (`subscription` 15/15, `key_encoder` 4/4, `data_module` 7/7
with projections, a patch, and a derived `From` error enum,
`field_evolution` 4/4, `worker` 4/4); 79 why pages; a 34-entry divergence
ledger; `npm run check` passes. The covering specs carry every amendment the
RFC's §7 map names (LLP 0001.002 gained §9.5 "Interface summary"; LLP
0001.018 decisions 5, 13, 14, 16, 17, 28 and §§3.2–3.12, 4.3, 4.6, 6, 7.0–7.2,
9; LLP 0001.004 §§1.1, 5; LLP 0001.005 D.2, D.6), each marked `[inferred]`
with its RFC section and the panel pass.

[observed] What exists: `read` parameters with static `E_READ_WRITE`/
`E_READ_ESCAPE`, `W_READ_REDUNDANT` rewritten by `laser fmt`, inferred
`read self` for private methods, and first-touch shared reservations in Pilot
checked in both directions; `@p` view results with the origin rule
(`E_VIEW_ORIGIN`, including derivations across an object handle), reservations
that belong to the view and survive the call's return queue, range-precise
loans, `bytes.view`, `Slice`, and `Cursor`; projections `A.{ … }`, patches
`A.patch { … }` with the JSON omission/null mapping, `#[derive(From)]` with
`E_AMBIGUOUS_FROM`, `?` through derived `From` only, and `laser query expand`;
`uses` bounds on function types with `E_CAPTURE_AUTHORITY`, declaration-only
footprints, `Trait.of`, `laser query interface` with the seven facets and a
presentation hash, purity in `query context`, and `laser check --stub-bodies`
whose completeness test passes on every file of the three original packages;
child instances on their own World and thread with brokered retirement,
`Fault.Trapped { abandoned }` listing a submitted write's recovery id (P20),
`Fault.Closed` until `restart`, and `instance_trace` in the session. The RFC
§5 falsifier runs as a verified fixture (`instances/pending_fault`).

[observed] Blind two-family reviews (Sol and Grok) of each crate's diff and
of the corpus produced 48 findings; fix lanes `i3-cli-fix` (12), `i3-pilot-fix`
(13), `i3-sema-fix` (13), and `i3-origin-fix` carry one commit per finding
with a regression each; two findings were rejected with a reason (static
loan enforcement, which v0 keeps dynamic under LLP 0001.018 §3.5, and a
build claim made against an older checkout). Reviewers of this iteration read
the diffs statically against the previous checkout for two of the four
crates, which is recorded in their artifacts.

[inferred] Decisions beyond P26–P31 taken during the iteration: P30's handler
is `async fn` (a call can leave I/O pending when it traps); a `bytes` field
of an object is not the parameter's own storage for `@p` (another handle
could replace it); `Cursor` and `Slice` are handle-bearing for `read` and the
instance boundary; `Trait.Fns` contracts come from the trait declaration with
authority bounds joined per receiver; the `uses` list on an ungrouped
function type ends at a comma inside a type or parameter list, so a callback
with several capabilities is grouped in parentheses; the completeness test
covers the three original packages and is presentation evidence only, as the
v0 spec now says. Field-evolution evidence: the LLP 0001.011 §6 task touched
three type declarations and two function declarations (five, against the
RFC's target of three), with the old-client test unchanged; the RFC's count
is counterevidence-bearing and recorded in `examples/field_evolution`.

[observed] Not done: item 6 (the Rust bridge: reverse shim, contract file,
leases) beyond its specification; the `#[scoped]` aggregates of views; the
in-process child arena and native subprocess; Sunfish keying on the summary
hash; the store or partition reservation of LLP 0001.006 §2; measurement of
first-touch reservations against a frozen snapshot at exact2's scene sizes;
everything in the earlier "not planned" lists.

## Pilot profiling pass — 2026-10-22

[observed] ccheever asked for one bounded profiling pass before native work.
The five examples finish in under 100 ms each, so the pass used scaling
workloads in a scratch package: the key encoder round-tripping 3N values,
and a log scan that seeds a fake directory with 4N lines, decodes, splits,
classifies, and counts them in a `HashMap`. Release build, `laser test`
`elapsed_ms`, before → after:

| Workload | Before | After |
|---|---|---|
| key encoder, N = 25 | 487 ms | 41 ms |
| key encoder, N = 100 | 7,286 ms | 95 ms |
| key encoder, N = 250 | 41,217 ms | 224 ms |
| key encoder, N = 1,000 / 4,000 | not run | 784 / 2,670 ms |
| log scan, 4,000 lines | 2,657 ms | 229 ms |
| log scan, 64,000 lines | not run | 3.7–4.2 s |
| examples (each) | 32–151 ms | 28–146 ms |

[observed] Every cost was interpreter overhead in copying or root tracking,
not application work, and each grew with heap size. Pilot `Value` lists are
`Vec<Value>`, so each defect copied a whole collection per operation:
`Heap::inspect_place` cloned a place's root before projecting, so `xs[i]`
copied `xs`; `release_dead_views` read and walked every frame of every task
after every statement even with no view loans outstanding; a builtin method
call copied its receiver four to six times (receiver read, argument
collection, two constructor lookups that also formatted every user enum
variant, the intrinsic tuple, write-back); `reserve_checked` and `Heap::take`
copied to validate; `view.len` materialized its range; `ensure_initialized`
walked every value read; assertion captures snapshotted after their 256-entry
cap. Fixes keep observable behavior, reservation ids, and trap codes:
by-reference projection (`Heap::with_place`), an early return when no view
loans exist, moved instead of cloned operands, constructor resolution apart
from construction, a heap flag that skips the hole walk until the first
partial move, and receivers lent out of their place for in-place mutators
and pure length/element readers (`builtins::in_place`, `reads_in_place`)
and given back after the call. The 566 workspace tests and the conformance
goldens pass unchanged; `lending_tests` covers the lent paths.

[observed] A second shape, 5,000 iterations of encoding and decoding two
values from `main`, is linear but slow: 5.2 s of CPU before the pass, 1.25 s
after (about 250 µs per iteration). Its profile is allocation spread across
name-keyed environment lookups, `Tables` hashing, and per-call setup; two
exact fixes landed (function bodies behind `Arc` instead of cloned per call,
and no name allocation for one-segment paths). The remainder is the
tree-walking design — names resolved through string-keyed frames at every
use — and is left alone, as the pass was asked to be bounded.

[inferred] What remains is representation, not accident: a whole-collection
read (passing a list by value, `let b = a`, returning it) is still a deep
copy, and the key encoder still grows superlinearly at the top of the range
(1.6 s at N = 4,000, 6.3 s at N = 8,000; undiagnosed).
A shared copy-on-write list is the representation the native path must
choose anyway, so it is deferred to that measurement rather than retrofitted
here. A bytecode VM or JIT is not indicated by these profiles.

## First native path — 2026-10-22

[observed] After the profiling pass ccheever asked to "start the native
path". The [NOT-DOING scope movement](../rules/NOT-DOING.md#scope-movement--first-native-path-2026-10-22)
records the scope change. `crates/laser-native` lowers the checked AST and
sema tables to one native IR and prints it two ways, as decision 37 asks:
C lowering (`emit_c.rs`, `c_types.rs`, `runtime.h`) and Rust emit
(`emit_rust.rs`, `runtime.rs`). The system `cc` or `rustc` produces the
machine code. `laser test <pkg> --target native [--emitter c|rust]` runs the
package's tests natively and reports Pilot's record shape; `laser build <pkg>
--target native` builds `fn main(caps: Caps)` as a standalone executable;
a package without `main` is rejected. The key encoder's four tests pass
under both emitters; native statuses equal Pilot's for the key encoder and a
fault fixture, and a standalone `main` over the key encoder prints exactly
what `laser run` prints (tests in `laser-native` and `laser-cli/src/native.rs`).
The C binaries report no leaks (`leaks --atExit`) and run clean under
AddressSanitizer and UBSan. Nine of the positive conformance fixtures lower
today; the rest stop at `E_UNSUPPORTED`, most often at record types (30),
`Caps.fake()` (7), and individual library functions.

| P | Decision |
|---|---|
| P32 | The native IR makes representation and ownership explicit before either emitter runs: every place read is a copy, move (sema's `moves` table, an owned root, no projection), or clone; default- and `read`-mode non-scalar parameters are shared references, `inout` mutable references, `own` by value; `[]T` is a pointer and length passed by value. Both emitters print the same decisions, so the measurement compares emitters rather than two lowerings |
| P33 | A `match` or `for` over a place borrows it when no arm or loop body mentions the place's root, and otherwise copies (`match`) or is refused (`for`, `E_UNSUPPORTED`); bindings through a borrowed scrutinee alias it. This is Pilot's read-then-match exactly when the place cannot change underneath |
| P34 | Integer semantics are Pilot's on both emitters: native checked operations, then a range check for `i53` and `size`, with shifts through a 128-bit intermediate; division and shift-amount traps keep Pilot's codes. C flattens every operation into a temporary so evaluation, and therefore which trap fires first, stays left to right |
| P35 | The process is the native trap boundary (LLP 0001.004 §2): a trap or failed assertion reports one JSON line on stderr and exits (101 or 1); a test binary runs one test per invocation so a trap ends only its test. Program stdout carries only the program's output |
| P36 | C values are zero-is-empty: moving out of a place copies and zeroes it, and every generated drop is a no-op on zero, so drops at block exit and on every jump need no drop flags. `string`, `bytes`, and `List<u8>` share one byte buffer in C; Rust emit uses `String`, `Vec<u8>`, and `Vec<u8>` |

[observed] Measurements, release `laser`, Apple Silicon, under a load average
of 35–96 from other work on the machine (minimum of three runs; wall times
noisy):

| Workload | Pilot | C (`-O2`) | Rust (`-O`) |
|---|---|---|---|
| Key encoder round trip, N = 8,000 (24,000 values) | 3,560 ms, 149 MB | 20 ms, 3.5 MB | 10 ms, 3.4 MB |
| Same, N = 1,000,000 | not run | 370 ms, 244 MB | 290 ms, 197 MB |
| Standalone `main`, 200,000 small round trips | 96.6 s | 0.17 s | 0.13 s |
| Compile the generated key-encoder test program, optimized | — | 0.23 s | 0.65 s |
| Same, unoptimized | — | 0.12 s | 0.35 s |
| Binary size | — | 37 KB | 488 KB |

Lowering takes under 1 ms and emission 0.5–10 ms for either emitter; the
system compiler is the whole build cost.

[inferred] Decision 37 is not settled by this. Its measurement covers the key
encoder *and* the Rust-shaped slice, which does not exist yet, and three of
its criteria are unmeasured: the shadow pipe (incumbent Rust tests calling
the generated module), Sunfish phase times on a real build graph, and debug
information. On the key encoder, Rust emit compiles about 2.8× slower than C
lowering (outside the ~2× the author's lean in LLP 0001.018 §10 allows),
runs about 20% faster at a million values, uses about 20% less memory
(niche-packed enums against the C emitter's tag-plus-union), and needs no
generated drop code because rustc enforces the IR's ownership decisions a
second time. C lowering builds binaries a thirteenth the size. Neither maps
debug information to Laser lines yet; C can through `#line` directives,
Rust emit has no direct equivalent. The tie rule keeps C lowering as the
standalone route; ccheever chooses when the Rust-shaped slice exists.

[inferred] Native execution does not remove copying the IR asks for: the
benchmark's `assert decode(out) == Some(values)` still builds an owned copy
of `values`, because a variant payload is owned. Representation choices
(shared immutable lists, borrowed payloads in comparisons) are the next
measurable wins on either emitter.

[observed] Not done: records, objects, generics, closures, async, `Caps`
fakes in tests, most of the library, debug-line mapping, lockstep projection
comparison (step 13), and the log-explorer workload the proposal named, which
does not exist in this repository.

[observed] The bounded C1/C2 tooling changes requested by ccheever on
2026-10-23 make builds lower only `main`'s transitive checked call closure,
including contracts and the types its signatures and expressions need.
Tests and test-only helpers remain checked but are not lowered; native test
mode retains whole-package lowering. Build output defaults to
`<package>/target/native/`; `--out` overrides it, and the final JSON summary
or human report names the binary (CLI regressions in `tests/cli.rs`).

### Records, methods, and conformance lockstep — 2026-10-23

[observed] ccheever asked to "keep going onto records, etc." The native
lowering now covers `value` records (literals, shorthand fields, `{ ..base }`
updates, field reads and writes through any place, record patterns), record-
shaped enum variants, and the methods of non-generic `impl` blocks, with
receivers passed by the same mode rules as parameters. A lockstep script over
the 83 positive conformance fixtures compares each fixture that lowers
against Pilot: test verdicts (status and failure code) in test mode, and exit
status, trap code, and exact stdout in run mode. All 17 fixtures that lower
agree under both emitters; `laser-cli`'s `native_test_verdicts_equal_pilot`
holds the same comparison for the key encoder and every program in
`tests/native/` (records, methods, contracts, the integer and variant
library, faults). `laser test --target native` now reports `trap` and
`incomplete` where Pilot does.

| P | Decision |
|---|---|
| P37 | A `value` record is a nominal tuple in the IR: fields by declaration position, C structs and Rust tuple structs, with generated or derived structural equality. A literal written out of declaration order holds its values in locals first, so evaluation stays in written order as in Pilot; an update evaluates the base, then assigns each written field. `object` and `frozen` records are refused (`E_UNSUPPORTED`) until reference-counted cells and their access reservations exist natively |
| P38 | A failed `assert` traps (`E_ASSERT_FAILED`, exit 101) in a standalone program and fails the test in a test binary, which is what Pilot reports in each mode |
| P39 | Contracts follow Pilot's order: `requires` at entry, then each `old(e)` snapshot, the body, and `ensures` against `result` and the parameters' final values. With `ensures`, the body becomes an inner function so every `return` reaches the exit checks. A reached hole traps `E_HOLE_REACHED`; a test whose closure is incomplete is reported `incomplete` without running, by the same rule Pilot uses (`test_support::incomplete`) |
| P40 | `Option` and `Result` helpers (`unwrap`, `unwrap_or`, `ok_or`, `ok`, `err`, `is_ok`, `is_err`) lower to the `match` each one is, operands first, so neither emitter implements them. The integer library follows Pilot's `numbers.rs` formulas in both runtimes; wrapping is modulo the range's width, so `i53` wraps modulo 2^54 − 1 |

[observed] Rung 0 Q1 of [LLP 0008](0008-improvement-loop.rfc.md) adds
`list.slice` and integer `T.try_from(x)` to both native emitters. Slices
clone elements into a fresh list and preserve Pilot's `E_INDEX_OUT_OF_RANGE`
for reversed or out-of-range bounds, after evaluating both arguments.
Conversions check the destination range in a 128-bit intermediate before
narrowing, including `i53` and `size`. The `collections/list_slice*` and
`numeric/try_from` conformance fixtures, with Pilot goldens, also run in
`native_test_verdicts_equal_pilot`; the conversion matrix covers all 100
integer source/destination pairs at source extremes and every representable
destination boundary and its neighbors.

### Objects — 2026-10-23

[observed] `object` records lower natively. A handle is a pointer to a
reference-counted cell (C) or an `Rc` of an `UnsafeCell` (Rust); copying a
handle aliases the cell and equality is identity. Pilot's access
reservations run natively on paths inside objects, so conflicting accesses
through aliases trap with Pilot's codes (`tests/native/objects.lsr`: ten
tests, equal verdicts under Pilot and both emitters; the C binary is clean
under AddressSanitizer and UBSan and leaks nothing). 27 of the 83 positive
conformance fixtures now lower, and all agree with Pilot.

| P | Decision |
|---|---|
| P41 | An object cell is reference counted and freed with its last handle; cycles are not collected. This is decision 10's explicit-break-only counting arm; the object-domain cycle collector stays deferred, so orphaned cycles leak natively where Pilot's retention records report them |
| P42 | Reservations are Pilot's (`place.rs`) on paths inside objects, held on a stack and released when the call or guarded scope that made them ends: an `inout` argument reserves exclusively and a non-copyable read argument for reading, both until the call returns; a `for` over a collection inside an object iterates a copy under an iteration reservation, as Pilot reads before it iterates; a record update reserves its base object for reading while the written fields evaluate. Every access that crosses a handle is checked against the stack first. A `read`-mode binding that holds objects reserves each object it first reaches until the function returns (LLP 0001.019 §2); passing such a binding to another call is refused, because Pilot extends the scope into the callee and the native scope is per function |
| P43 | Pilot reserves each argument as it evaluates it, receiver first, so a later argument that reads a place an earlier `inout` argument holds traps `E_ACCESS_CONFLICT`, even for a local: `ys.push(ys.len())` traps. Locals cannot alias otherwise, so the native lowering decides this statically and emits the trap at the same point in evaluation order; it refuses the call when the overlap depends on run-time indices |

[observed] Native arguments snapshot copyable values before later operands,
resolve intermediate indexed bases before subsequent index expressions, and
check assignment targets before their right-hand sides. A conflicting write
still evaluates its index expressions before trapping. Nested object-handle
receivers, writes that can replace a held receiver's owning object handle, and
writes beside an indexed receiver are refused with `E_UNSUPPORTED` by both
emitters: the frozen address could dangle, or Rust cannot split the list borrow.
Complex object indexing, nested indexing under an exclusive reservation, and
list-to-view arguments through object handles are likewise refused when a
native reference or view could escape the supported reservation checks.
`tests/native/library_order.lsr` covers the ordering; the
`receiver_*_unsupported.lsr` fixtures record both the refusal and Pilot verdict.

[inferred] P43 looks like an artifact of Pilot's argument preparation order
rather than a rule anyone chose: Rust's two-phase borrows and Swift's
exclusivity model both accept `ys.push(ys.len())`, and LLP 0001.018's
dynamic-reservation row names aliases, dynamic indices, and foreign owners,
not a receiver read by its own argument. Native follows Pilot because Pilot is
the reference executor; changing the order in Pilot (prepare after all
arguments evaluate) is ccheever's decision.

[observed] Remaining blockers by the number of fixtures they stop:
`Caps.fake()` and the async host behind it (18), closures (`Fn` types, 7),
generic functions (5), byte-string and other literals (5), `view.to_bytes`
(4), frozen records (3), and single library functions.

[observed] Rung 2 B3: an enum with an unsupported payload type (`f64` in
the lexer's `TokenKind.Number`) left an empty variant table after shape
definition failed; later match lowering indexed that table and panicked.
Lowering now reports all shape-definition refusals before lowering bodies
that use those shapes. `tests/native/enum_float_unsupported.lsr` reproduces
the panic and requires `E_UNSUPPORTED` under both emitters, with a passing
Pilot verdict. The lexer still stops at `Float(F64)` on both emitters.
Independent probes also refuse `string.split`, `string.starts_with`,
`string.ends_with`, `list.last`, `list.pop`, prelude `Number` and JSON
`Value`, `env.get`, and filesystem `Dir`. No new native constructs are
implemented by this fix; the 23 public lexer fixtures have not been compared
natively because the lexer cannot yet produce a native binary.

### Q2 lexer native — 2026-10-23

[observed] Build 1 Q2 of [LLP 0008 §4](0008-improvement-loop.rfc.md#4-a-build)
lowers `f64` literals, enum/record/list payloads, arithmetic (including compound
assignment), negation, comparisons, `is_nan`, and `to_string` through both
emitters. Operations follow Pilot's `eval/expr.rs` and float formatting follows
`builtins/mod.rs`: NaN comparisons are unordered, zero division produces IEEE
values, and shortest decimal ties round away from zero. C disables contraction
and rounds an exact terminating decimal expansion before testing round trips;
Rust uses its standard formatter. `tests/native/floats.lsr` exercises NaN,
infinities, signed zero, subnormals, the largest finite value, and decimal ties.
The supported-payload regression is `tests/native/enum_float.lsr`;
`enum_float_unsupported.lsr` retains the early-shape refusal with `f32`.

[observed] The same path lowers `string.split`, `starts_with`, `ends_with`,
and the lexer's handwritten tests' `repeat`, plus `list.last`, `list.pop`, and
indexing a temporary owned list. Split retains empty fields and uses scalar
boundaries for an empty separator. Last clones an element; pop transfers it
and shortens the source. Repeat checks Pilot's output length bound before
allocation. Temporary indexing evaluates the list before the index and keeps
the list alive until its element is copied. The `strings`, `string_invalid_utf8`,
`list_ends`, `list_ends_conflict`, `temporary_index`, and `temporary_index_bounds`
fixtures in `tests/native/` compare verdicts and trap codes against Pilot.

| P | Decision |
|---|---|
| P44 | `f64` is scalar binary64 (`double` in C, `f64` in Rust); no fast math or implicit contraction. Rust records/enums derive partial equality and partial ordering so a float payload keeps IEEE equality, including nested NaN. C's formatter renders the same expanded decimal form as Pilot, including `NaN`, `inf`, `-inf`, and `-0` |
| P45 | Only standalone main lowering admits `env.get`, `caps.fs.read_dir`, and `dir.read`. Env and Fs carry no native storage; a Dir owns an open root directory descriptor and its canonical absolute spelling. Relative names normalize lexically, then a component walk uses `openat(O_NOFOLLOW)` from pinned descriptors. Symlink text is expanded with `readlinkat`; a descriptor stack rejects `..` above the root, and absolute targets must name that root or a descendant before restarting from its descriptor. No checked path is reopened by name. Anchored-resolution failures retain P24/Pilot error variants. Native test lowering refuses host operations and `Caps.fake()`; it never substitutes host authority for a fake |
| P46 | Prelude `Number` is an owned immutable record containing its exact lexeme; JSON `Value` is an ordinary recursive native enum. `number.from_i53`, `number.to_f64`, and `json.print` follow Pilot's validation and printing, preserving object order, duplicate keys, escaping, and number lexemes. JSON printing builds its text before extending the output list. JSON parsing, schema codecs, and `number.to_i53` remain refused |

[observed] Prelude shapes have distinct generated names and the access analysis
visits the recursive type graph once per type instead of recursing indefinitely.
`json_print` and `json_invalid_number` exercise the implemented JSON subset;
`json_parse_unsupported` records the retained refusal. `host.lsr` records the
host-in-test refusal and also supplies the standalone host lockstep fixture in
`crates/laser-cli/src/native.rs`. Its host lockstep covers outside leaf and
intermediate-directory symlinks, internal relative/absolute links, lexical
normalization, and filesystem error variants. `crates/laser-native/src/tests.rs`
uses test-only syscall shims to replace an opened component with an outside
symlink before the next open, and replaces the root name after acquisition;
both runtimes keep reading through their original descriptors. Absolute link
aliases (for example Darwin's `/var` → `/private/var`) may be canonicalized
only to derive a relative suffix, which is then walked from the held root;
that absolute spelling is never reopened. C's last-drop
check also verifies that the shared root descriptor closes. Both runtimes use
the component walk on Darwin and Linux; Rust declares libc directly, with
explicit Darwin and Linux/Android x86/ARM flags (also Linux RISC-V64), and
refuses unlisted ABIs rather than using guessed constants.

[observed] Round 3 retains search-only directory descriptors (`O_SEARCH` on
Darwin, `O_PATH | O_DIRECTORY` on Linux), so readable leaves beneath mode
0111 directories remain readable. Symlink expansion follows the platform's
limit (Darwin's `_SC_SYMLOOP_MAX`, with 32 as fallback; Linux 40). A
`faccessat(F_OK)` probe from the held parent classifies dangling links before
expanding their text: `link -> ../missing` returns `NotFound`, matching Pilot.
The probe grants no file-content access; every content open still uses the
no-follow descriptor walk. `host.lsr` and its CLI harness compare these cases
against Pilot first, including chains one below and one above the platform
limit. The Rust runtime compares canonical spelling bytes, matching C for
`a/b` versus `a-b`; the direct runtime regressions exercise that pair. A Laser
ordering expression over those directories remains refused by the shared
checker (`E_MISSING_BOUND`: `Dir` has no `Ord`), also covered by the host
harness; this change adds no language-level `Dir` ordering.

[observed] The fresh checkout held only the five handwritten lexer tests. The
rung's SPEC requires copying `fixtures/goldens.lsr` unchanged into the package;
that copy restores its intended 28 Pilot tests. Both standalone native binaries
match all 23 public JSONL goldens byte for byte with absolute `LEXER_INPUT` paths.
The CLI regression also compares the 26 tests that need neither fake authority
nor tracing under both emitters, using their unchanged AST bodies. Whole-package
`laser test ladder/02-lexer/laser --target native` still refuses host operations,
`Caps.fake()`, and the benchmark's `trace.value`; native trace/projection support
and test-capability fakes are outside this standalone Q2 extension. No native
28/28 claim is made.

### Q3 parser native — 2026-10-23

[observed] Build 1 step 3 of [LLP 0008 §4](0008-improvement-loop.rfc.md#4-a-build)
extends both native emitters to the fresh expression parser. All twelve
generic expression refusals were `ExprKind::Try`: `parser.lsr` lines 230,
275, 311, 377, 428, 472, 518, 571, 629, 659, 765, and 796 in the original
source. After those first refusals were removed, the same construct lowered
at the remaining `?` sites, including inside call arguments. The pattern
refusal was a string literal, first reached at `binary_op`'s `"||"` arm.

| P | Decision |
|---|---|
| P47 | `?` lowers to an owned `match`: success takes its payload, failure returns `None` or the original `Err` payload in the enclosing function's result type. It uses the ordinary return path, including `ensures` and lexical cleanup. C registers argument reservation marks for jump cleanup so propagation from a later operand releases earlier reservations. Implicit `From` error conversion remains refused explicitly; native does not yet lower its generated body. String literal patterns compare exact UTF-8 bytes, including embedded NUL; Rust expresses them as pattern guards, and C tests bytes before binding. A failed user guard must leave the scrutinee intact, so C clones owned bindings for guarded arms |
| P48 | An enum payload whose inline type graph reaches its enclosing enum is stored behind owned indirection: a heap pointer in C, `Box` in Rust. The shared IR's `Program::indirect` decides the edges; existing list/view/object indirection ends traversal. Constructors allocate, clone is deep, drop recursively frees, and equality/ordering stay structural. Bindings transparently access the payload; nested destructuring through an indirect payload is refused until it can be lowered without unstable Rust box patterns (bind it, then match it) |
| P49 | A single indexed projection across one object handle accepts effect-free integer indices: literals, local/field reads, checked arithmetic, and collection lengths. These cannot mutate or replace the indexed base during evaluation; both emitters evaluate the index once and retain reservation and bounds checks. Calls and blocks that could mutate the base, nested handles/indexing, and unresolved overlap with a held computed index remain refused. Later arguments still use P42–P43's reservations and ancestor-write refusals |

[observed] `list.extend` takes its second operand by `own`, as sema and
Pilot's `builtin_owned_args` require, then clones its elements into the
receiver as Pilot's `collections.rs` does. `list.join` supports string
elements and preserves separators, empty strings, UTF-8, and embedded NUL;
other element types remain refused until native has Pilot's `Value::display`.
The new `parser_try`, `string_patterns`, `recursive_values`, `object_index`,
and `list_extend_join` lockstep fixtures exercise values, alias conflicts,
bounds, and reservation release. `try_conversion_unsupported`,
`recursive_pattern_unsupported`, `object_index_effect_unsupported`, and
`list_join_display_unsupported` record the retained refusals and Pilot verdicts.

[observed] The fresh package lacked its generated tests; copying
`fixtures/goldens.lsr` unchanged restores 46 passing Pilot tests. Both native
binaries match all 40 public goldens and seven of ten withheld goldens by
`diff`. The same three withheld mismatches occur under Pilot, byte for byte:
`e09_reserved_value`, `e13_list_missing_comma`, and `e17_depth`. The
[filesystem issue](../issues/20261023-parser-disagrees-with-three-withheld-goldens.md)
records their source-level causes. The CLI regression compares all 50 native
outputs against Pilot, records those three oracle mismatches explicitly, and
compares all 43 tests that need neither fake capabilities nor tracing.
Whole-package native test mode still refuses host operations, `Caps.fake()`,
and `trace.value`, as in Q2. No native 46/46 or 50/50 oracle claim is made.

[observed] `cargo build --workspace`, `cargo test --workspace`, and
`npm run check` pass. All 50 standalone parser inputs run cleanly under
AddressSanitizer and UBSan with the generated C path. The `leaks` tool could
not acquire the process task port on this machine, so no leak-tool result
is claimed.

### Q3 parser native performance — 2026-10-23

[confirmed] ccheever, 2026-10-23: Build 1 step 4 targets the unchanged fresh
parser's native C binary within twice the fresh Rust arm's time on the
6,000-item benchmark, with both emitters preserving all existing outputs.

[inferred] P50–P56 are the lane's implemented choices; they are not human
ratification of a new language contract.

| P | Decision |
|---|---|
| P50 | A default/read argument may borrow a non-scalar value place without crossing an object when no later operand mentions its root; otherwise copyable arguments retain their snapshots. A match consumes a sema-proven owned move before considering a borrow. Matching through an immutable value reference with no objects may borrow even when arms mention other fields of that root. Object crossings, reservations, bounds, and operand order retain P42–P49 |
| P51 | The C byte-buffer representation keeps its pointer/length/capacity footprint and zero-empty moves: capacity zero denotes an immortal literal or empty value, capacity `UINT64_MAX` denotes up to eight inline bytes in the pointer slot, and other positive capacities own heap storage. String and immutable-byte reads use `buf_data`; clones of static/inline values copy the representation, and mutable byte lists always own separate heap storage. Converting strings/bytes/views to a mutable list materializes that storage. Rust retains `String` and shares literal reference operands through per-site immutable `LazyLock<String>` values |
| P52 | `list.extend` consumes its owned source's elements instead of cloning and then dropping them. C reserves geometrically once, transfers the elements, and clears the source length before cleanup; Rust uses consuming `Vec::extend`. Any source snapshot required by P32 has already happened before this transfer, so source-visible values and object identities are preserved |
| P53 | String concatenation may consume a temporary receiver, or an owned local that the assignment immediately replaces when P50 already proved later operands cannot touch it. The shared IR records this as `StrAppend`; both emitters reuse capacity with amortized growth. Receivers whose old value remains observable retain ordinary concat/snapshot behavior |
| P54 | The shared native IR may move a whole owned local `List<u8>` into `bytes.from_list` at its last access. This bounded pass excludes accesses in repeating regions and any local that is ever borrowed, except mutable operands of `list.push`, `list.extend`, and `json.print`, which cannot retain a view. Stores count as accesses after their RHS. Other reads retain P32's copy/clone decisions; in particular a surviving source, retained view, or repeated conversion still copies |
| P55 | C generic lists start at eight elements on their first push, then grow geometrically; byte buffers retain their four-byte starting capacity. The parser's common five-to-seven-field JSON objects thereby avoid a second allocation. Capacity remains private runtime storage |
| P56 | A leaf `len` operation needs its access check but no temporary read reservation: there are no later operands or reentrant operations before it returns. Read-scoped roots retain the original path. After lowering, a closed program with no reservations, guarded regions, or read scopes omits dynamic reservation checks on both emitters; bounds, indices, and statically emitted conflict traps remain. Hand-built IR defaults to retaining checks |

[observed] Generated-C timers and allocation counters locate repeated token
and literal snapshots, recursive AST clones during resolution, cloned owned
`extend` payloads, numeric formatting, and JSON buffer copies. The C formatter
now renders integers directly, and exact integral floats strictly below
2^53 use that spelling (including signed zero); other floats retain the
existing shortest-round-trip algorithm. JSON output batches unescaped spans,
transfers its completed temporary into an empty destination, and still builds
and validates the text before modifying that destination. UTF-8 validation
skips complete ASCII words while retaining the first-invalid-byte result.

[observed] Parser measurement artifacts and the fresh Rust source are
unchanged. The three pre-existing withheld-golden disagreements documented
above remain source-level defects, not goldens to update during this pass.
The native read regression covers immutable matches, owned recursive
payloads, small/empty/NUL/UTF-8 strings, independent mutable byte conversions,
integer boundaries, repeated conversions, and concat snapshots.

[observed] `sample` could not acquire the process task port. Generated C was
compiled with `-O2 -g -ffp-contract=off`; generated-function timers measured
process CPU, excluding selected child functions. Timer wrappers add overhead,
so these phase times are diagnostic, not throughput measurements:

| Phase | Before CPU ms | After CPU ms |
|---|---:|---:|
| Parsing, including token snapshots | 532.9 | 99.1 |
| Name resolution | 200.8 | 33.3 |
| JSON value construction and float formatting | 555.6 | 244.3 |
| JSON serialization | 131.7 | 101.6 |
| Output conversion and finalization | 121.6 | 2.6 |
| Lexer | 82.9 | 48.6 |
| Cleanup and declaration/result copies | 182.0 | 56.4 |

[observed] Counted `lsr_alloc` calls (not list/buffer `realloc` calls) fell
from 9,354,035 to 220,800 in parsing, 2,412,001 to zero in resolution,
3,162,016 to zero in JSON value construction, and 750,083 to 65,905 in the
lexer. The final whole-AST result copy disappears, as do 864,015 cloned
owned span-field payloads and the full 15,993,569-byte output conversion
copy. All 30,000 integral-float displays avoid the 1,100-digit search.
An isolated generated-C capacity ablation measured 468.2 → 429.5 ms CPU
(five-run medians) for four versus eight starting elements. A fixed-list
producer specialization showed no clear benefit and was removed.

[observed] Five-run back-to-back cohorts, capturing stdout and checking
every result against `bench/golden.json`:

| Program | Before CPU median ms | Final CPU median ms | Final wall median ms |
|---|---:|---:|---:|
| Native C | 1,635.4 | 458.1 | 1,835.8 |
| Rust emit | 1,458.2 | 915.9 | 4,301.7 |
| Fresh Rust arm | 177.8 | 184.1 | 650.8 |

[observed] The final cohort runs C, Rust emit, and the Rust arm consecutively
five times. Wall ranges were 1,461–3,237 ms, 2,864–5,955 ms, and 431–1,315 ms
respectively. The Rust arm was built with `cargo build --release` through a
scratch manifest referencing its unchanged source: its original manifest is
rejected as an unlisted member of the enclosing workspace. The C target is
**not met**: 2.82× the Rust arm by wall median, 2.49× by CPU. C CPU improves
3.57× and Rust emit 1.59×; wall-time variation prevents a stable wall-speedup
claim. The remaining profile is dominated by constructing and serializing
the Laser author's intermediate JSON `Value` tree; the Rust arm's
`parser.rs::write_expr` writes directly into a preallocated string.

[observed] `cargo test --workspace` passes. Both emitters preserve all 50
fixture outputs, including the three existing oracle disagreements. The C
binary is clean under AddressSanitizer and UBSan on all 50 fixtures and the
large benchmark, and its benchmark output is byte-identical to the golden.

## Pilot call representation — 2026-10-23

[confirmed] ccheever, 2026-10-23: assigned Build 3 of LLP 0008 §4 to the
`lane-pilot-speed` worktree, with the supplied parser/depth probes as
acceptance, unchanged observable behavior, and no baton-thread redesign.

[inferred] P57 is this lane's implemented representation choice; it does
not ratify a language policy or alter P1–P56.

| P | Decision |
|---|---|
| P57 | Pilot caches checked lexical addresses, frame layouts, parameter modes and bindings, and dense node facts when loading a program. Checked locals use frame slots; dynamic session/capture/contract names retain named access. Frames remain in the world across suspension; only cleared frame storage is recycled. Function declarations, including async bodies, are shared through `Arc`. Logical list copies share `Arc<Vec<Value>>` storage and detach before every write, including nested projections and partial moves. This changes representation only: argument snapshots, reservations, heap identities, root traversal order, contracts, trace evidence, traps, and cleanup stay as in P1–P56. Selected complete CLI tests share immutable loaded code and tables, each with an independent world |

[observed] The supplied `ladder/04-parser/bench_pilot` initially failed checking: seven
references to `json_int`/`json_text` had no helpers and three assertions
used `string.len`, which does not exist. The initial release run reported
0 passed, 3 incomplete, 10 errors, 101 ms. Copying the two helpers from
`ladder/04-parser/laser/main.lsr` and using `byte_len` repairs the harness;
the parser and the three inputs are unchanged. Measurements below use this
same repaired package before and after evaluator changes.

[observed] `sample` could not attach in the sandbox. Temporary nested
exclusive-time counters on the release evaluator's 1,000-depth test
attributed 36.2% to argument reads, 21.5% to function setup, 6.6% to the
expression wrapper, 6.4% to expression dispatch, 6.0% to other place reads,
3.0% to named-call setup, 3.0% to path binding, and 1.2% to name lookup.
These are instrumented wall-time shares, not a statistical CPU sample.
The parser refuses expression depth above 100; the larger supplied inputs
still exercise the lexer and its many small helper calls. Byte-list reads
were copied into call operands and often immediately discarded when the
callee bound an alias; sharing list storage removes that measured cost.
The counters were removed. No profile evidence called for changing the
baton-thread scheduler.

[observed] The first repaired-package readings, before evaluator edits,
were 2,067 / 3,140 / 10,598 ms per depth-200/500/1,000 test, 8,300 ms for
all three together, and 758 ms for subscription. Concurrent machine load
made single wall-time readings unstable; the saved before binary was
therefore re-run alongside every stage. Three paired repetitions, medians
of CLI `elapsed_ms` (release build), in the first paired comparison:

| Stage | Depth 200 | Depth 500 | Depth 1,000 | All three | Subscription |
|---|---:|---:|---:|---:|---:|
| Before | 313 | 737 | 1,826 | 3,498 | 99 |
| Shared list snapshots | 246 | 378 | 1,021 | 718 | 95 |
| Cached parameter setup, slots, recycled frames, shared async declarations | 315 | 365 | 710 | 894 | 99 |
| Dense facts and generic/schema guards | 324 | 314 | 457 | 1,286 | 130 |
| Shared test-program setup and direct uncaptured calls | 270 | 324 | 517 | 1,474 | 61 |

[observed] A second counter run put function setup at 1.5%, expression
bookkeeping at 21.7%, dispatch at 12.9%, named-call setup at 8.6%, and
read-access checks at 7.4%. A remaining successful path lookup still
formatted its name, and `is_place` cloned a `Place` to test existence.
The final change borrows places for these tests, formats names only for
errors, and bypasses expression bookkeeping only with no active assertion
capture, type/schema binding, view conversion, or temporary-view tracking.
The ordinary trap-span attachment remains in both paths. A checked function
named `None` is deliberately excluded from direct dispatch: the existing
path evaluator gives the unit constructor precedence and traps when it is
called; a regression pins that existing verdict rather than changing it
inside a representation pass.

[observed] Final comparison, three new paired repetitions alternating the
saved before/final binaries after local build/test jobs finished, medians
in milliseconds:

| Workload | Before | Final | Speedup | Before/final child CPU ms |
|---|---:|---:|---:|---:|
| Depth 200 | 329 | 228 | 1.44× | 301.197 / 229.902 |
| Depth 500 | 620 | 266 | 2.33× | 618.396 / 276.750 |
| Depth 1,000 | 2,221 | 497 | 4.47× | 1,677.309 / 400.764 |
| All three, one `laser test bench_pilot` | 4,040 | 781 | 5.17× | 2,581.188 / 717.990 |
| `laser test examples/subscription` | 113 | 57 | 1.98× | 113.172 / 68.541 |

[observed] **The requested 10× end-to-end performance threshold is not
met.** A no-match test filter spends about 90–100 ms checking the same
package before evaluation; 10× on the smaller cold probes would be below
that cost even with zero evaluation time. The full-package CPU improvement
is 3.59×; wall time remains sensitive to other machine work. No claim is
made that the original author's 13-minute workload has been reproduced.
The supplied parser's explicit depth-100 refusal is unchanged.

[observed] Measurement logs, raw records, saved stage binaries, counter
output, and paired rows are retained under ignored `target/pilot-speed/`.
`paired-measurements.jsonl` holds the first 75 measurements;
`fast-paired-measurements.jsonl` holds the intermediate fast-path run;
`acceptance-paired-measurements.jsonl` and `acceptance-paired-summary.json`
hold the final 30 paired measurements. `binary-hashes.json` identifies
both final comparison binaries. All timed test commands passed.

[observed] Final verification: `cargo build --workspace` and `cargo test
--workspace` passed (626 passed, 1 existing ignored timing test), including
native lockstep and the conformance goldens; no file under
`tests/conformance` or `tests/native` changed. All five example packages
passed and their 856 output records were byte-equivalent as JSON after
removing only `elapsed_ms`, including trace, enforcement, and retention.
All 166 differential-corpus case records matched the saved before run,
excluding only the generated embedding's process-specific path. Counts:
21 embedded, 145 refused, 18 equal (60 tests), 1 pre-existing divergence
(`evaluation_order.lsr`), 2 pre-existing model-budget unknowns
(`finite_frame_budget.lsr`, `frame_budget.lsr`), 0 errors. The corpus script
therefore retains its pre-existing nonzero exit rather than being described
as green.

[observed] The sandbox cannot write this worktree's real Git index, which
lives outside the writable root. New files remain untracked in that index;
the repository check uses a disposable index/object directory under
`target/pilot-speed/check-git/` so it inspects the new files too. No commit
was made. `npm run check` passed with that index in 17.17 s (124 LLP
documents, 0 reference/metadata errors, all cap and issue checks passed).


### Checked assignment places — 2026-10-23

[observed] Retrospective 2 adopted D1's checked-place order two seats to one
([Astra](reviews/0008-retro-02.astra.md),
[Grok](reviews/0008-retro-02.grok.md),
[Fable](reviews/0008-retro-02.fable.md)); the panel decision and the
orchestrator's disposition are in
[LLP 0008](0008-improvement-loop.rfc.md#retrospective-2--2026-10-23-the-matched-native-comparison-read-by-the-panel).
[confirmed] ccheever, 2026-10-23, assigned this lane to implement the adopted
contract in Pilot and both native emitters, preserving reservation, cleanup,
and trace behavior outside this ordering case.

| P | Decision |
|---|---|
| P59 | [observed] Adopt the retrospective 2 majority's contract: evaluate the base and each index once in written order; validate the indexed/projected destination and establish its applicable reservation; evaluate the RHS; store. The same place rule covers plain and compound assignment, nested record/list projections, and assignment through an object handle. Each `inout` place is validated at its position among arguments. Compound assignment reads the old value before the RHS. An invalid destination therefore wins over a faulting RHS. Fable dissented: under value semantics an indexed assignment is a functional update that cannot run before the value exists, so bounds validation belongs to the final store; the majority's rule needs a hoisted check in both native targets. |

[inferred] A validation-only heap traversal implements the chosen order in
Pilot without cloning the old aggregate or reading moved siblings. Existing
write reservation checks still precede that traversal and are repeated at
the store. The native IR captures a compound assignment's old scalar in a
local after validation; both emitters reuse the target's saved indices for
that read and the final store. Native lowering keeps its explicit
`E_UNSUPPORTED` refusals for unstable object handles and complex indexing
across them, whose destination cannot be retained faithfully.

[observed] The original six fixtures in `tests/conformance/evaluation/` pin
effectful index/value order, invalid plain assignment, `inout` before/after
a faulting value, invalid compound assignment, and `rows[i].cells[j]` with
invalid `i`.
The round 2 fixtures `nested_assignment_final_bounds`,
`object_assignment_bounds`, and `object_compound_bounds` add record-level
coverage of the final-index validation, including object-handle targets.
`tests/native/assignment_order.lsr` checks these cases against Pilot in C
and Rust, plus successful nested stores. `semantics/DIVERGENCES.md` preserves
D1's original observation and records this disposition; no Lean source
changes are needed.

[observed] In the initial P59 validation, all 11 new native lockstep verdicts
agreed under Pilot, C, and Rust: three pass, seven trap `E_INDEX_OUT_OF_RANGE`, and one traps
`E_DIVIDE_BY_ZERO`. The existing native lockstep suite also passes, including
the explicit unsupported receiver/handle cases. All five example packages
pass; their 856 structured records are unchanged after removing revision
and timing fields. Replaying all 165 existing conformance/subscription-negative
fixtures against the saved before binary changes no records, exit codes,
or application output. The six new expected-record files add 165 records;
no existing golden was edited.

[observed] Round 2 attaches the assignment target's span to place-formation,
validation, compound-read, and store traps. The statement fallback did not
run because `?` inside the statement match returns from `stmt` before its
trailing `map_err`. Only the trap site and terminal span change in the three
original bounds goldens; index-expression traps keep their own sites.
Pilot runtime tests additionally exercise reinitializing a moved `xs[0]`,
a compound read from a moved leaf, and a store invalidated by its RHS.

[observed] Review C's three concrete programs agree before and after this
round under Pilot, C, and Rust. `assignment_moved_leaf` is rejected with
`E_MOVE_OUT_OF_PLACE`: a non-copyable indexed field cannot be moved out.
`assignment_moved_base` traps `E_DIVIDE_BY_ZERO`: its record contains only
copyable fields, so binding `c` copies `b`. `assignment_call_rhs` traps
`E_INDEX_OUT_OF_RANGE` before calling `boom`: lowering the RHS builds an
expression and allocates locals, rather than spilling statements before the
assignment's probe. These programs now have conformance records. The two
executable cases and a compound variant of the faulting-call case also join
the native lockstep fixture (14 tests: three pass, nine bounds traps, two
division traps). The rejected program has a CLI test comparing the diagnostic
under all three target modes, since an invalid program cannot enter the
executable native lockstep harness. No native lowering change was needed.

[observed] Round 2's five example packages have unchanged exit codes,
application output, and 1,014 structured records (85 check, 856 test, 73 run),
after excluding revision and timing fields. The subscription comparison
uses its top-level package files, excluding the independent negative cases.

[observed] The before/after `scripts/verify-corpus.sh` counts are respectively
21/26 embedded, 145/146 refused, 18/24 equal (60/68 tests), 1/0 divergent,
2/2 unknown, 0/0 errors. The only existing case whose verdict changes is
`semantics/corpus/evaluation_order.lsr`: divergent to equal on both tests.
Five new fixtures embed; the nested `Row` fixture is outside stage 0.
The Lean model hash is unchanged. Both script runs exit 1 because of the
existing `finite_frame_budget.lsr` and `frame_budget.lsr` unknowns.

[observed] Round 2's corpus run reports 27 embedded, 151 refused, 25 equal
(69 tests), zero divergent, two unknown, and zero errors. The faulting-call
fixture adds one embedded/equal case; the other five new fixtures are
refused. The same two frame-budget unknowns account for exit 1.

[observed] The real Git index is outside this worktree's writable sandbox.
New files remain untracked there; the repository check uses a disposable
index/object directory under `target/p59-round2/` that includes them.
No commit was made.

[observed] Round 3 moves statement dispatch into `stmt_inner`, so every
early return and `?` passes through `stmt`'s empty-span fallback. Compound
arithmetic now gets the statement span, matching native lowering. Assignment
reservation failures get the target span; direct view backing formation and
reads get the initializer span; call-argument place formation and reads get
the argument span. Existing expression spans and the P59 evaluation order
are preserved. Whole-local assignment still skips projected-place validation
so a moved local can be reinitialized.

[observed] `evaluation/compound_divide_by_zero` pins `E_DIVIDE_BY_ZERO` at
`[8,3]–[8,16]` (the before binary reported `[1,1]–[1,1]`); its concrete program
also joins `tests/native/assignment_order.lsr`. The exact missing-row view
program in review is rejected by the checker with `E_TYPE_MISMATCH`:
`List<i53>` does not implicitly become `[]i53` in a local binding.
`evaluation/view_missing_row` pins that diagnostic at `[9,21]`.
The Pilot test `direct_view_binding_place_faults_have_the_initializer_span`
replays this fixture without checker tables, plus a direct indexed backing
read, and checks `E_INDEX_OUT_OF_RANGE` at each initializer.

[observed] Comparing all 120 pre-existing runtime golden files changes only
the trap site and terminal span in these seven files; all other record fields
are preserved. Coordinates are one-based line and column pairs:

| Golden under `tests/conformance/` | Before | After |
|---|---|---|
| `evaluation/inout_before_value` | `[10,3]–[10,25]` | `[10,9]–[10,14]` |
| `forms/record_update` | `[36,34]–[36,47]` | `[24,3]–[24,12]` |
| `read/alias_write` | `[19,3]–[19,22]` | `[13,3]–[13,10]` |
| `read/listener_write` | `[19,20]–[22,4]` | `[21,5]–[21,12]` |
| `semantics/bounds` | `[17,3]–[17,16]` | `[17,10]–[17,15]` |
| `views/result_alias_write` | `[1,1]–[1,1]` | `[28,3]–[28,24]` |
| `views/result_return_delivery` | `[35,52]–[38,4]` | `[37,5]–[37,26]` |

[observed] Round 3's workspace build and tests pass, including conformance,
the view-binding span regression, and native Pilot/C/Rust verdict comparison.
The repository gate inspects all new files through a disposable index under
`target/p59-round3/`; its Git wrapper excludes the cap regressions' temporary
repositories from that index. Budgets (686 source files), all 22 cap
regressions, issue formatting, and standalone reference/metadata validation
pass individually. The combined gate exceeds 60 seconds under concurrent
native-test load while starting its reference check. After native testing
finishes, the final combined gate passes in 47.60 seconds. No commit was made.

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


### String byte views and substrings — 2026-10-23

[observed] The rung 1 recount, `ladder/01-subscription/CLASSIFICATION.md`
§3.1, identifies K:39 and B:34's byte/list iteration copies and S:327–330's
prefix-removal round trip. This lane implements the bounded library additions
requested on 2026-10-23 across sema, Pilot, C, and Rust.

[inferred] P58 is the lane's implemented choice, pending human ratification.

| P | Decision |
|---|---|
| P58 | `bytes` and `[]u8` iterate in order with `u8` elements and the existing backing-place iteration reservation. `string.view() -> []u8 @self` follows `bytes.view()`'s stored/escape rules. C materializes string storage through its place before exposing a view, so P51 inline bytes cannot dangle when the struct moves; Rust borrows `String`'s bytes. Native explicitly refuses computed temporary or object-aliased string/bytes backing, replacement/inout mutation, owner moves, and list push/extend after lending (conservatively for the remainder of the function), because its view does not retain Pilot's immutable payload and Rust cannot borrow list elements across growth. Loop backedges seed outer backing loans before checking writes. Lexical depths reject binding a view outside its backing scope, including owned iteration and match bindings and copied view aliases. The Rust header ties the result lifetime to the declared `@origin` input, including methods and contract wrappers. A call or method returning a view refuses an origin argument that must be copied into a statement temporary for later operands, except immortal string literals. Prefix/suffix stripping returns an owned `Option<string>`, including empty matches. `string.slice(start: size, end: size) -> Result<string, Utf8Error>` copies a valid byte range; failures reuse `Utf8Error.InvalidAt { offset }` from `string.from_utf8`, checking invalid/reversed start before invalid end. There is no pre-existing `StringError`; this uses the existing error shape and `E_UNWRAP_ERR` on unwrap rather than adding an error type or trap code. |

[observed] `tests/native/string_views.lsr` and `string_substrings.lsr` are
lockstep fixtures; matching conformance fixtures cover UTF-8, NUL, empty
inputs, misses, ownership, and invalid byte ranges. The
`bytes_view_literal_growth_unsupported.lsr` regression requires a native refusal
for byte-list growth; `bytes_views.lsr` retains literal-storage and list-copy
checks. The C emitter
regression `c_emitter_pins_inline_string_views_across_reallocation` uses actual
inline string producers (`from_utf8`, `strip_prefix`, `to_string`), both direct
views and views returned through a shared parameter, then injects growth at the
IR boundary. Public lowering refuses that growth for both emitters. All supported
native view fixtures and the owned-substring regressions run under AddressSanitizer
and UndefinedBehaviorSanitizer as well as ordinary C builds. The corpus case
`semantics/corpus/string_views_substrings.lsr` records Pilot's verdicts;
string-library extraction remains outside the current Lean model.

[observed] K:39 and B:34 now iterate `s.view()`; the subscription's sequence
and row prefix sites use `strip_prefix(...).unwrap()` after their unchanged
prefix checks, and the round-trip helper is removed. The three programs'
tests and other behavior are unchanged. The two pre-existing orphan-cycle
trace fixtures expose parse-local definition numbers: four new methods and
their receiver definitions advance the user type numbers by eight (885→893,
886→894). Only those incidental numbers change in their expected records.


[observed] The unchanged tests pass under Pilot for key encoder (4), baseline
(8), and subscription (15). C and Rust each pass key encoder's 4 and baseline's
8 tests. Both native subscription commands still report `E_UNSUPPORTED` for
existing unlowered types including `Map` and `Handle`; this library addition
does not claim native support for the subscription runtime. The corpus's
three Pilot tests pass and `laser lean` names `string.view` as unsupported.


[observed] Round 2 regression fixtures (2026-10-23) retain both reviewers' programs:
`string_substring_owned.lsr` checks long heap-backed results from all three
substring APIs after dropping or replacing the source. `lsr_substring` explicitly
copies the range before optional inline compaction; the committed `lsr_buf_lit`
already copied long strings, so that review concern is pinned without relying on
its literal-named helper. `string_view_loop_unsupported.lsr` (plus `while` and
unbounded-loop variants), `string_view_growth_unsupported.lsr` (plus `extend`),
`string_view_move_unsupported.lsr` (plus push and scoped-wrapper moves), and
`string_view_copied_argument_unsupported.lsr` (plus byte and method-receiver
origins) pass in Pilot and require a named native refusal before either system
compiler. `string_view_inline_growth_unsupported.lsr` preserves the three inline
producers verbatim; its shared-parameter variant has the same refusal.
`string_view_inline.lsr` checks those producers in Pilot/C/Rust and supplies the
C emitter regression's typed IR before growth is inserted. These refusals bound
P58's native support; they change no Pilot semantics.

[observed] Round 3 regressions (2026-10-23) extend P58's native boundary to bytes
backing as well as strings. `string_view_block_scope_unsupported.lsr` and
`string_view_iteration_scope_unsupported.lsr` retain the reported heap-backed
programs (using newlines in place of semicolons, which Laser rejects); inline,
bytes, initializer, foreach, match, and copied-alias scope fixtures cover the
same cleanup boundary. `bytes_view_replace_unsupported.lsr`,
`bytes_view_move_unsupported.lsr`, `bytes_view_growth_unsupported.lsr`, and
`bytes_view_inout_unsupported.lsr` retain immutable-payload cases that Pilot can
keep alive but the native view cannot. `view_result_origins.lsr` exercises the
explicit Rust lifetime for first/second inputs, bytes, view inputs, inout,
methods, and contract wrappers. `string_views.lsr` includes `lend("abc")`.
These fixtures use the existing Pilot/native lockstep and C sanitizer harnesses;
no checker or Pilot lifetime policy changes.


### Exact float to integer conversion — 2026-10-23

[inferred] **P62**, decided by the orchestrator under
[LLP 0008's operating rule](0008-improvement-loop.rfc.md#10-status-log),
**pending ccheever's ratification**: `int.try_from(f)` returns `Some` only
when the float is finite, integral, and in the destination's range, for every
integer kind. Fractional inputs return `None`, as do NaN, infinities, and
out-of-range inputs. Negative zero converts to zero. Choose rounding explicitly
with `f64.floor` or `f64.ceil` followed by `try_from`.

[inferred] The orchestrator's reasoning is LLP 0001.002
[§6](0001.002-fire-language.spec.md#6-numeric-semantics)'s own words:
"no implicit widening or narrowing"; `x as i64` and `i32.try_from(x)` are the
conversions, and `as` is permitted only where it cannot fail. An exact fallible
conversion preserves the source's value when it succeeds and exposes loss as
`None`. The alternative was Pilot's previous truncation toward zero
(`i53.try_from(7.5) == Some(7)`). It was not chosen because it silently discards
the fractional part within the conversion; explicit floor/ceil makes the
rounding choice visible. This resolves D2 in favor of the Draft model's
`None` for the witness, rather than treating either implementation as authority.
The spec's general wording that float conversions "trap" is interpreted for
the fallible `try_from` API as `None`; an explicit unwrap can still trap.

[observed] Pilot's shared integer intrinsic and both native emitters now
require integrality before converting. C additionally guards a safe wide
integer range before its float cast, then checks the exact destination bounds;
this avoids undefined casts and rounded floating upper bounds for i64/u64.
The numeric conformance fixture covers all ten integer destinations, the D2
witness and its negative, integral seven, negative zero, NaN, both infinities,
i53's ±(2^53−1) endpoints and ±2^53, 2^53+1, u8 boundaries, huge finite inputs,
i64/u64 boundaries, and single source evaluation. Binary64 rounds the literal
2^53+1 to 2^53; neither is in i53's range. The corpus case records Pilot's
verdicts without requiring a change to the Lean model in this lane.


[observed] The new conformance fixture passes all 23 tests under Pilot, C,
and Rust. Its Pilot structured records are checked in. The corpus uses only
i53/u8 destinations so it can enter stage 0 once float extraction lands:
all 11 Pilot tests pass; the current `laser verify` explicitly refuses all
11 for `Float(F64)` rather than producing an agreement claim.

[observed] A grep of every `.lsr` under `examples/` and `ladder/*/laser/`
finds no example conversion calls and nine ladder calls, all converting
`size` indexes/offsets to i53 in the lexer and parser. No program depends on
fractional-float truncation. All five example packages (34 tests) and four
ladder packages (97 tests) pass under Pilot; ladder files are unchanged.


[observed] `cargo build --workspace` and `cargo test --workspace` pass,
including native Pilot/C/Rust verdict comparison, the new C conversion case
under address/undefined sanitizers, and the Pilot regression that now checks
explicit floor/ceil before conversion. `python3 ref-check` passes. Both
`node scripts/check.mjs` and `npm run check` pass all 22 caps regressions,
issue formatting, and reference/metadata validation, but budgets fail on two
unchanged HEAD files: `ladder/04-parser/changes/laser-T4/exact_lexer/parser.lsr`
(1,865 lines as counted by caps) and
`ladder/04-parser/changes/rust-T4/exact_lexer/src/parser.rs` (1,542).
New files are included through a disposable index/object directory under
`target/d2-check/`; the shared Git index is unchanged. No commit was made.

### Build 6 append and lowering — 2026-10-23

[observed] LLP 0008's Build 4 and the T4 author's
[diary](../ladder/04-parser/changes/laser-T4/DIARY.md) identify the append
cost and six native gaps. The implementation and measurements are confined to
the native path; sema and Pilot semantics are unchanged. The existing eight
issues have 2026-10-24 filenames in this checkout, despite the Build 4 record's
date. This lane was assigned decision row P61.

[inferred] P61 is an implemented native representation decision, pending human
ratification, extending P53's proof rather than changing string value semantics.

| P | Decision |
|---|---|
| P61 | Replacing a string local, `inout` parameter, or field/index place with its own concat chain uses `StrAppendPlace` when every suffix avoids the destination root, every earlier suffix borrow stays stable across later suffixes, and the source and destination have equal field paths and effect-free identical indices. Evaluate every suffix once, in order, before taking storage; `?` or another early exit therefore leaves the original place intact. Object aliases require a stronger proof: only closed literal suffixes reuse an object field, including through a default-mode shared handle and a normalized `StrAppend(Read(place, Use::Clone), suffix)` receiver; other object suffixes keep snapshots. Earlier suffixes already held in owned temporaries keep their snapshots; a borrowed suffix whose root is mentioned later, crosses an object, or lacks a stability proof retains the original concat chain. Buffer-view backing remains refused by P58. C grows geometrically, and Rust uses `mem::take` and `push_str` after operand preparation. Mutable byte lists always own separate storage, so C byte push needs one capacity branch rather than string-storage discrimination and an unconditional generic grow call. Byte extend borrows a literal, immutable bytes conversion, or clone source only for its leaf bulk copy, retaining source access checks and earlier receiver reservations. Ordinary owned sources retain P52's transfer. Assignment through an object with a root-mentioned RHS clones and retains the receiver handle before the RHS, caches index operands, checks bounds and writes before it, and rechecks reservations before the store; rebinding the source root cannot redirect that store. P42–P49's complex/nested receiver refusals remain. `bytes.get`, `list.clear`, and `list.reverse` use the existing Option, drop, and reservation behavior. Constants inline sema's immutable literal/tuple/record/variant constructors and dependencies, using static C literal storage; values requiring cached runtime initialization or object identity receive a reason naming the constant. |

[observed] The three controlled pairs below use native C built from baseline
`6223e35` and this working-tree change, the same 900 KB `bench/input.exact`,
median of five alternating before/after runs per pair. Every binary's complete
output is byte-identical to `bench/golden.json`. No parser/lexer algorithm is
changed in the direct variant: its [patch](../ladder/04-parser/bench/build6/direct.patch)
removes `tables.lsr`, replaces the two fragment lists with growing strings,
restores direct concat and numeric fragments, and flushes at 8192 bytes. The
unmodified T4 and direct variant retain all 46 Pilot tests.

| T4 with its generated literal tables | Before | After |
|---|---:|---:|
| CPU ms (`time`) | 110 | 100 |
| peak RSS MiB (`wait4`) | 26.39 | 26.34 |

| T4 without tables, direct concat | Before | After |
|---|---:|---:|
| CPU ms (`time`) | 770 | 110 |
| peak RSS MiB (`wait4`) | 27.55 | 27.72 |

| Original `ladder/04-parser/laser` | Before | After |
|---|---:|---:|
| CPU ms (`time`) | 480 | 450 |
| peak RSS MiB (`wait4`) | 209.19 | 208.14 |

[observed] `/usr/bin/time -l` is invoked for all thirty runs, but the sandbox
rejects its `sysctl kern.clockrate`, after it prints CPU and before RSS. Raw
stderr is retained. Peak RSS therefore comes from Darwin `wait4` rusage for the
same process tree, not a successful `time -l` RSS report. CPU is quantized to
10 ms; `wait4` CPU is also recorded, including the time utility's overhead.
Load averages are retained with the raw [measurements](../ladder/04-parser/bench/build6/README.md).
The small T4 change is within coarse-timer/load noise; the direct variant's
7× CPU improvement is the useful controlled result.

[observed] A separate matched microbenchmark (five interleaved runs, direct
`wait4` CPU, process startup included) measures byte push at **6.23→1.64
ns/byte** (plain C 2.17), 20-byte extend at **3.21→1.61 ns/byte** (plain C
0.83), and 30,000 twenty-byte inout concats at **1013.11→14.84 ns/byte**.
Generated-C allocator counters, separate from timing, show those concats
changing from 30,002 mallocs/1 realloc to 2 mallocs/17 reallocs, and one million
byte extends from 1,000,002 mallocs to 2 (22 reallocs on both). The two remaining
mallocs are host/result-formatting work. There is no allocation per literal append.

[observed] The iteration report was misattributed: Pilot reads `List` elements
one at a time (`eval/expr.rs`), `Value::Str` clones its `Arc<str>` (`value.rs`),
and a print-only `List<string>` loop checks with `! {io}`. Interpreter binding
bookkeeping still creates cells, as for scalar bindings. T4's `print_chunks`
also assigns `e.chunks = []`, and the empty list expression contributes
`alloc` (`laser-sema/src/check/expr.rs`). Replacing that reset with the newly
lowered `clear` accepts `! {io}`. The lockstep fixture
`tests/native/string_iteration_effects.lsr` pins this distinction. No sema
change or duplicate issue is needed; the existing iteration issue records the
reproduction and cause. The untyped `if` integer issue stays open and out of
this native lane's scope.

[observed] Generated-C process-clock diagnostics on T4, median of five
interleaved runs: lexer 25.124→24.164 ms; inclusive parse (with lexer)
46.152→44.853 ms; `print_dump - parse_fn` 56.459→54.002 ms. The last figure
includes emission, setup, output I/O, and cleanup. T4 already has no dynamic
reservations under P56. Geometric growth policy and bounds checks are
retained; eliminating the byte push string-storage path and unconditional
grow call accounts for the microbenchmark's larger change.

[observed] Validation: `cargo build --workspace` passes; `cargo test
--workspace` passes (640 passed, one existing ignored test). Pilot/C/Rust
lockstep passes. The C fixture harness passes AddressSanitizer and UBSan,
including all seven supported Build 6 fixture files (21 test cases); the
cached-object constant fixture instead pins its precise native refusal and
Pilot success. Both T4 source variants pass all 46 Pilot tests. Standalone
`python3 ref-check` reports zero errors. The repository gate, using a
disposable index because this worktree's real index is sandbox read-only,
passes its 22 cap regressions, issue format, and LLP validation, but fails the
two pre-existing line caps in archived T4 evidence:
`changes/laser-T4/exact_lexer/parser.lsr` (1865 counted lines) and
`changes/rust-T4/exact_lexer/src/parser.rs` (1542). Both files already exceed
the cap at baseline `6223e35`; they are not changed by this lane. Issue closure
used `issue.mjs close`; its sandbox-blocked `git mv` fell back to filesystem
moves with Closed metadata and resolutions. No commit or real-index write was
made.

[observed] The complete gate run above used the default Node 22 and finished
in 52.79 s. With installed Node 24.18.0, `npm run check` additionally exhausts
the 60-second aggregate budget under load (last run 60.08 s). Its cap
regressions pass 22/22 when run independently with Node 24; issue formatting
and standalone Python LLP validation also pass individually. This lane leaves
the pre-existing line-cap failures and the aggregate-budget failure visible;
it changes no gate, baseline exemption, or budget to make them pass.

[observed] P61 round 2 reproduces the reviewer's suffix-value divergence:
Pilot returns `baseold!`, C fails that assertion, and Rust reports `E0502`
before the fix. The lowering now retains the original concat chain when an
earlier borrowed suffix is not proven stable across all later suffixes;
owned temporary suffixes preserve snapshots across object calls. The object
splitter recognizes normalized `StrAppend(Read(place, Use::Clone), suffix)`
bases under the literal-suffix and same-place proofs, and permits reuse
through default-mode shared object handles while keeping ordinary shared
value storage excluded. The assignment/access ordering of P59 is unchanged.

[observed] The extended `append_places` fixture passes all eight cases under
Pilot, C, Rust, ASan C, and UBSan C, including the exact review program, a
write after an intervening suffix, an object suffix mutated through an alias,
and the 30,000-append growing object field. A native unit test asserts the
growing helper lowers to `StrAppendPlace(BorrowMut(field), literal)`; it fails
on round 1's cloning IR. Separate generated-C counters report two mallocs
and 16 reallocations for the growing-field test, with no allocation per append.

[observed] After round 2, five interleaved before/after runs against preserved
pre-P61 binaries measure the table-free direct T4 variant at **750→110 ms**
CPU (**6.82×**, consistent with the previous roughly 7× at 10 ms resolution)
and the original parser arm at **500→460 ms** (**1.09×**). Both outputs are
byte-identical to the golden. Peak RSS is 27.84→28.14 MiB and
209.14→208.19 MiB respectively. The same timing/RSS limitation described above
applies. The [benchmark report](../ladder/04-parser/bench/build6/README.md)
links the new raw samples and reproduction commands.

[observed] Round 2's workspace build and tests pass (641 passed, zero failed,
one existing ignored), including the complete native lockstep and C
ASan/UBSan corpora. Standalone Python references pass. The Node 24 repository
gate retains the two pre-existing archived T4 line-cap failures and exceeds
its aggregate budget at 60.02 s, timing out its final reference check.
Individual cap regressions (22/22), issue formatting, and reference validation
pass; individual budgets report only the same two archived caps. The final
report and logs are recorded with the benchmark evidence above. No commit
was made by this lane.

[observed] P61 round 3 repairs the common native expression walk: record and
record-update shorthand fields now visit the same synthesized path, node IDs,
and move use that sema checks. The earlier-suffix, destination-root, P50
snapshot, and retained-assignment-handle proofs therefore see shorthand moves.
`append_places.lsr` retains the review's `Named`/`Wrap` suffix program, and
`handle_assignment.lsr` retains the moved `Holder`/`Boxed` store program.
The former keeps the earlier `NAME` value; the latter stores through the
retained handle into the aliased original object.

[observed] Round 3's IR regression pins `StrAppendPlace` for owned locals,
inout strings, value-record fields, constant and variable list indices, and
shared object fields. The byte regression pins `ListPush` and `ByteExtend`
for literal lists, cloned lists, and byte conversions. Runtime counters behind
`LSR_COUNT_ALLOC` bound the 30,000-append fixture to fewer than 64 allocation
calls (malloc plus realloc) and require byte pushes within capacity to skip
`lsr_grow` entirely. The fixture uses 18 allocations; a generated-C copying
control uses 60,001 and fails the bound, and an unconditional-growth push
control fails the capacity assertion. These controls change only disposable
generated C under `target/build6/round3/`. Inline `5.to_string()` growth is
retained in the lockstep fixture, and `constant_values.lsr` is now built in
`Mode::Main` by both emitters with its exact UTF-8/NUL stdout asserted.

[observed] Round 3's workspace build and tests pass: 645 passed, zero failed,
one existing ignored test, including the full Pilot/C/Rust and C ASan/UBSan
corpora. The ten append cases, four byte cases, and constant case pass on all
three executors. The handle fixture agrees on four passes and its two
intentional traps. The merged P62 conversion sanitizer test also passes.
The final table-free T4 reconstruction copies the archived package without
`tables.lsr` and applies the unchanged `direct.patch` with `patch -p1`.
Five interleaved before/after runs per pair measure **770→110 ms (7.00×)**
for direct T4 and **470→460 ms (1.02×)** for the parser arm, with complete
golden-identical output. Peak RSS is 27.94→28.16 MiB and 209.25→209.28 MiB.
The same coarse CPU timer and `wait4` RSS fallback apply; the parser result
is within timer resolution. Raw samples, source/binary hashes and
reproduction are in the [Build 6 report](../ladder/04-parser/bench/build6/README.md).

[observed] Final standalone Python reference validation passes, as does the
Node 24 repository gate (22/22 cap regressions, budgets, issues, LLP metadata
and references; 40.37 s for `npm run check`). Main's archived ladder cap
exemption and exact float conversion are retained. Conflict markers are
resolved in the files; staging the three unmerged index entries and the two
new timing JSON files remains with the orchestrator. No Git write was made.

## Specification surface — 2026-10-23

[inferred] Draft implementation by Codex in `lane-spec-surface`, assigned as
LLP 0008 Build 5's sibling lane under LLP 0002.000 decision 5. None of this
section ratifies the surface or claims a proof.

| Decision | Policy |
|---|---|
| P60 | [inferred] Add executable loop invariants and nonnegative integer descent, retaining clause spans and contract-style Pilot evidence. While invariants establish before the condition and preserve on normal/jump exits; for invariants establish per binding and preserve before leaving it. Measures compare active loop heads or same-function calls on the active stack, resetting between executions. Native emits loop checks and explicitly refuses function measures. Retain `trap_free` as an asserted claim in symbol queries and test records, without effect-row weakening. Erase scalar `ghost let` and named property blocks by default; Pilot `--ghost` evaluates them under a checker fence against ghost-to-runtime data flow, mutation, ownership consumption, capabilities and effectful calls. Footprints, data invariants, quantified properties and proof-profile enforcement remain deferred. |

[observed] The implementation and examples are described in
[the guide](../docs/laser-guide.md#draft-specification-checks). Conformance
cases live in `tests/conformance/specification/`; the separate
`semantics/corpus/specification_traps.lsr` requests honest deep-model refusal
until those clauses are modeled. The key encoder's integer loops use explicit
while counters: encode preserves `out.len() == start + i` for output growth;
its `i < 8` condition bounds the shift. Integer decode preserves
`offset + (7 - i) <= input.len()` after its length guard to justify indexing,
and `n >> ((8 * i + 7) as i64) == 0 || n >> ((8 * i + 7) as i64) == -1`
bounds the signed accumulator to 8·(i+1) bits, justifying `n * 256 + byte`.
The body increments each counter before preservation. Both decoder scanning
loops carry `offset <= input.len()` and the measure `input.len() - offset`;
their conditions already imply the offset bound at every check. The integer
length guard relies on that condition and the tag increment. Those scan
invariants and the encoder growth invariant add descriptive facts, rather than
carrying the trap-freedom argument. There is no
recursive function in that package; none was invented for an annotation.

[observed] Round 2 preserves P58 view scopes and P59 assignment ordering.
Condition-generated labeled jumps now run while exit invariants; clause reads
are checked against normal and jump ownership states. Test evidence follows
DefId, including same-named properties and tests. Erased ghost initializers do
not influence native reachability/collection borrowing or Pilot free captures.
The four specification words are contextual identifiers (§2 of LLP 0001.002).
Conformance and native fixtures pin expression traps, continue measures,
invalid claim attributes, and ghost/runtime frame slots.
[observed] The merged borrowed-for rule already rejects the review's exact
moved-element input with `E_MOVE_OUT_OF_PLACE`; that fence is retained.
Owned-root and partial-move fixtures exercise the new `E_USE_AFTER_MOVE`
checks, while disjoint fields and returning exits remain accepted.

[observed] Round 3 checks invariant and measure expressions under a purity
fence separate from ghost evaluation: ownership consumption, assignment,
own/inout arguments or receivers, indirect calls, effectful calls and authority
use receive `E_UNSUPPORTED`. Runtime clauses still cannot read ghost bindings.
While clauses are checked before the condition; their reads temporarily join
the enclosing loop's exit reads during condition checking, without making this
while a jump target. The reported condition move and its continue variant now
receive `E_USE_AFTER_MOVE` before Pilot or native execution. Native explicitly
refuses unlabeled condition break/continue; nested loops inside a condition
retain their own targets. The two refusal fixtures pass under Pilot, and the
nested-loop fixture passes under Pilot, C and Rust.

[observed] `tables.ghost_calls` separates erased call edges for claim evidence;
only Pilot `--ghost` traverses them. The exact `helper`/`probe` program passes
without a claim under Pilot, C and Rust, and with the asserted `helper` claim
under Pilot `--ghost`; a mixed ordinary/ghost call regression retains its
ordinary edge. Parser recovery recognizes contextual `property` followed by a
string. The malformed-function fixture keeps both the property and following
test, which both pass with `--ghost`, alongside the two syntax diagnostics.
New conformance fixtures under `tests/conformance/specification/` have expected
records; condition-target fixtures live under `tests/native/`.

[observed] The key encoder's four tests, including handwritten i64 minimum and
maximum bytes and roundtrips, pass under Pilot, C and Rust with the accumulator
bound above. These are runtime-check results; neither `trap_free` nor the
invariants are reported as proved.

[observed] Round 3 final validation passes `cargo build --workspace` and
`cargo test --workspace` (658 passed, one existing manual performance test
ignored), including Pilot/C/Rust lockstep and C address/undefined sanitizers.
`python3 ref-check` reports zero errors or unchecked references;
`node scripts/check.mjs` and `npm run check` pass (the latter in 51.87 seconds).
The archived ladder change-artifact exemption carried by main remains intact.
The lane adds 17 conformance programs with expected records and three native
condition-target fixtures; all new source files also satisfy the line cap.

## Specification follow-up — 2026-10-24

[inferred] **P63**, implemented by Codex in `lane-spec-followup`, pending human
ratification. This follows P60 and the Grok findings recorded in
[LLP 0008's Build 5 round 3](0008-improvement-loop.rfc.md#build-5-specification-surface-round-3--2026-10-23).
The runtime checks remain assertions, not proofs.

| Decision | Policy |
|---|---|
| P63 | [inferred] A loop's decreases measure is evaluated, required to be nonnegative, and compared with the preceding active iteration only after its condition admits an iteration (or a for element is bound). Following Dafny's rule, a zero-trip loop checks no measure: `n = -1; while n > 0 decreases n { ... }` passes. A false condition, break or return performs no further measure check; continue checks only if the next condition admits another iteration. While invariants still establish before the first condition and preserve on body/jump exits, as P60 specifies. Keep the conservative `E_USE_AFTER_MOVE` for a condition moving a clause operand: clauses may run after any condition evaluation admitting another iteration, and the checker does not prove the condition false. Function-level requires/ensures/decreases calls that reach their owning function receive `E_SPEC_RECURSION`: those clauses re-enter on every invocation. Ghost and loop clauses receive that hard error only on a syntactically unconditional path from owner entry through the clause and its callees. Branches, base-case returns, short-circuit operands and conditionally admitted iterations do not establish unconditional re-entry; potentially terminating recursion is accepted as Pilot executes it. Tests and properties skip the owner-recursion walk because they have no callable entry. Passing a function value does not invoke it. Each actual call edge retains its own callback argument targets; an invocation of parameter k resolves against that edge's bindings, including forwarding through helpers. Expanding a callee follows its own function/loop clauses and ghost initializers as well as runtime calls. No callback targets or unknown marks are shared globally per callee or builtin. An actual unresolved invocation on a walked path receives `E_UNSUPPORTED`. A direct unresolved invocation in a clause or ghost initializer receives that refusal at the call itself, even when guarded or inside a test/property: its root has no incoming callback binding. Known function-item handles called directly in clauses retain their signatures and undergo the same owner-reentry walk; the existing direct-closure purity restriction remains. Pilot gives ghost bindings distinct frame slots only with `--ghost`; erasure reserves no ghost slots. Every property runs in a fresh test world and root task, separate from other properties and main. Property failures retain their trace and report `E_PROPERTY_FAILED`; all properties and main still execute, and an otherwise successful run reports failed. Native C and Rust retain default ghost erasure and refuse `--ghost` with `E_UNSUPPORTED`. Synchronous noncapturing function-item callbacks with scalar arguments/results lower to closed-program tags and the shared match/direct-call IR; captured closures, async, generic, receiver and authority-bearing callback values remain unsupported. |

[observed] `tests/conformance/specification/decreases_zero_trip.lsr` pins
negative entry (`n = -1`), a negative final value, continue to a false condition,
break without a final measure, and an unevaluated trapping measure. The
condition-operand-move fixture pins the review's consuming-condition shape as
`E_USE_AFTER_MOVE`, even with a helper returning false; the note explains the
conservative rejection. Owner-recursion fixtures cover direct/transitive function decreases,
requires/ensures, unconditional invariants and ghost initializers, including
an invoked owner callback. Unknown invoked targets still receive an explicit
refusal. Round 2 adds accepted regressions for ignored callbacks, a known leaf
measure, forwarded callback parameters, properties and ghost calls, separate
helper and shared-builtin call sites (including an unrelated unknown callback),
and base-case-guarded ghost/invariant/loop-measure recursion. `callback_known`
and `callback_callsite` run under Pilot, C and Rust; `decreases_labeled_reentry`,
`decreases_continue_same` and `decreases_condition_labeled_break` pin the three
reviewer measure probes on all three executors. Known local closure identities
remain accepted, including the existing erased-helper reachability fixture.
The property-slot fixture reads a ghost binding after a runtime let; the layout regression checks
that enabled slots are distinct and erased ghost bindings have no slot.

[observed] The property-isolation fixture allocates an object in each of two
failing properties, then prints from main. Its regression checks both test-world
trap domains, independent heap allocation IDs, execution of main, both failures
under the test runner, and monotonically ordered merged trace records. Run
trace events from properties carry their property name. The existing
property-failure golden changes intentionally: isolated failure now permits
main's task and epilogue, and the aggregate run reports failed rather than
aborting main at the first property assertion.

[observed] Final follow-up validation passes `cargo build --workspace` and
`cargo test --workspace --no-fail-fast`: 678 passed, zero failed, and one
existing manual performance test ignored. This includes the conformance corpus,
Pilot/C/Rust verdict checks, native ghost refusals, callback recursion and
closure-identity regressions, and C address/undefined sanitizers. Node 24
`node scripts/check.mjs` passes in 22.77 seconds; final `npm run check` passes
in 24.20 seconds (budgets, 22 cap regressions, issue formatting, references and
metadata). All changed source files remain below 1,500 lines (largest: 1,094).
The sandbox prevents writing this worktree's shared Git index outside the
worktree; validation uses a temporary index and object store under `target/`,
including the new fixtures and four closed issues. Real staging and the commit
remain with the orchestrator.

[observed] Round 2 responds to Sol A1/A2 and Fable B1–B5. The recursion walk
uses invocation metadata on `CallEdge`, separate from latent effect/evidence
edges. Parameter bindings travel with the particular walked invocation; passing
an unused callback creates no invocation edge. A conservative syntactic entry
scan establishes unconditional body paths; a branch or possible control exit
ends that sufficient test, so guarded recursion remains accepted without a
termination claim. Properties and tests skip this walk. The diagnostic now
names the function-level or unconditional path rather than asserting that all
reachable body recursion diverges. `property_failure_main_error.lsr` pins main
returning Err plus a failing property: run status remains `error`, but exit 1
is an execution failure; `E_PROPERTY_FAILED` is excluded from entry errors.

[observed] Final round 2 validation passes `cargo build --workspace` and
`cargo test --workspace --no-fail-fast`: 681 passed, zero failed, one existing
manual performance test ignored. This includes the complete conformance
corpus, Pilot/C/Rust lockstep and C address/undefined sanitizers. The reviewer
programs have 19 conformance fixtures (17 with expected records); a twentieth
fixture, `tests/native/scalar_callbacks.lsr`, pins distinct callback targets,
joined function handles and arguments evaluated once. Standalone C and Rust
builds of `callback_known.lsr` both print `ok`. Native function measures still
receive `E_UNSUPPORTED`, as the existing refusal regression requires.
`python3 ref-check` and the
Node 24 repository gate (`npm run check`, invoking `node scripts/check.mjs`)
pass. Changed source files remain below 1,500 lines (largest: 1,400). Validation
uses the temporary index under `target/` to enumerate the new files; the shared
index and commit remain with the orchestrator.

[observed] Round 3 pins Reviewer C's four programs as `reviewer_c1_invariant_unknown`,
`reviewer_c2_callsite_measure`, `reviewer_c3_known_measure`, and
`reviewer_c4_decreases_cycle` in `tests/conformance/specification/`.
Round 2's unified invocation edges already reject the exact direct-parameter
and clause-only cycle programs and accept the two known-callback programs.
Round 3 makes direct unresolved clause roots an explicit final check, independent
of the unconditional-entry scan, with one diagnostic at the invocation instead
of duplicate blanket/walk refusals. Additional fixtures cover direct function
decreases, guarded unknown calls, safe known function-item handles, a known
handle re-entering its owner, and a cycle through a callee's invariant and
ghost initializer. Direct closure purity refusals remain unchanged.
The executable verdict matrix checks Pilot with and without `--ghost`, native
C, and native Rust. Unknown roots receive `E_UNSUPPORTED`; both clause-only
cycles receive `E_SPEC_RECURSION` at each participating clause. Safe direct
handles pass all three executors. Review findings 2 and 3 pass Pilot; both native
emitters retain their pre-existing `E_UNSUPPORTED` for function decreases.


## Build 7 author frictions — 2026-10-24

[confirmed] ccheever, 2026-10-24: assigned LLP 0008 Build 7 from the fresh
rung 5 author's [diary](../ladder/05-btree/laser/DIARY.md), covering hidden
native copies, templates, byte slicing, argument authority and remeasurement.
[inferred] P64–P66 are Codex's implemented decisions in `lane-build7`, pending
human ratification; no language ownership contract is changed.

| Decision | Policy |
|---|---|
| P64 | [inferred] Retain P50's borrow of a default/read field place through an inout value record when later operands avoid its root and no object is crossed. The entering branch already implements that rule. Extend P54's last-access transfer to whole owned strings, bytes, Option/Result payload containers and byte lists outside repeating regions. A call's place loans remain live through all its operands and invocation; completed calls do not keep loans alive. Stored buffer views and potentially escaping mutable borrows retain the existing conservative fences. Guards do not consume their bindings before admission. C uses shallow guard aliases, then zeros the subject slots and registers binding drops only after admission; failed guards forget their aliases. Match temporaries and subjects proven movable by last-access analysis get owned bindings; live subjects remain borrowed and only a consumed binding is cloned, including own-self receivers. Retained loans through borrowed bindings fence their scrutinee owners. Dead owned locals may transfer at their last read; fresh owned match bindings and locals declared inside each loop body transfer on every iteration, while inout/default parameters, projected storage and loop-carried accesses retain their prior behavior. |
| P65 | [inferred] Lower string templates to ordered displays and amortized string appends in the shared IR. String, integer, float, bool and unit holes use Pilot's existing spelling; other Display types receive an explicit native refusal. Each hole is evaluated and displayed before the next; appended string holes borrow their places, the first nonempty part starts the owned result, and empty literal parts are skipped. Self-append templates whose first nonempty part names the assignment target reuse P61 storage under its root, object-literal and suffix-stability conditions. Both emitters lower bytes.slice to an independent copy of [start, end), preserving P32's bounds trap with Pilot's byte slice outside bounds message and operand ordering, including empty ranges and arbitrary non-UTF-8 bytes. |
| P66 | [inferred] Add opaque copyable Args authority as caps.args. list() returns List<string> after the executable name, in order, with io, alloc and trap effects; every read returns an independent list. Fake roots start empty and set_for_test replaces only that root's arguments, with the same host refusal as other fake setters. Pilot receives injected arguments through run_main_with_args and laser run path -- args; every token after -- is application data, before CLI option filtering. C passes argc/argv through its Caps/Args values without ambient mutable state; Rust observes the process arguments only behind Args authority. Pilot and native invalid UTF-8 arguments trap E_CONVERSION_FAILED on list(); the CLI carries args_os through to Pilot, while unused invalid arguments run normally. C compares opaque Caps/Args with constant equality/order when deriving container helpers. Native test binaries continue to refuse host authority/fakes. |

[observed] Regression evidence is in `tests/native/borrow_fields.lsr`,
`match_temporary.lsr`, `utf8_transfer.lsr`, `match_own.lsr`, `templates.lsr`,
`bytes_slice.lsr`, `arguments.lsr`, `argument_containers.lsr`, `arguments_unused.lsr`, `match_record_alloc.lsr`, `match_view_retained.lsr`, `match_guards.lsr`, `template_places.lsr` and `template_alloc.lsr`, with IR/allocation assertions in
`crates/laser-native/src/tests/build7.rs` and argv integration tests in
`crates/laser-cli/src/argument_tests.rs`. The field-copy control forces P50's
old snapshot shape in disposable IR and must allocate once per iteration.

[observed] The [Build 7 report](../ladder/05-btree/bench/build7/README.md)
preserves allocation controls, compiler/source/binary hashes and five-pair
interleaved measurements. Allocation counts are 1→1 for 1,000 field calls
(the P50 copy control makes 1,001), 2→1 for temporary-match payloads, 3→2
for UTF-8 conversion, 2→1 for a match binding lent before an own call, and
3→2 for simultaneous read/own arguments (one snapshot remains necessary).
The unchanged final rung-5 program measures 388.547→390.965 ms median CPU
on the 200-times repeated mixed-large fixture, with identical output and
14.88→14.76 MB peak RSS: no throughput gain is established. The minimal
field loop is also unchanged against the entering P50 compiler
(9.762→9.094 ms); restoring its historical clone in a generated-C control
measures 324.024→6.422 ms, 50.5×. The control is explicitly reconstructed,
not labelled as the entering compiler.

[observed] Registering Args adds five builtin definitions (the type, Caps
field, two methods and setter parameter). The two orphan-cycle retention
goldens expose the subsequent Node type's numeric DefId, so those exact
identifiers change 893→898 and 894→899. Their object identities, cycle and
retention counts, statuses and application outputs remain identical; the
goldens are corrected only for this registration offset, not regenerated.

[observed] Final validation passes: `cargo build --workspace`,
`cargo test --workspace --no-fail-fast` (707 passed, one existing ignored),
`python3 ref-check`, and Node 24.18.0 `npm run check` (8.76 seconds, using
a worktree-local temporary index so every new path is checked despite the
sandbox preventing writes to the shared Git index). Both emitters agree
with Pilot on the new fixtures; all new C fixtures pass ASan and UBSan,
including argv in host-main mode. Both rung-5 native binaries match all
16 public output goldens. Earlier loaded-host runs exceeded the unchanged
Lean proof runner's ten-second module budget; the final whole-workspace
run passes that regression without modifying the proof runner or semantics.
The final compiler reproduces both measured generated-C sources exactly.


## Build 9 author frictions — 2026-10-24

[confirmed] ccheever, 2026-10-24: assigned LLP 0008 Build 9 from the
second rung-5 re-run author's [diary](../ladder/05-btree/rerun/laser/DIARY.md),
covering relative filesystem roots, List native gaps, byte-list conversion,
strict integer parsing/formatting, and native test fakes. Inout argument
reservation semantics are explicitly excluded. Build 8 reserves P67.
[inferred] P68–P72 are Codex's implemented choices, pending human ratification.

| Decision | Policy |
|---|---|
| P68 | [inferred] Capture the process working directory when host Caps are created. Resolve a relative fs.read_dir root against that snapshot (`.` and empty text select it); absolute roots retain acquisition behavior. This grants no new authority: Fs already opens explicit absolute roots, and the resolved root still narrows to a Dir. P45's native descriptor walk, lexical upward-traversal refusal and symlink containment govern subsequent reads. Fake Caps retain an isolated `/` root, never the host cwd. |
| P69 | [inferred] Lower the remaining List operation names: insert, remove, get, first, contains, index_of, sort, take, skip, zip, enumerate, map, filter, any, all, fold, each, find and sort_by. Insert allows len; remove requires an existing element, transfers it and shifts survivors; out-of-bounds operations retain Pilot's E_INDEX_OUT_OF_RANGE. Reads clone and derived lists copy their elements. Callback methods dispatch through P63's closed synchronous scalar function-item ABI, extended to an Ordering return for sort_by; unsupported callback forms and object-reserved callback receivers receive precise refusals. Both sorts are stable with O(n log n) worst-case work; callbacks have no promised comparison sequence. Statically named List callbacks lower directly, and dynamic handles share one signature dispatcher within one loop per call site. Scalar callbacks include unit-only enums. Existing native shape/callback boundaries and join's string-element limit remain. Receiver evaluation, reservations and later argument conflicts are unchanged. |
| P70 | [inferred] Add List<u8>.to_bytes alongside bytes.from_list, with alloc effect and independent immutable result. Pilot copies the elements. Native shares BytesFromList lowering, including P54/P64's last-access transfer for a dead whole owned local; live sources and retained loans still copy. Other List element types do not gain to_bytes. |
| P71 | [inferred] Every integer kind exposes T.parse(string) -> Option<T>. Accept only ASCII decimal with optional minus for signed kinds; reject plus, whitespace, leading zeros, -0, separators, non-ASCII digits and range overflow, matching rung 5's canonical integer grammar. Native parsing scans without scratch allocation; formatting uses the existing every-kind to_string and allocates only its result. string.parse_i53 retains its prior permissive behavior. |
| P72 | [inferred] Caps, Console, Env, Fs and Args share explicit per-Caps owned state in native code (reference counted in C and Rust), including the cwd snapshot. Native tests create isolated fake roots and lower console print/output, env set/get, args setters/readers, fs seed/root acquisition, and fake directory read/write/create/remove/sub/read_only/list. Fakes never fall through to host operations. Unsupported fake metadata/frozen inspection, lexical uses/provide, async authority and other constructs retain construct-specific E_UNSUPPORTED. Host console output continues streaming without retaining a capture; native console.output supports fakes only and traps E_UNSUPPORTED on host receivers. These refusals follow receiver authority at runtime, independent of build mode. Caps.fake may create an isolated root in ordinary code, including main; it grants no host authority. Open fake directories retain node identity after unlinking, so replacing their pathname cannot rebind the handle. Host mutation and extra host directory operations remain refused. Returned output, lists and bytes are independent snapshots. |

[observed] The prelude/native-lowering audit found the P69 method names
missing; existing length, empty, push/pop, clear/extend/reverse, last, slice
and string join paths were already lowered. Integer method generation already
supplied every kind's to_string; only parse and List<u8>.to_bytes were missing.
The conformance fixtures `numeric/integer_parse`, `collections/build9_lists`,
and `capabilities/native_fakes` join the Pilot/C/Rust lockstep runner.
`tests/native/build9_list_traps.lsr` retains bounds and reservation traps;
`build9_fake_metadata_unsupported.lsr` pins the specific frozen-result refusal.
Native Build 9 regressions cover cwd snapshot use after a process cwd change,
relative `fixtures/public`, symlink and `..` escapes, C allocation counts,
and ASan/UBSan for all new supported C fixtures.

[observed] The new parse methods and byte-list conversion register 21 builtin
definitions, including integer method instantiations and their parameters.
Two retention goldens expose the subsequent Node DefId: 898→919 and 899→920.
Only those identifiers are corrected; object identities, counts, cycles,
statuses and outputs remain identical.

[observed] Round 1 validation passed: `cargo build --workspace`,
`cargo test --workspace --no-fail-fast` with two test threads (733 passed,
one existing ignored performance test), and `python3 ref-check`. The new
supported C fixtures pass ASan and UBSan, including cwd changes, containment,
fake-state lifetimes, missing ancestors, bounds and reservation traps.
The unchanged re-run `kvstore` package passes all eight of its own tests on
Pilot, native C and native Rust. The lexer and parser now also run their
fake-capability entry tests natively (27 and 44 non-trace tests respectively);
their benchmark tracing remains explicitly unsupported. Maintained source
files changed here stay below 1,500 lines (largest: native `lower.rs`, 1,427).

[observed] Node 24.18.0 `npm run check` (`node scripts/check.mjs`) passes
in 57.30 seconds. Its temporary Git index and object directory include every
new path without modifying the shared Git index. No commit is made by this lane.

### Round 2 reviewer fixes — 2026-10-24

[confirmed] ccheever, 2026-10-24: requested every Sol/Fable finding be fixed,
including byte-buffer safety first, stable bounded sorting, direct static
callbacks, one-loop dynamic dispatch, directory identity, receiver-based
capability refusals, and either unit-enum callbacks or an explicit exclusion.
The request explicitly includes isolated fake handles in native main mode;
the former checker/Pilot test-only Caps.fake restriction is removed alongside
the native mode gate. Host roots and host-only refusals retain their authority.

[observed] C list reads now use buf_data for byte elements; insert, remove,
sort and sort_by call own_buf before writing. The 60-case
`tests/native/build9_byte_storage.lsr` fixture covers every new operation on
inline, static and heap storage. The C harness injects the valid inline/static
representations at the normally materializing to_list boundary and asserts
which representation it produced. ASan/UBSan run at O0 as well as O1, so
optimizing away a pure no-op each callback cannot hide its invalid argument
load. Rebuilding the baseline at O1 with this injection
fails 18 inline cases and three static mutation cases under ASan; all heap
cases pass. Rust index_of binds the receiver and needle once in order;
`build9_index_of` and `build9_index_of_trap` cover empty, multi-comparison,
effectful and trapping arguments.

[observed] C's runtime stable bottom-up merge uses one scratch allocation,
raw element moves and cmp_of. C/Rust sort_by and Pilot's fallible callback
sort use the same bottom-up merge decisions, including non-total comparators;
Rust's ordinary Ord sort retains its stable slice sort. The reviewer's always
Greater/always Less probes are pinned in build9_sort_stability, since handing
these accepted callbacks to Rust's standard sort would reverse their behavior.
`build9_pilot_sort_budget_unsupported` counts comparator invocations through a
captured counter: 512 descending values stay within 4,608 comparisons; native
keeps its precise closure refusal. This deterministic Pilot work budget fails
the former insertion sort.
`build9_sort_stability` pins equal-key order, owned nested values, empty and
singleton inputs. The native budget test sorts 200,000 LCG values using both
sort APIs with a three-second child CPU budget and a 30-second wall guard. The wait4
measurement excludes CPU consumed by concurrent system compiler children. An instrumented 200,000-item merge
needs one scratch allocation and 2,887,217 comparisons (budget n × 18).
The baseline C sort uses 14.4579 user + 0.3952 system seconds (14.8531 CPU,
52.7199 wall). Fixed C sort/sort_by use 0.0269/0.0275 CPU seconds; Rust uses
0.0226/0.0475. The measured C/Rust sort wall times under concurrent load are
7.163/10.034 seconds, while their native children need only 0.0269/0.0226 CPU
seconds. A wall-only three-second assertion falsely failed under that load;
the CPU budget measures the work and the separate wall guard bounds hangs.

[observed] `callback_source_growth_is_linear_for_static_and_dynamic_targets`
generates 10/40 matching functions and call sites. Both emitters have exactly
10/40 list loops, with no dispatcher for direct function items and one shared
dispatcher for dynamic handles. C source is 70,232/94,052 bytes (static) and
73,445/106,505 (dynamic); Rust is 42,347/56,237 and 43,835/61,835 bytes.
The native scalar ABI also accepts unit-only enum parameters/results, including
borrowed enum operands in ordinary function-handle calls;
`build9_enum_callbacks` exercises direct and dynamic calls and List methods.

[observed] `build9_directory_identity` reproduces the removed/reseeded directory
failure on baseline Pilot as well as native code. C pins the retired directory
node until its last handle drops; Rust/Pilot retain a separate node token.
`build9_fake_main` exercises fake Console/Fs/Dir authority through a parameter
in main and tests, including an empty application stdout for fake printing.
Pilot's existing test output telemetry is retained. Native main regressions
also pin host output refusal after
flushing earlier output and host write_dir refusal. All new Laser fixtures
join the existing CLI Pilot/C/Rust lockstep runner; new supported/trapping C
fixtures and main paths also run under ASan and UBSan.

[observed] Merge sort changes the number of comparator calls on two existing
small conformance inputs. The four-value Build 9 sort compares five times
instead of six, retiring two fewer argument places (collectable 38→36);
the three-value helpers sort compares three times instead of two, retiring
two more (33→35). Only those two retention counts are corrected manually;
outputs, stable order, live objects, cycles, and verdicts remain unchanged.
Unlinked fake directory self-operations and listing now use the retained empty
node even if its parent is removed or its pathname is replaced by a file;
the previous parent-path lookup expectation is corrected with that rationale
in `capabilities/native_fakes` and covered by `build9_directory_identity`.
