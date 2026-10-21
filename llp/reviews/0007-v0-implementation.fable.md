# Laser v0 implementation plan — Claude directional review

**Reviewer family:** Claude
**Provider / runtime:** Claude Code CLI; claude-fable-5-1; xhigh
**Reported model:** Claude Fable 5.1
**Date:** 2026-10-21 (Pacific); started 2026-10-21T10:38:50Z; finished 2026-10-21T10:44:11Z
**Redacted:** no; final response preserved in full
**Method:** cli-runner; mutually blind; pass 1; read-only sandbox in the repository at 7dbb5305b65b0d33ca42ea5cf4a6a3240282ec15
**Runner exit:** 0
**Launch PID:** 42143
**Input SHA-256:** `7e3c577d2fe761a1d22c850df697c565c3c2e891e4ea9cb5c2ade74cf620ebef`
**Response SHA-256:** `a70864386ca0abc336088910055e1fdb13acbe1a7423bc2594649bf85c06b7a8`

[observed] Independent review of the [frozen packet](0007-v0-implementation.panel-input.md): LLP 0007 as first drafted, with read access to the corpus. Three seats ran together; Muse was attempted earlier in the session and its model was unavailable, so it did not sit. No seat saw another seat's response. The orchestrator (Claude Fable 5.1, the plan's author) is not counted as a reviewer; the Fable seat is a separate headless session. The response below is unabridged and advisory; it ratifies nothing.

---

Reviewer: Claude Fable 5.1 (model id `claude-fable-5-1`).

## Fundamental issues

**1. "Done" is the whole portable profile, not the slice. Under this deadline that inverts M1.**
LLP 0001 §8.2 defines M1 as a minimal parser, checker and Pilot *for the slice*. The plan's in-scope list covers language §§2–13 and §15 end to end, and item 32 asks for a positive and a negative fixture per rule in all of them. The two examples that M1 actually exists for are items 29 and 30, behind 28 other items. Because the pipeline is serial, nothing runs end to end until lanes 1, 2 and 3 have all landed. The likely state at the deadline is wide and shallow: many constructs half-checked and no running subscription. Item 32 is also not countable as written. The spec numbers sections, not rules, so no script can count "per numbered rule."
What I would do: make items 29 and 30 the definition of v0, plus the §17.1 negative fixtures the spec already lists. The v0 language is the closure of what those two programs need. Anything outside it is rejected with one diagnostic that names the construct as unsupported. Widen rule by rule only after both examples run. Replace item 32 with a count against an explicit rule list the orchestrator writes down.

**2. Lanes are cut by pipeline stage, so the critical path is serial and the biggest piece starts last.**
Sema is one lane. It holds generics, trait dispatch, effect rows with row variables, closure capture inference, exhaustiveness, moves, views and regions. It cannot validate anything until lane 1 parses fixtures, lane 3's lowering waits on it, and lanes 5 and 6 wait on lane 3. A one-to-three-day budget cannot absorb a serial chain whose longest link is also its latest starter.
What I would do: spend the first hours on one thin vertical slice: lex, parse, check and run functions, integers, records, `match` and `List`. Then cut lanes by feature across all stages, each owning its parser cases, checker pass, interpreter cases and fixtures: records/enums/match; async, scopes, resources and fakes; effects, capabilities and `provide`; views, regions and moves. The effect, capability and ownership checks are separate passes over typed tables and parallelize naturally. The plan's own phrase "crate per feature slice" describes this; its lane table does the opposite.

**3. The bytecode tier is avoidable work for v0.**
The rationale is that a tree walker cannot suspend mid-expression, and `await` is a prefix expression in the grammar, so mid-expression suspension is real. But the cheap fix is not a bytecode compiler. Run each Laser task on its own OS thread and pass the world through a channel as a baton: an index-based heap arena plus scheduler state. Only one thread ever runs, so determinism, `step`, scripted completions and trace order are preserved. An `await` is a channel round trip. Traps return from the thread and mark the domain invalid. This deletes the IR, the lowering pass and the VM, each of which must agree with sema on every construct, and leaves one interpretation per construct. Standard-library threads and channels keep the zero-crate rule. The toolchain spec only says Pilot executes checked IR without code generation, and a checked AST with tables is that. Bytecode is the right design once Pilot speed matters. It is not the right v0 under this clock. If threads are unwelcome, the fallback is to have the formatter hoist `await` to statement position, which "one spelling per construct" already permits, and keep explicit frames only in async bodies.

**4. The static list is over-committed, and "fall back to dynamic" is not free.**
M1 explicitly allows labelled dynamic enforcement, and only region escape must be static before M2, which is not v0. The plan promises nine static rule families on day one. Some are cheap once types exist: the §8.5 containment rules are checks on type declarations, `@r` escape is type-level, unclosed resources are a scope-exit walk. But closure-capture and view-across-await need liveness and escape analysis, and a dynamic fallback for them requires runtime view tracking, which is more work than the static check. So a lane that misses the static deadline has no cheap exit.
What I would do: commit statically to types, effects, `uses`/`provide`, straight-line moves, the type-level containment rules and region escape. Give the enforcement record a third mode, `unsupported`, meaning Pilot refuses programs that need that rule. It is honest, it is labelled as the spec requires, and it keeps the subset tied to the examples.

**5. Prelude bootstrapping puts the hardest checker features on the runtime lane's critical path.**
A `prelude.lsr` declaring `List<T>`, `Map<K: Ord, V>`, `Iter` and `impl Ord for i53` means no builtin call can run until the checker handles generic impls and trait method resolution. Lane 3 is blocked on the deepest part of lane 2 for its first test.
What I would do: start lane 3 from a Rust-side builtin signature table. Land `prelude.lsr` when the checker accepts it, with a test asserting the two tables agree. Keep the end state; take it off the critical path.

## Decisions

| Decision | Keep? | Confidence | Note |
|---|---|---|---|
| Rust, stable, edition 2024 | Keep | 80 | Right fit for a compiler and for the agents writing it. It is a human choice under the rules, and the plan correctly flags it for ccheever. |
| Zero external crates | Keep | 75 | Hand-written JSON and SHA-256 are a few hundred lines. Note that Rust's standard hash map iterates in random order, so the interpreter needs its own insertion-ordered map. |
| Bytecode VM over tree walker | Do not keep for v0 | 40 | See issue 3. Resumable tasks come from threads or statement-level frames at a fraction of the cost. |
| Static/dynamic split as listed | Do not keep as written | 35 | See issue 4. Narrow the static set and add an `unsupported` mode. |
| Prelude with intrinsics | Keep the end state, not the sequencing | 55 | See issue 5. |
| `test` blocks with `Caps.fake()` | Keep | 70 | Matches §12 and §9.2. Manifest-declared fakes can come later without changing tests. |
| Cargo workspace at root, `crates/*`, fixtures, examples | Keep | 85 | Fits the file cap and the existing gate. The build/test gate correctly stays off `caps` unless it fits 60 seconds. |

## Verdict

Right problem and mostly the right stack. The plan targets M1, names an implementer and date, moves the compiler off the scope fence with the required displacement note, and picks sensible foundations. What breaks it under a one-to-three-day budget is the definition of done and the cut of the lanes. As written it is a full-language conformance program with the slice at the end. Make the two examples the acceptance, build one vertical slice before widening, cut lanes by feature, drop the bytecode tier for v0, and admit `unsupported` as a labelled enforcement mode. With those changes it is achievable in the window and the v0 will match what LLP 0001 §8.2 asked M1 to prove.
