You are one reviewer on a panel. Do not spawn agents, clone anything, run remote
commands, or edit files. Read only. Your working directory is the Laser language
design repository (a git checkout); you may read files in it.

The document under review is llp/0007-v0-implementation.plan.md, reproduced in
full below. It plans the first implementation (v0) of the Laser language, whose
design is in llp/0001-fire-language-design.rfc.md (Part 8 has the milestones),
llp/0001.002-fire-language.spec.md (the language), llp/0001.003-fire-toolchain.spec.md
(the toolchain and Pilot), and llp/0001.004-fire-targets-interop-and-migration.spec.md.
Read those specs as needed to judge the plan; they are long, so read the sections
the plan cites rather than everything. The rules in rules/RULES.md and
rules/NOT-DOING.md apply. The plan must produce a working v0 within roughly one to
three days of wall-clock time using parallel coding-agent lanes on one 36-core
machine; that constraint is real and part of what you are judging.

Report only fundamental issues: wrong problem, wrong approach, a load-bearing
assumption that does not hold, a materially simpler design, a constraint that
breaks it. At most five, most serious first. For each: the issue, why it is
fundamental, and what you would do instead.

Do not report nitpicks, naming, edge cases, or details that implementation will
surface. If you have no fundamental concerns, say so; that is a useful answer.
For each decision in the plan's decision table (implementation language, zero
external crates, bytecode VM versus tree walker, the static/dynamic split, the
prelude with intrinsics, test-block fakes, repository layout) state whether you
would keep it and your confidence as a number from 0 to 100.

Write your answer as markdown with headings "Fundamental issues", "Decisions",
and "Verdict". Begin your answer with a line naming the model you are.

--- BEGIN llp/0007-v0-implementation.plan.md ---
<a id="llp-0007-laser-v0-implementation"></a>

# LLP 0007: Laser v0 implementation

**Type:** Plan
**Status:** Draft
**Systems:** Language, Compiler, Pilot, Sunfish, Interop, Repository
**Author:** Claude (Fable 5.1), orchestrating codex (gpt-6-astra, gpt-6.1-sol) implementation lanes; requested by ccheever
**Date:** 2026-10-21
**Related:** LLP 0000, LLP 0000.000, LLP 0001, LLP 0001.002, LLP 0001.003, LLP 0001.004, LLP 0005
**Implementer:** Claude (Fable 5.1) with codex lanes, starting 2026-10-21. This document assigns the first implementation; under [RULES](../rules/RULES.md) the parts of LLP 0001.002–0001.004 that v0 implements become binding for v0 only when the code and its fixtures land.

## Summary

[confirmed] ccheever, 2026-10-21: "execute the plan to build the first version
(v0) of laser, as described in the LLPs", using a variety of models, with the
orchestrator free to amend the plan and to decide without waiting. The goal
set for the session: complete a working v0 of Laser.

[inferred] v0 is **M1 of [LLP 0001 §8.2](0001-fire-language-design.rfc.md#82-milestones-and-falsifiers)
plus the M0 fixtures it needs**: a `laser` executable that checks, formats,
runs, and tests the portable profile of [LLP 0001.002](0001.002-fire-language.spec.md)
under Pilot, with structured diagnostics, a conformance corpus, the deterministic
scheduler and capability fakes, the trace, and a session protocol. The M0
subscription slice and the systems-profile key encoder run on it. JavaScript
emit (M2) is a stretch lane, started only after the core lands.

[inferred] Decisions this plan makes, each reversible by ccheever:

| Decision | Choice | Why |
|---|---|---|
| Implementation language | Rust, stable, edition 2024 | [LLP 0005 §4](0005-two-product-inventory-and-plan-assessment.research.md#4-recommended-changes) item 9; the products and their agents are Rust; sum types and pattern matching fit a compiler |
| External crates | None | Zero-dependency builds compile in seconds, need no network on lanes, and keep derive-heavy code out of the hub crates ([style](../.claude/skills/style/SKILL.md)). JSON and SHA-256 are hand-written in `laser-core` |
| Execution model | Checked AST lowered to a stack bytecode, executed by a VM with explicit task frames | `await` and `step` need resumable tasks; a tree walker cannot suspend mid-expression without a continuation machine. [LLP 0001.003 §3](0001.003-fire-toolchain.spec.md#3-pilot) calls Pilot an IR interpreter |
| Static versus dynamic enforcement in v0 | Static: types, effects, `uses`/`provide`, moves, views stored/across await/captured by escaping closures, region escape, unclosed resources, frozen payload rules. Dynamic, labelled: access reservations, iterator invalidation, `Err(Closed)`, integer traps, retention oracle | Matches the M1 allowance and the pre-M2 requirement that region escape be static |
| Standard library | A `prelude.lsr` of signatures whose bodies are `#[intrinsic("…")]`, implemented in the VM | Exercises the parser and checker on real signatures; one place to read the library |
| Tests | `test "name" { }` bodies run as one task under the deterministic scheduler; `await` is allowed in them; `Caps.fake()` is a test-only root of fake capabilities | The M0 slice needs async tests with scripted completions |
| Repository | Cargo workspace at the repo root, `crates/*`, fixtures under `tests/conformance/`, examples under `examples/` | One executable; crate per feature slice; every `.rs` file under the 1,500-line cap |

## Scope

### In v0

[inferred] The portable profile of LLP 0001.002 §§2–13 and §15, with these
concrete contents, each tied to a fixture:

- **Lexical** (§2): UTF-8 `.lsr`; newline termination with continuation on an
  open bracket, trailing operator, or trailing `.`; `//` and `///` comments;
  integers, floats, strings, templates, bytes, booleans, unit; the keyword list.
- **Items** (§3, §16): `fn`, `async fn`, `type` (`object`/`value`/`frozen`),
  `enum`, `trait`, `impl`, `resource`, `const`, `import`, `test`; `pub`;
  attributes `#[id]`, `#[profile]`, `#[derive]`, `#[intrinsic]` (prelude only),
  `#[noescape]`; `todo` holes; a package is a directory with `package.json`
  carrying `"laser"`, a module is a directory path, the two `import` forms.
- **Types** (§4): the primitive table including `i53` and `size`; records in the
  three forms with the profile default; enums with payloads; tuples; fixed
  arrays; newtypes; `List`, `Map`, `HashMap`, `Set`, `Option`, `Result`,
  `Frozen`, `Box`, `Handle`, `Region`; views `[]T` and `[]mut T`; refinements
  checked at construction; function and closure types with effect rows;
  generics with trait bounds; the derivable set minus `Schema`.
- **Expressions** (§5): blocks, `if`, exhaustive `match` with the pattern forms,
  loops with labels, `let`/`let mut`, assignment, `?`, method calls, closures,
  `await`, `async` blocks, `region`, `using`, `provide`, templates.
- **Numerics** (§6): checked arithmetic trapping on every target; the
  `wrapping_*`, `saturating_*`, `checked_*` families; explicit conversions;
  IEEE floats with `total_cmp`; no elision reporting yet.
- **Strings and bytes** (§7): scalar semantics, `scalars()`, `bytes()`,
  `scalar_len`, `byte_len`, scalar-order comparison, explicit conversions.
- **Memory model** (§8): the three forms; parameter modes; second-class views;
  storage policies owned, region, managed, and fixed; the legal-combination
  table; the transition table; `resource` and `Handle<R>` with `Err(Closed)`;
  `using` with total cleanup; `promote`; managed cycles broken only by the program.
- **Effects and capabilities** (§9): the six effects, inferred privately and
  declared publicly; `Caps` root; `provide`/`uses`; no ambient authority; the
  capability traits `Clock`, `Random`, `Net`, `Fs`, `Env`, `Console` with
  deterministic fakes. Narrowing constructors and authority footprints are out.
- **Errors and traps** (§10): `Result`/`Option`/`?`, `assert`, `unreachable`;
  a trap invalidates the fixture or the session state generation.
- **Async** (§11): `async fn`, `await`, `Scope`, `spawn`, cooperative
  cancellation as `Err(Cancelled)`, orderly scope exit, late-completion fencing,
  one event loop, registration-order notification delivery as a library pattern.
- **Tests** (§12): `test` blocks; `requires`/`ensures` as runtime `asserted`
  contracts; doc-comment examples deferred.
- **Determinism** (§15): left-to-right evaluation; defined iteration orders;
  identical replay under fakes.
- **Systems profile** (§14): `#[profile(systems)]` changing the record default
  to `value`; no layout, pointers, intrinsics, `unsafe`, or `extern` in v0.

[inferred] Toolchain, from [LLP 0001.003](0001.003-fire-toolchain.spec.md):
`laser check`, `laser run`, `laser test`, `laser fmt [--check]`, `laser why`,
`laser query symbols|type|effects|capabilities`, `laser pilot --session` with
`load`, `eval`, `test`, `trace`, `clock`, `fakes`, `schedule scripted`, `state`,
`step`, `retention`, `reset`. JSON lines by default with `--human`; every
result carries the source revision hash. Diagnostics have stable codes, spans,
`why` pages, and rewrites where mechanical. The trace emits the §3.2 records.

### Out of v0, deliberately

[inferred] Sunfish caching beyond an in-process check cache; Chandler;
`laser translate`, `diff`, `doc`, `pack`, `audit`, `edit`; `--schedules random`,
`--lockstep`, `--record`/`--accept`; threads; `Schema` derivation and JSON
codecs beyond a `json` library module; refinement export; narrowing
constructors and package ceilings; guest heaps; GPU; C lowering; Wasm;
`#[layout]`, raw pointers, `unsafe`, `extern`; check elision; hot reload beyond
`load` replacing a module and resetting state. Each stays where its LLP left it.
JavaScript emit is a stretch lane that begins only when the acceptance list
below reaches item 30; if it does not finish, v0 ships without it and says so.

## Architecture

[inferred] Pipeline: source files → `laser-syntax` (tokens, AST with a `NodeId`
per node, canonical printer) → `laser-sema` (resolution, types, traits,
effects, capabilities, ownership; output is `Tables` keyed by `NodeId` plus
diagnostics) → `laser-pilot` (lowering of AST + `Tables` to bytecode, the VM,
heap, scheduler, trace, capability fakes, session) → `laser-cli` (commands,
JSON output, `why` pages, conformance runner). `laser-core` holds spans,
diagnostics, JSON, SHA-256, and identities. `laser-js` is the stretch emitter.

[inferred] Each phase reports every independent failure in one run. A parse
error in one item does not hide diagnostics on another; a type error in one
function does not prevent checking the next. Queries on an invalid file return
the declared interfaces that parsed and label the rest unknown.

[inferred] VM: values are a Rust enum; value-form data is owned and moved;
objects and frozen payloads are reference-counted handles; resources carry a
generation and a closed flag; closures capture by value or handle. A task is a
stack of frames; `await` returns control to the scheduler with the task parked
on an operation id; the scheduler delivers completions in the fake script's
order, then timers in simulated-clock order, and never advances between session
operations. Traps unwind the task and invalidate its domain. The retention oracle
walks handles from a named root and reports reachable objects.

## Acceptance list

[inferred] v0 is done when each item below is checked by a fixture or a
command that runs in CI-free `cargo test` under one minute warm. Progress
reports count these items.

1. `cargo build` produces `laser` with zero external crates.
2. `laser check` on every positive fixture emits no error.
3. `laser check` on every negative fixture emits exactly the expected code at the expected span.
4. Newline termination and continuation rules fixtures.
5. All literal forms, templates, and escapes.
6. Records in three forms, profile default, public form spelled out.
7. Enums, tuples, fixed arrays, newtypes.
8. Exhaustive `match` with every pattern form; `E_NONEXHAUSTIVE_MATCH`.
9. Generics with bounds; `E_MISSING_BOUND`; trait dispatch; derives.
10. Checked arithmetic traps `E_OVERFLOW`, division by zero, `i53`/`size` ranges.
11. String scalar order including astral characters; no indexing; conversions.
12. Parameter modes; `E_USE_AFTER_MOVE`; `inout` mutation observed by the caller.
13. Views: `E_VIEW_STORED`, `E_VIEW_ACROSS_AWAIT`, `E_CLOSURE_CAPTURES_VIEW`.
14. Regions: `@r`, `promote`, static `E_REGION_ESCAPE`, `E_RESOURCE_IN_REGION`.
15. Frozen: `E_OBJECT_IN_FROZEN`; `Frozen.new`, `get`, structural equality.
16. Resources: `using`, `E_RESOURCE_UNCLOSED`, `Err(Closed)` after close, close exactly once.
17. Effects: inferred privately, `E_EFFECT_NOT_DECLARED` on `pub`, callback rows propagate.
18. Capabilities: `provide`/`uses`, `E_CAPABILITY_NOT_PROVIDED`, no ambient authority, forged capability rejected.
19. Dynamic access reservation: `E_ACCESS_CONFLICT`, `E_ITER_INVALIDATED`, labelled dynamic in the enforcement record.
20. Holes: `todo` checks against its signature; a test reaching one is `incomplete`.
21. Async: spawn, join, cancellation as `Err(Cancelled)`, orderly scope exit order, late completion fenced after close.
22. Listener delivery: registration order, A closing B during delivery prevents B, new subscriptions enter the next delivery.
23. Deterministic replay: the same fixture and script produce byte-identical traces twice.
24. `laser test` runs `test` blocks with fakes and reports per-test results with the revision.
25. `laser fmt` round-trips every fixture (`fmt(fmt(x)) == fmt(x)`), assigns `#[id]` once, and `--check` detects drift.
26. `laser why` has a page for every code the compiler can emit.
27. `laser query symbols|type|effects|capabilities` answer on the examples, including on a file with one invalid item.
28. `laser pilot --session` executes a scripted session covering every v0 operation.
29. The M0 subscription slice in `examples/subscription` passes its positive tests and its negative fixtures.
30. The key encoder in `examples/key_encoder` under `#[profile(systems)]` passes order-preservation tests against recorded byte fixtures.
31. Warm `laser check` of the examples under one second; warm Pilot evaluation of a small pure expression under 100 ms; both measured and recorded.
32. The conformance corpus has at least one positive and one negative fixture per numbered rule in the in-scope sections above, counted by a script.
33. Stretch: `laser build --target js` emits a module for `examples/key_encoder` and `examples/subscription` whose trace equals Pilot's on the portable fixtures.

## Lanes and model routing

[inferred] Following the [orchestrate](../.claude/skills/orchestrate/SKILL.md)
routing: implementation lanes run codex `gpt-6-astra` or `gpt-6.1-sol` at
xhigh in their own git worktrees on this machine; reviews of each landed
lane are blind, by `grok-4.7` and `gpt-6.1-sol`; the orchestrator writes the
shared interfaces, integrates, runs everything, and lands on `main`.

| Lane | Owns | Starts after |
|---|---|---|
| 0 orchestrator | Workspace, `laser-core`, `ast.rs`, `tables.rs`, `ir.rs`, prelude signatures, fixture format, briefs | now |
| 1 syntax | Lexer, parser with per-item recovery, canonical printer, `#[id]` assignment | lane 0 |
| 2 sema | Resolution, types, traits, effects, capabilities, ownership, `Tables` | lane 1 parses the fixtures |
| 3 pilot | Bytecode, VM, heap, scheduler, trace, builtins, fakes, retention | lane 0 (VM core), lane 2 (lowering) |
| 4 cli and corpus | Commands, JSON output, `why` pages, conformance runner, fixtures per rule | lane 0 |
| 5 examples | `examples/subscription`, `examples/key_encoder` and their tests | lane 1 |
| 6 session | `laser pilot --session` | lane 3 |
| 7 js (stretch) | `laser-js` and `runtime.js`, lockstep on fixtures | item 30 |

## What this displaces and unblocks

[inferred] This moves "a compiler, runtime, or backend" and "claims that
sample syntax is accepted" off the [NOT-DOING](../rules/NOT-DOING.md) list for
the v0 subset only, under ccheever's 2026-10-21 request. It unblocks M1 evidence
and the M0 oracle. It displaces nothing already allocated; the C lowering,
Wasm, caching, registry, and verification items stay deferred. A build/test
gate for the compiler joins `caps` only if it fits the 60-second budget;
otherwise it runs asynchronously and is attributed to the commit.

## Open questions

[inferred] For ccheever on waking: whether Rust and zero dependencies stand;
whether the JS stretch is worth finishing before M0 measurements; whether the
test-block `Caps.fake()` root is the right shape or tests should declare their
fakes in the manifest; and which of the v0 query kinds to delete after seeing
which ones the examples' repairs actually used.
--- END llp/0007-v0-implementation.plan.md ---
