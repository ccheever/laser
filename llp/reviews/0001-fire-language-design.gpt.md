# LLP 0001 directional review — GPT

**Reviewer family:** GPT
**Provider / runtime:** OpenAI Codex CLI; gpt-6-astra; max
**Date:** 2026-10-20
**Redacted:** no
**Method:** cli-runner

[observed] Two actual blind reviews from this family are preserved below,
without rewriting their conclusions; line-end whitespace is normalized. The orchestration session authored the
revision and is not counted as an independent reviewer. The supplied briefs
asked about fundamental direction, not code or line-level editing. Each pass
used the same prompt for all seats; no seat saw another's response. Consumer
source code was not supplied. Reviews are advisory and do not accept the LLP.

Command configuration: `codex exec -m gpt-6-astra -c model_reasoning_effort="max"`. Prompts were passed as input by the local
runner. The exact shared inputs are preserved in the
[GPT artifact](0001-fire-language-design.gpt.md#pass-1-review-input).
A review evaluates its input snapshot, not every subsequent working-tree edit.

## 2026-10-20 — pass 1

**Input SHA-256:** `fde9136aab9636ea75f8124693eb558796179e7f4c21dfc9fb662d9ca21fe355`
**Runner exit:** 0
**Elapsed seconds:** 217.8
**Input:** [pass 1 snapshot](0001-fire-language-design.gpt.md#pass-1-review-input)

[observed] Unabridged reviewer response follows.

---

I favor the proposed single-language direction. It is coherent, provided portability covers ordinary application behavior as well as systems kernels. **Confidence: 0.85.** This is an advisory recommendation, not acceptance of the Draft mechanisms.

1. **The small common subset could conceal the unresolved memory/runtime split.**

   Agreement on values, errors and effects is insufficient if retained objects, closure captures, resource destruction or cancellation behave differently across targets. Simple conformance programs could pass while browser applications effectively use one programming model and native applications require another. Lexical borrows and arena handles are candidates; their ability to support long-lived, changing application graphs remains the central experiment.

   **Alternative:** Specify a portable ownership and resource-lifetime contract, including identity, sharing, capture and destruction, and exercise it with stateful application code. Host GC may change physical reclamation without changing source-level resource obligations. Explicit target restrictions are sufficient for unavailable platform facilities or layout operations; they cannot substitute for resolving incompatible lifetime semantics. If applications need shared ownership, give that abstraction an explicit contract across supporting targets. Do not let it appear implicitly only on JS.

2. **The foreign-code trust boundary remains missing from the effect and capability story.**

   The revision correctly introduces validation and lifetime rules for bindings, but those do not establish what arbitrary imported code can do. A JS callback or wrapped Rust library can contain ambient I/O, hidden nondeterminism or retained references. This leaves historical claims that the compiler proves dependency capability restrictions, and that those restrictions automatically survive interoperation, unsupported.

   This is fundamental because foreign dependencies are essential to replacing both incumbents. Their contracts determine which safety, replay and verification claims remain meaningful throughout an application.

   **Alternative:** Separate guarantees established for checked Fire code from contracts trusted at foreign boundaries. Require explicit foreign effect and ownership contracts, conservative defaults, and an identified trusted adapter layer. Treat stronger restrictions on untrusted foreign code as an isolation requirement, not something supplied by types or input validation alone. Historical package-level security claims must be narrowed accordingly.

3. **Parser/codec-first sequencing delays the experiment most likely to reject the design.**

   Parsers, codecs and isolated native calls can succeed without demonstrating a viable replacement for TypeScript application code or Rust’s retained state and callback machinery. Separate ownership examples and async JSON examples can likewise miss their difficult interaction. The proposed vertical slice should organize those early milestones.

   **Alternative:** Start with one bounded live-subscription path from the local-first backend: decode one mutation shape, persist through an existing adapter, update retained state, notify a registered callback, then unsubscribe or cancel while I/O is pending. Replay the operation sequence and compare observable results with the incumbent implementation. Keep the query shape fixed and use existing storage infrastructure.

   This small slice forces allocation, graph ownership, escaping closures, async resource lifetimes, errors, schemas and ordinary application changes into the same program. Follow it with a narrow retained-callback slice from the UI runtime before generalizing the ownership design.

   Specify and execute the first slice in Pilot, then use JS emission to test the application-language replacement directly. Require the same portable core to run through an existing native backend or C lowering as the next gate; subsequently require Wasm conformance. This preserves the one-backend-at-a-time constraint while preventing success in one memory regime from standing in for the others.

   Precommit falsifiers: essential product logic must not migrate into adapters to make Fire appear successful; ordinary changes must not require pervasive unsafe code or target-specific lifetime rewrites; and total bridge work, retained memory, execution costs and agent effort must meet the stated budgets. Count those costs across the complete slice.

---

## 2026-10-20 — pass 2

**Input SHA-256:** `37da2ac43f5563f312cc30b83f2a62e51d0dc533713c8a32099d81676c5c0dfd`
**Runner exit:** 0
**Elapsed seconds:** 172.3
**Input:** [pass 2 snapshot](0001-fire-language-design.gpt.md#pass-2-review-input)

[observed] Unabridged reviewer response follows.

---

I would advance this direction to M0: **one safety and resource model, with a small set of explicit memory policies and checked transitions.** The amendment is coherent. Confidence is high in that direction, moderate in whether it will deliver simpler authoring across all three targets. The application default should remain an experimental outcome.

Three fundamental issues remain:

1. **Resource ownership must remain accountable inside shared graphs.**
   Prohibiting cleanup through finalizers is necessary, but does not identify who closes a resource when a subscription retains a callback that retains the subscription. Cancellation during suspension makes this an ownership question, not merely a cycle-collection question.

   This is fundamental because native reference counting and JS GC could otherwise produce different subscription behavior despite each implementation being memory-safe.

   **Alternative:** Test a model in which every resource has an explicit accountable owner or scope, while shared graphs hold access handles with defined validity after closure. Specify outstanding callbacks, late completions, and cleanup on failure under that model. Other arrangements can remain candidates, but collector timing must never decide required cleanup.

2. **The policies need one vocabulary for validity and access.**
   The table combines several dimensions: storage placement, reclamation, ownership, and mutation permissions. That is acceptable as a small menu of supported combinations; it becomes separate languages if each combination invents its own rules for references, callbacks, generics, and failure.

   This is fundamental because local module defaults alone cannot make independently written libraries compose safely.

   **Alternative:** Establish a small common contract before choosing defaults. Different policies may grant different capabilities, but every public boundary must describe them using the same rules. Module defaults should resolve into those contracts without changing their interpretation for callers. Defer general policy polymorphism until concrete library reuse requires it.

   “One semantics” need not mean that changing an owned value into a shared value preserves behavior. It means that the resulting identity, copying, access, and lifetime differences are explicit—and that the same supported program has the same contract on every target.

3. **The comparison must test composition, not just two implementations of a subscription.**
   M0 already mentions transitions, but “fits a reviewable model” is too permissive as its sole advancement gate. A managed implementation and an arena implementation could each succeed while avoiding the difficult boundary between them.

   This is fundamental because developer-selectable policies are justified only if ordinary code can cross those boundaries without pervasive copying, manual lifetime coordination, or adapters containing the product logic.

   **Alternative:** Require the slice to combine temporary region data, retained shareable state, and an owned subscription. Exercise promotion or handles, attempted escapes, callback reentry, cancellation during suspension, and repeated updates while the subscription remains alive. The last case exposes an arena design that appears attractive only because every test ends immediately after its allocations.

The **minimum common contract** should cover:

- Value identity, equality, copying, moving, sharing, and promotion.
- Reference validity and mutation authority, including suspension and reentry.
- Resource ownership, closure obligations, cancellation, and post-closure access.
- Allocation and failure effects, including conversions, callbacks, and cleanup paths.
- Portable observations and explicit target restrictions. Collection timing must not control portable functional behavior; retention and reclamation costs remain separate, measured obligations.

For the first profile, excluding finalizer callbacks and collection-sensitive weak-reference behavior is a reasonable candidate restriction. Their eventual inclusion need not be decided now.

The first comparison is **bounded in scope and capable of falsifying a concrete candidate**, provided setup freezes one shareable-data candidate, one arena strategy, their supported transitions, and the common behavioral contract. Keep the incumbent and cheap tooling improvement controls already proposed. Define failure gates before running: required behavior cannot be represented, ordinary changes require pervasive lifetime plumbing, hard behavior migrates into adapters, retention grows beyond the agreed workload budget, or target implementations require incompatible contracts.

It cannot falsify every possible multi-policy language, and it should not select a universal memory default. Its defensible outcome is narrower: reject a candidate, or select a provisional application default and boundary model for the next experiment. M3 must retain an independent opportunity to reject that model for systems work.

---

## Disposition

[inferred] Revise and remain Draft. The integrated treatment of agreements,
single-seat hypotheses and unresolved choices is in
[LLP 0003](../0003-prior-art-lessons.research.md#panel-findings--2026-10-20).
The final working text incorporates second-pass advice and has not received a
third panel pass. No claim of reviewer acceptance is made.

## Input provenance

[observed] Pass 1 was prepared against original repository HEAD
`a860d2fcfb235b36c6741fbf7e21cf99964b3399` plus the proposed replacement
amendment in the prompt. Pass 2 captured the revised working design and the
user's memory-policy steering. The exact text below is authoritative for what
was reviewed, including historical proposals subsequently corrected. It is not
a second live design document. The UTF-8 input hashes above include each
prompt's original trailing newline.

[observed] Optional Muse (`muse-wonder-full`, xhigh) failed to start on pass 1
because the requested model did not exist or was not available to that CLI.
It returned no review and was not counted. GPT, Claude and Grok all returned
successfully on both passes.

## Pass 1 review input

`````text
You are one reviewer on a blind directional panel requested under this repository's panel skill. Do not spawn agents, use tools, read other files, run commands, or edit anything. All context is below; respond with your review only.

The human has now clarified: review and revise all Fire language research and planning because Fire should replace Rust and TypeScript for exact2, snapback4, and broadly the software they write. Fire is design-only; no compiler exists. All mechanisms remain Draft. Goal clarification overrides the historical permanent TypeScript application tier.

Proposed revision for your critique:
- One general-purpose Fire source language for systems, application logic, services, scripts, and browser modules. TypeScript and Rust are adoption/FFI bridges, not required permanent tiers. Existing domain languages can remain product interfaces; replacing them is not necessary to replace their implementation languages.
- Native libraries/executables, browser JavaScript and Wasm are required product outcomes. Define one observable value/error/effect model; use a small common subset for cross-target conformance. Direct JS emit can use host GC, while native/Wasm systems code has no mandatory tracing GC. Do not claim erasure, zero runtime, or free boundaries. Backend choice based on real modules; prototype no more than one compiled backend initially after an interpreter.
- Safe ownership with owned values, lexical borrows, explicit arena handles, destruction, owned closure captures, no mutable aliasing; reference escape and Send/shared-state rules must be demonstrated before adopting them. Ergonomic allocation through explicit caller-provided environments, statically visible allocation. Tiger no-allocation/loop-bound restrictions are an opt-in checked profile.
- Early design includes fallible async I/O, cancellation/drop behavior and resource ownership, callbacks, collections, Unicode/bytes, generics, diagnostics, JSON codecs, platform bindings. The task scheduler is a real component, not 'async without a runtime'. Pure semantics and controlled replay do not imply deterministic parallel production execution.
- Validate types, ownership, required effects before executing checked programs in Pilot; expensive optimization/proofs asynchronous. Lean model and differential testing pay first; proofs optional per supported construct, never 'proof = whole machine-code correctness'. Data schemas need explicit wire policies and evolution, no claim of lossless arbitrary TypeScript projection.
- Simple initial compilation and explicit exports before function-grain distributed caches or custom native backend. Existing native backend or C is a bounded prototype option, not free interop. Narrow C ABI wrapping Rust crates; JS import bindings carry validation and lifetime rules. No stable Rust ABI promise.
- Workload-led milestones: inventory and current Rust/TS baselines; executable semantic core and safe ownership examples; small parser/codec/native seam from the actual products; comparable app-side async JSON logic and browser/native execution; a vertical product slice; only then widen targets/cache/proof sophistication. Each milestone has a falsifier and correctness/latency/size/memory/agent-cost acceptance criteria. No all-at-once rewrite or self-hosting first.

Generic workload facts: cross-platform UI runtime/compiler with callbacks, retained graphs, rendering/text and TS data modules; local-first backend with rule/query interpreter, durable mutations, browser/native replicas, offline replay and live subscriptions. Need to test both systems and ordinary application ergonomics early, not only numeric kernels.

Questions: Is this a coherent way to replace both incumbent languages? Which load-bearing choices are wrong or missing? Is a common source language with explicit target restrictions sufficient or does it hide an unresolved memory/runtime split? Which first slice and sequencing best falsify the idea cheaply?

Report only fundamental/directional/structural issues, at most five, serious first. For each state issue, why fundamental, and alternative. No naming, syntax, implementation edge-case nitpicks. State chosen direction and confidence number. Judge the proposed revision, using historical text below to detect missed contradictions. Your report is advisory, not human acceptance.


--- HISTORICAL llp/0000.000-fire-goals.principles.md ---
# LLP 0000.000: The Four Goals of Fire

**Type:** Principles
**Status:** Draft
**Systems:** Language, Compiler, Kiln, Pilot, Interop
**Author:** ccheever / Codex
**Date:** 2026-10-20
**Related:** LLP 0000, LLP 0001

## Summary

[confirmed] ccheever, 2026-10-20: Fire has three clear goals: be extremely agent
native, make maximum performance possible, and compile quickly and efficiently.
There is also a fourth ambition: work seamlessly with TypeScript and run quickly
in the browser, through Wasm or a TypeScript-related execution path. Its exact
form and wording are still being worked out.

[inferred] A compact statement of the four goals:

1. **Extremely agent native.** Make it unusually easy for agents to write,
   understand, verify, and change correct programs.
2. **A very high performance ceiling.** Make it possible to approach the limits
   of the target machine when the workload warrants the effort.
3. **Fast, efficient compilation.** Minimize both time to useful feedback and
   the computation required to produce it.
4. **Seamless TypeScript integration and fast browser execution.** Make Fire
   useful inside ordinary web applications, with an execution path suited to
   the workload. This wording is provisional.

[observed] [LLP 0001](0001-fire-language-design.rfc.md) explores mechanisms that
could serve these goals. This document describes the outcomes those mechanisms
should be judged against. Fire remains in the design phase.

## 1. Extremely agent native

[confirmed] ccheever, 2026-10-20: Fire should be **extremely agent native**.

[inferred] The unit to optimize is the complete agent development loop:
understand the task, inspect the program, make a change, check it, and use the
result to make the next change. A language succeeds here when the agent can
establish what its code means and whether it works with little ambiguity or
unnecessary context.

[inferred] Proposed implications:

- **Local understanding:** interfaces expose the information needed to reason
  about behavior, resources, and side effects.
- **Checkable intent:** types, tests, contracts, and other verification tools
  give the agent evidence that a change satisfies its purpose.
- **Useful feedback:** diagnostics identify the cause, location, and relevant
  context in a form that tools can consume.
- **Inspectable behavior:** generated code, dependencies, and compiler decisions
  can be queried rather than reconstructed by guesswork.
- **A small, coherent model:** the language and toolchain are practical to learn
  and carry in context; humans can review the resulting work.

[inferred] Evaluate this goal through representative agent tasks: correctness,
iterations to a verified result, context consumed, and human intervention needed.
Concise syntax alone would be an incomplete measure.

## 2. A very high performance ceiling

[confirmed] ccheever, 2026-10-20: Fire should offer **maximum performance, or at
least the possibility of it**.

[inferred] The central ambition is to keep a path open to excellent execution
speed and resource efficiency. An agent or programmer should be able to choose
appropriate representations and algorithms, understand their costs, and remove
overhead when performance matters. Achieving that ceiling can require deliberate
work and specialized code.

[inferred] Proposed implications:

- Give programs meaningful control over memory layout, allocation, data movement,
  and execution strategy where the target permits it.
- Make abstraction costs visible and allow unnecessary work to be eliminated.
- Preserve room for target-specific optimization and explicit low-level control,
  with the associated safety obligations visible.
- Assess the whole workload: execution time, memory, startup, and boundary costs
  can each determine whether an application is fast.

[inferred] Evaluate optimized implementations of representative workloads
against strong implementations on the same target, with equivalent correctness
requirements. Wasm and native execution need target-appropriate comparisons.
No benchmark result or universal zero-overhead guarantee is claimed here.

## 3. Fast, efficient compilation

[confirmed] ccheever, 2026-10-20: Fire should have **fast, efficient compilation**.

[inferred] Fast compilation means a short wait for a useful answer. Efficient
compilation means doing little unnecessary work to produce that answer. Both
matter for a single developer and for many agents making related changes.

[inferred] Proposed implications:

- Keep checking and running small changes responsive as projects grow.
- Reuse valid work and limit the consequences of a local edit.
- Make clean builds practical; account for CPU, memory, and total work as well
  as elapsed time.
- Allow different amounts of optimization or verification effort for different
  tasks, with clear guarantees about what each mode checks.

[observed] Incremental compilation, shared caching, explicit interfaces, and
Pilot's interpreter are ideas in [LLP 0001, Part 5](0001-fire-language-design.rfc.md#part-5-compile-time).
[inferred] They are candidate means of reaching the goal; their value depends
on measured results, including cache misses and invalidation costs.

[inferred] Evaluate clean builds, warm builds, local edits, interface edits, and
time to the first useful diagnostic or test result. Include resource use so
that moving work elsewhere does not conceal its cost.

## 4. Seamless TypeScript integration and fast browser execution

[confirmed] ccheever, 2026-10-20: Fire should work seamlessly with TypeScript
and run quickly in the browser as Wasm or through a TypeScript-related path.
The architecture and how to describe this as a goal remain open.

[inferred] Working wording: **Fire should fit naturally into TypeScript
applications and provide a fast path to browser execution.** A developer should
be able to use Fire where it helps while keeping a coherent application,
understandable types, and predictable costs at the boundary.

[inferred] Possible approaches, which may be combined:

| Approach | Intended benefit | Questions to resolve |
|---|---|---|
| Fire to Wasm, imported from TypeScript | Bring Fire's execution model into a web app | Types, data ownership, calls, startup, and data transfer |
| Fire to JavaScript or TypeScript | Use the browser's JavaScript execution path | Supported language subset, semantic fidelity, and generated-code cost |
| TypeScript as a companion tier | Keep application code in TypeScript and move selected work into Fire | Shared interfaces, testing, packaging, and ease of moving a module |

[inferred] “As TypeScript” could mean generated TypeScript that goes through
the application's usual JavaScript build, rather than a requirement that the
browser execute TypeScript source directly. It could also mean that TypeScript
remains a separate companion language. This goal leaves that distinction open.

[inferred] Judge candidate designs by the application experience: typed imports,
little hand-maintained glue, useful errors, and ordinary packaging and testing.
Measure browser startup, download size, steady-state work, and cross-language
calls and data movement. The goal concerns the complete application experience.

## Tradeoffs and open questions

[inferred] These goals should guide choices together. A feature that improves
execution speed but makes every edit expensive has a cost against goal 3.
A convenient browser representation that obscures allocation or copying has a
cost against goal 2. Record such trades explicitly; no priority order is settled
by numbering the goals.

[inferred] Questions for subsequent design work:

- Which agent tasks and workloads should define the first concrete success criteria?
- What performance control is essential in the first Fire subset?
- Which checks are necessary before execution, and which can run separately
  without hiding the guarantees of the executed program?
- Is goal 4 primarily interoperation, multiple compilation targets, or a shared
  programming model? Which semantics and guarantees must survive each boundary?
- How should conflicts among the goals be resolved for a particular workload?

[observed] [LLP 0001, Part 9](0001-fire-language-design.rfc.md#part-9-pairing-it-with-a-js-compatible-scripting-tier)
already explores a TypeScript companion tier and alternatives.
[confirmed] ccheever's 2026-10-20 clarification keeps the fourth goal open;
that earlier proposal does not settle its final shape.


--- HISTORICAL llp/0001-fire-language-design.rfc.md ---
# LLP 0001: Fire — an agent-native systems language

**Type:** RFC
**Status:** Draft
**Systems:** Language, Compiler, Kiln, Pilot, Forge, Interop
**Author:** Original repository contributors; Codex (LLP migration)
**Date:** 2026-10-20
**Related:** LLP 0000, LLP 0001.000
**Provenance:** [observed] Migrated from docs/design.md at git commit 4b090c5. The original body is preserved below; only its title and this metadata were added. Its rationale and examples are proposals, not independently verified implementation claims.

> **Decisions so far:** the language is called **Fire** (source files `.fire`). The scripting/light tier is **literally TypeScript** (agent-strict profile, §9.2), not a new dialect. The package registry is **npm** (§10).
>
> **Toolchain names:** `fire` = compiler/CLI · **kiln** = build system + shared content-addressed cache · **forge** = package registry · **pilot** = instant IR interpreter/REPL (as in pilot light: always warm, runs code with no build step).

## Part 1: Why agents like Rust

The main reason: **Rust's costs land on whoever writes the code, and its benefits go to whoever runs and maintains it.** For humans, the borrow checker, verbosity, and explicit error handling are a real tax. For an agent, writing them is nearly free. So the cost side shrank and the benefit side stayed the same.

The specific reasons, roughly in order of importance:

1. **The compiler acts as an oracle.** Agents work in a generate → check → fix loop. Rust's checker catches a huge class of bugs (use-after-free, data races, null, missing match arms, unhandled errors) *before anything runs*, and its diagnostics are precise, located, and often include a machine-applicable fix. "If it compiles, it probably works" is exactly the property you want when no human reads every line.
2. **Local reasoning.** Signatures carry most of the meaning: ownership, mutability, `Result` instead of hidden exceptions, `Option` instead of null, `Send`/`Sync`. An agent can understand a function from its signature and a small window of context. Context windows are the agent's working memory, so this matters a lot.
3. **One canonical toolchain.** cargo, rustfmt, clippy, `cargo test`, docs.rs, lockfiles. There's one obvious way to build, test, format, and add a dependency. Agents waste a lot of turns fighting build systems (CMake, Python packaging, JS bundlers). Rust mostly avoids that.
4. **Performance without a GC, plus a story for rewrites.** "Rewrite the slow JS/Python tool in Rust" (ruff, uv, biome, rolldown, turbopack) is now a cheap, well-defined agent task with a big payoff.
5. **Good training data.** The language is stable (editions), the code is idiomatic and consistent, docs are uniform, and there are lots of tests. Models have strong priors for it.
6. **Reach.** C ABI, Wasm, embedded, and all major OSes from one language.

**Where Rust hurts agents:**
- **Compile times** slow down the inner loop. That loop is the agent's whole job.
- **Lifetimes, async, and trait-solver errors.** These are where agents spiral: long error cascades, `'a` soup, `Pin`, and orphan rules.
- **Macros, especially proc macros, are opaque.** The agent can't see what code actually exists.
- **`unsafe` and `build.rs` are escape hatches** that the type system says nothing about.
- **No capability or effect tracking.** Any dependency can open sockets or read `~/.ssh`. This is a supply-chain problem that gets worse when agents add dependencies freely.
- **Semantic information is locked inside rust-analyzer**, not exposed as a stable, queryable API.

A new language should keep items 1–6 and fix this list.

---

## Part 2: Design principles

The primary user is **a model plus a toolchain, with humans reviewing.** Optimize for:

- **Local reasoning.** Everything a function can do is visible in its signature.
- **A checkable spec.** Intent (contracts) lives in the code and the toolchain checks it.
- **Fast feedback.** Check and test should take milliseconds, not minutes.
- **A queryable compiler.** The compiler is a service with an API, not just a CLI that prints text.
- **Low ambiguity.** One canonical form, a small grammar, and a spec short enough to fit in context.

---

## Part 3: Verifiability, testability, analyzability

### 3.1 Effects and capabilities in the type system
Every function declares what it can do: `io`, `alloc`, `panic`, `unsafe`, `nondet` (time, randomness), `blocking`. Capabilities are ordinary values passed in from `main`. Nothing is ambient.

```
fn parse(buf: []u8) -> Result<Header, ParseError>          // pure: no alloc, no io, no panic
fn load(fs: Fs, a: Alloc, path: str) -> Result<Config, E> ! {io, alloc}
```

What this buys you:
- **Security.** A dependency without `Net` can't touch the network, and the compiler proves it. Package manifests list the capabilities each dependency is granted.
- **Testability.** Because all I/O, time, and randomness go through capabilities, you can swap in a deterministic simulator. That gives you TigerBeetle/FoundationDB-style deterministic simulation testing as a language feature, not a heroic architecture choice.
- **Performance contracts.** `noalloc` and `nopanic` become checked properties, not conventions.

Prior art: Koka, Roc, Austral, Pony, Zig's new `Io` interface.

### 3.2 Graded verification: assert → property test → model check → proof
Contracts are syntax, not comments:

```
fn transfer(l: &mut Ledger, from: AccountId, to: AccountId, amt: u64) -> Result<(), TxError>
    requires from != to
    ensures  l.total() == old(l.total())
```

The same contract can be:
- checked at runtime (debug builds),
- fuzzed or property-tested automatically (the toolchain generates inputs from types and preconditions),
- bounded-model-checked, or
- discharged by an SMT solver (Verus, Dafny, SPARK, Liquid Haskell).

You pick the level per function. Agents are surprisingly good at writing proofs *when a checker gives feedback* (see recent results with Verus and Lean). This is the most valuable direction for "trust code no one read."

**Refinement types for integers and indices** (`u32 where < buf.len`) eliminate bounds checks and prove their absence. That's a win for verification and performance at the same time.

### 3.3 Determinism by default
Hash map iteration order is fixed, there's no ambient time or RNG, floating-point semantics are pinned, and builds are bit-reproducible. A failing test should replay exactly from a seed.

### 3.4 The compiler as a queryable service
- Diagnostics are structured (JSON) with machine-applicable fixes. Errors don't cascade: one root cause produces one error.
- A query API: type of expression X, callers of Y, effect set of Z, "what does this comptime expand to," semantic diff between two versions.
- Semantic edits as compiler operations: rename, add field, change signature with all call sites updated.
- Definitions get stable, content-addressed IDs (the Unison idea), so references survive moves and renames.

### 3.5 Remove opaque metaprogramming
No proc macros. Use **Zig/Jai-style comptime** instead: ordinary code that runs in the compiler. It's sandboxed (no I/O), deterministic, cached by hash, and its output can always be inspected.

### 3.6 Simpler ownership than Rust
This is where agents struggle most in Rust. Options:
- **Second-class references** (Hylo / mutable value semantics). References can be passed but not stored in structs. That removes lifetime parameters in roughly 90% of code.
- **Handles and arenas for graphs.** Indices plus generation counters (Vale, ECS) for cyclic structures, instead of `Rc<RefCell<>>` or lifetime gymnastics. This is also exactly what Tiger style and data-oriented design recommend for performance.
- **Linear types** for resources that must be consumed (files, transactions), as in Austral.

Keep Rust's guarantees (no use-after-free, no data races) with a smaller surface. `unsafe` is an effect, so it shows up in signatures and in a transitive audit report.

### 3.7 Explicit at boundaries, inferred inside
Public items require full signatures, including effects. Inside function bodies, inference is fine. This keeps type-checking modular, which matters again for compile time (§5).

---

## Part 4: Extreme performance and Wasm with zero runtime

### 4.1 What Tiger style teaches, and how a language can enforce it
TigerBeetle's rules:
- allocate all memory at startup and never after
- put an explicit upper bound on every loop and queue
- no recursion
- dense assertions (around 2 per function)
- fixed-size types
- zero dependencies
- deterministic simulation testing

Today these are discipline. A language can make them **checked properties**:
- `alloc` is an effect, so a module can be marked `static_alloc` (allocates only during an init phase).
- Bounded loops and capacities are declared and checked: `for i in 0..n bound 1024`, `Queue<T, cap = 4096>`.
- No recursion (or bounded recursion), which lets the compiler **compute maximum stack depth**. That's great for Wasm, embedded, and fibers.
- The compiler reports a **static memory budget**: "this binary uses at most 48 MB."
- Assertions are cheap and first-class, and they double as contracts (§3.2).

### 4.2 Memory management
- **Explicit allocators** passed as capabilities (Zig).
- **Regions and arenas as first-class constructs** (MLKit, Cyclone). For example: allocate per request, free the whole region at once, and have the compiler prove that nothing escapes.
- **Layout control:** `soa` annotations that turn `[]Particle` into struct-of-arrays without changing call sites (Jai had this), explicit alignment and packing, and `repr(C)`.
- **Portable SIMD** as a first-class vector type that maps to SIMD128 on Wasm.

### 4.3 Wasm with no runtime
- No GC, no runtime, no unwinding. Panics trap or abort, and errors are values.
- No hidden allocations, and a tiny freestanding core library. Hello world should be bytes, not kilobytes.
- Async without a runtime: stackless coroutines compiled to state machines over completion-based I/O passed as a capability. Avoid Rust's "pick an executor" ecosystem split.
- Map directly to Wasm features (multi-value, bulk memory, SIMD, tail calls), and generate component-model / WIT bindings automatically.
- Refinement types (§3.2) remove most bounds checks, which is where Wasm usually loses to native.

---

## Part 5: Compile time

### 5.1 Why Rust is slow
- **Monomorphization** produces huge amounts of LLVM IR, and the same generics are re-instantiated in every crate.
- **LLVM** is often more than half of build time, even in debug builds.
- **The crate is the unit of compilation and parallelism**, which is coarse.
- **Proc macros and `build.rs`** have to compile and run before your code does.
- **The trait solver** and type-level computation can blow up.
- **Linking.**

### 5.2 Lessons from Zig, Jai, Go, and Carbon
- **Zig:** a self-hosted x86/Wasm backend for debug builds (no LLVM), incremental compilation that patches the binary in place, comptime instead of macros, a cross-compiler included, and the build script written in the language.
- **Jai:** a fast custom backend for debug and LLVM only for release, the whole program as one compilation unit with no headers, metaprograms that run in the compiler, and a target of more than a million lines per second.
- **Go:** designed for compile speed. No import cycles, compact export data, and a deliberately simple type system.
- **Carbon toolchain:** a data-oriented compiler with flat arrays and struct-of-arrays IR instead of pointer-heavy ASTs. Targets are ~10M lines/s for lex+parse and ~1M lines/s for semantic analysis.

### 5.3 The design
1. **Explicit public signatures mean body edits don't invalidate dependents.** Only the changed function is re-checked and re-generated, then relinked.
2. **Function-level, query-based incremental compilation** (salsa-style), not crate-level.
3. **Content-addressed, global, shared caching.** Every compiled artifact is keyed by the hash of its definition plus the interface hashes of its dependencies. **This is the big one for agents:** a fleet of agents compiling near-identical code shares one remote cache, so most "builds" become cache hits. Bazel's idea, applied at function granularity and built into the language.
4. **Generics:** use dictionary-passing (shared code) in debug builds and monomorphize only hot or release paths. Swift does a version of this. It kills code bloat during iteration.
5. **A fast debug backend straight from typed IR**, with no LLVM. Wasm is the easiest target to emit fast. Debug builds can be Wasm running in a JIT, and tests can run on an **IR interpreter with no codegen at all**. The agent's check+test loop then never needs a native binary.
6. **Hot patching:** replace a function in a running test process.
7. **Keep type-checking near-linear.** No Turing-complete trait resolution, no implicit global search, and coherence rules simple enough to check locally.
8. **Verification is modular and cached too.** Contracts are the interface, so proving one function only needs its callees' contracts, not their bodies. SMT results are cached by hash.

### 5.4 Parallelism, including GPUs (an honest assessment)
- **Multicore first.** With a context-free grammar, no textual includes, and explicit signatures, *every phase becomes embarrassingly parallel at function granularity*: parse files independently, type-check each body independently, generate code for each function independently. A 64-core box should be fully saturated.
- **Distributed:** the content-addressed cache plus function-level units means remote execution works naturally.
- **GPUs:** most compiler work (type inference, optimization, register allocation) is branchy, pointer-chasing, and irregular, which is a poor fit for SIMT. But there is real prior art:
  - **Pareas** (Voetter et al., 2022): lexing, parsing, semantic analysis, and codegen on the GPU for a small language, at millions of lines per second.
  - **Co-dfns** (Aaron Hsu): an APL compiler expressed as data-parallel array operations, running on the GPU.
  - Parallel lexing and bracket matching via prefix sums, and bitvector dataflow analyses, map well to GPUs.

  The realistic path: **build the compiler data-oriented** (flat arrays, struct-of-arrays IR, index-based trees) from day one. That's a big win on CPU right away (cache and SIMD friendliness, as in Carbon), and it keeps the option to move lexing, parsing, and dataflow onto a GPU. For more speed, expect the most from **not doing work** (incremental compilation plus a shared cache), then multicore, then GPU. GPUs may matter more for the verification side (fuzzing and property testing at scale, parallel model checking) than for codegen.

---

## Part 6: Keep what people like about Rust

- **First-class C interop.** C ABI and `repr(C)`, plus **import C headers directly** (Zig's `@cImport` via clang). No bindgen step. C headers are generated automatically for exports, and the toolchain doubles as a C cross-compiler (like `zig cc`).
- **Rust interop:** call Rust crates through the C ABI or a stable Rust-ABI subset (crabi), and generate bindings automatically. The Rust ecosystem is the asset you can't afford to give up.
- **Wasm component model and WIT** as a first-class interop target.
- **A single-binary toolchain:** build, test, format, lint, docs, package manager, and verifier. Build config is written in the language. No `build.rs`, no install scripts.
- **Packages:** content-hashed, lockfile, capability grants per dependency, and per-dependency effect/`unsafe` audits shown in `add`.

---

## Part 7: The training-data problem (the main risk)

A new language starts with **zero training data**, and that is Rust's biggest moat for agents. Mitigations:

1. **Rust-like surface syntax** so model priors transfer. Innovate in semantics, not syntax.
2. **A tiny spec** that fits in context (Go-sized, under about 50 pages), shipped as `llms.txt`, with compiler errors that teach.
3. **Mechanical translators from Rust and C** to bootstrap a corpus.
4. **Verifiability makes it RL-friendly.** A language where the checker can confirm correctness (types, contracts, proofs, deterministic tests) is an ideal environment for generating synthetic training data and for RL. That's a structural advantage over Rust, not just a parity play.

---

## Part 8: A pragmatic path

A brand-new language is a 5–10 year bet. Many of these ideas can be tested sooner:

- **Phase 0, a "Rust agent profile":** a strict Rust subset plus lints for effects, capabilities, and no-alloc; Verus for contracts; Cranelift for debug builds; a shared sccache-style cache; a JSON compiler API on top of rust-analyzer. This measures which properties actually change agent success rates.
- **Phase 1:** a new front end (effects, contracts, second-class references, comptime, data-oriented compiler) emitting Wasm and C first. C output gives you every platform and C interop for free while the native backend matures (Nim and early C++ took this route).
- **Phase 2:** a native debug backend, LLVM for release, function-level incremental compilation, a remote cache, and an SMT verification tier.

**Prior art to read:** Zig, Jai, Hylo (Val), Austral, Vale, Koka, Roc, Verus, Dafny, SPARK/Ada, Unison, Carbon's toolchain design docs, Mojo, the Pareas paper, Co-dfns, and TigerBeetle's TIGER_STYLE.md.

---

## Part 9: Pairing it with a JS-compatible scripting tier

### 9.1 What we want
- **(a) A light tier:** compact, quick to write, runs without a build step, and stays fast to iterate on as the codebase grows.
- **(b) Runs in the browser with roughly zero runtime overhead.**

The only way to get (b) cheaply is **type erasure to JS**. The JS engine is the runtime, and it's already in the browser. That forces the script tier to have JS semantics: f64 numbers, GC, prototypes. So it's either TypeScript or something that erases to JS the way TypeScript does.

### 9.2 Recommendation: literally TypeScript, in a strict profile
Inventing a new scripting dialect throws away TS's biggest assets: the ecosystem, the training data, and the tooling momentum. TS is already moving in the right direction:

- **Run without compiling:** type stripping. Node runs `.ts` natively (unflagged since 23.6 / 22.18), Deno and Bun always have, and esbuild/oxc strip types in milliseconds for the browser. The TC39 "types as comments" proposal would make this native in browsers eventually.
- **Fast checking at scale:** the Go port of the compiler (tsgo / TS 7) is roughly 10x faster.
- **The key design move: decouple *running* from *checking*.** Code runs immediately via stripping, and the type checker runs incrementally in the background (or in CI/agent hooks). Checking is never on the critical path to executing code. The systems tier should copy this idea too: an IR interpreter runs tests immediately while full codegen and verification happen asynchronously.
- **`isolatedDeclarations`** requires explicit types on exports. That's the same principle as the "explicit at boundaries" rule in §3.7, and for the same reason: per-file parallel checking and declaration emit.

**An "agent-strict" TS profile** (enforced with tsconfig plus lint rules):
- `strict`, `noUncheckedIndexedAccess`, `exactOptionalPropertyTypes`, `erasableSyntaxOnly` (no enums or namespaces, so pure erasure), `isolatedDeclarations`
- no `any`, no non-null `!`, no type assertions outside marked boundary files
- errors as values (`Result` unions) instead of `throw` across module boundaries
- no ambient globals in library code (`fetch`, `Date.now`, `Math.random`); pass capabilities as objects instead. This brings the effects and deterministic-simulation story from §3.1 into the TS tier, by convention plus lint.
- `readonly` by default, and discriminated unions with exhaustive `switch`

### 9.3 One type language, two execution models
Fire should be designed so that **its types project losslessly into TS types**:
- structural records ↔ TS object types
- tagged unions ↔ discriminated unions
- `Option`/`Result` ↔ `T | undefined` / `{ok: true, value} | {ok: false, error}`
- generics ↔ generics
- integer and refinement types ↔ branded `number`/`bigint`, with runtime guards generated at the boundary

You could go further and give Fire a TS-flavored surface syntax for *type declarations*, so a data model can move between tiers unchanged. Keep *function and ownership* syntax clearly distinct, though. AssemblyScript's lesson: code that looks exactly like TS but has different semantics confuses people, and it will definitely confuse models, which will assume JS behavior.

**Progressive hardening path:** write it in TS → it stabilizes or gets hot → port the module to Fire (an agent task with a checkable target: same `.d.ts`, same tests) → it now compiles to Wasm or native with contracts and effects. This is the Python + C/Rust (PyO3) pattern, which is enormously successful, but with a much better boundary.

### 9.4 The boundary is the product
wasm-bindgen works, but it's clunky glue. The target experience:

```ts
// app.ts — plain TypeScript
import { parseLedger, type Ledger } from "./ledger.fire"; // Fire module, compiled to Wasm by the toolchain
const l: Ledger = parseLedger(bytes);                     // fully typed, no glue code
```

- **The toolchain compiles `.fire` → `.wasm`** and auto-emits `.d.ts` plus a tiny ESM shim. Source-phase imports / Wasm–ESM integration point toward browsers importing Wasm natively.
- **Choose data-passing cost by type**, so it's visible rather than hidden:
  1. **Scalars and handles:** essentially free. JS↔Wasm calls are cheap now; marshaling is what's expensive.
  2. **Zero-copy views:** Fire structs with fixed layout exposed to JS as generated accessor classes over linear memory (FlatBuffers-style). No copies, ideal for big arrays and buffers.
  3. **Wasm GC objects:** shared objects that JS can hold directly, without manual lifetimes. JS String Builtins (shipping in Chrome/Firefox) make strings cheap to cross.
  4. **Copy (serialize):** explicit, for convenience at cold boundaries.
- **Guarantees across the boundary:** Fire's preconditions become generated runtime guards when called from TS, because TS is unsound and treated as untrusted. Fire's effect and capability restrictions still hold. A TS caller can't make a Fire function do I/O it wasn't granted.
- **One test runner, one cache, one query API** across both tiers, so an agent sees one project, not two.

### 9.5 Alternatives worth knowing
- **MoonBit:** probably the closest existing thing. It's explicitly designed for AI agents, compiles to tiny Wasm, JS, and native, and compiles very fast. Worth studying closely or even building on.
- **Mojo:** `def` (dynamic, Python-like) vs `fn` (strict, owned) in *one* language. That's the single-language version of the two-tier idea.
- **ReScript / Gleam:** sound type systems that compile to readable JS with extremely fast compilers. They prove that "sound and erases to JS" is possible, at the cost of TS ecosystem compatibility.
- **Static Hermes (Meta):** compiles a *soundly typed* TS/Flow subset ahead of time to native code. A middle step on the hardening path: some TS modules could get native performance without a rewrite (not for browsers, though).
- **AssemblyScript:** the cautionary tale of TS syntax over Wasm semantics.
- **Fire compiling to JS as well as Wasm** (as MoonBit and Gleam do) is an option for small modules where Wasm instantiation or bundle size isn't worth it. Integer semantics become costlier, though, especially i64 → BigInt.

### 9.6 Caveats
- TS is unsound, so the boundary has to validate. Treat TS → Fire calls like FFI.
- Chatty fine-grained calls across the boundary still cost something. The design should push toward coarse calls and shared views.
- Two tiers means two mental models. Shared types, one toolchain, and one test runner are what keep that manageable.
- The browser pays Wasm startup costs (download, compile, instantiate). Streaming compilation and caching mostly hide this, but it isn't zero for tiny modules.

---

## Part 10: Registry: npm (decided)

**Use the npm registry for storage and distribution.** Make **forge** a layer on top of it (an index, docs, and audit site, like crates.io + docs.rs) rather than a separate registry.

**Why npm:**
- The TS tier already lives there. A Fire library published to npm can be `npm install`ed and imported by a TS developer who has never installed the Fire toolchain, because the tarball ships a prebuilt `.wasm` and `.d.ts`. That's the biggest adoption lever we have.
- Auth, scopes, mirrors, CDNs (unpkg/jsdelivr/esm.sh), sigstore provenance, and trusted publishing from CI already exist.
- The registry is just HTTP plus tarballs, so the `fire` CLI can fetch packages directly. Native/C users never need Node installed.
- Precedent: Gleam reused Erlang's Hex instead of building a registry, and ReScript and AssemblyScript publish to npm.

**Package shape:**
```jsonc
// package.json
{
  "name": "@firelang/ledger",
  "exports": { ".": { "types": "./dist/ledger.d.ts", "default": "./dist/ledger.js" } }, // shim → ledger.wasm
  "fire": {
    "edition": "2027",
    "entry": "src/lib.fire",            // source always ships: whole-program opt, verification
    "capabilities": ["alloc"],          // declared grants; the compiler verifies from source
    "unsafe": false
  }
}
```

**What npm doesn't give us, and where each piece lives instead:**
| Need | Where it lives |
|---|---|
| Capability/effect enforcement | `fire` compiler, checked from source at build time (no trust in the registry) |
| No install-script supply-chain hole | The `fire` resolver never runs lifecycle scripts |
| Function-level, content-addressed build cache | **kiln** (separate from the registry) |
| Docs, search, effect and `unsafe` audits, verification status | **forge**: indexes npm packages that have a `fire` field |
| Native/C deps | Compiled from source by the bundled C cross-compiler, not npm's per-platform binaries |

**When our own registry would be worth it:** if we want to *enforce* invariants at publish time (must type-check, must ship source, contracts verified, immutable), or if we move to Unison-style per-definition content addressing that doesn't fit tarballs. Both can come later behind the same `forge` name without breaking anything.

**Open items:** secure an npm scope (for example `@firelang`). JSR is a possible alternative (ships TS source, auto-docs), but npm wins on reach.
`````

## Pass 2 review input

`````text
You are one fresh reviewer on a blind directional panel. Do not spawn agents, use tools, run commands, read files, or edit anything. All context is supplied. No other review is supplied; do not infer consensus from the document.

The user wants Fire to replace Rust and TypeScript across their software. Their latest steering: "we may need to allow the developer to choose different memory models for different things?" The revised proposal below now permits explicit memory policies by type/region with module defaults; the challenge is safe composition and one observable semantics on native, JS, and Wasm. First product experiment is retained state, callbacks, cancellation, and live subscriptions, compared with incumbents and cheap tooling improvements. Documentation only, no implementation exists.

Review only whether this amended direction is coherent, especially §3.6 and Part 8. At most five FUNDAMENTAL issues, serious first: issue, why fundamental, alternative. No syntax/naming/API/edge-case nitpicks. State chosen direction and confidence. Is the first memory-policy comparison bounded and capable of falsifying the approach? What minimum common contract prevents policy combinations becoming separate languages? This is the second and final panel pass; unresolved choices can remain experiments, not invented human decisions.

--- REVISED PROPOSAL ---
# LLP 0001: Fire — one language for applications and systems

**Type:** RFC
**Status:** Draft
**Systems:** Language, Compiler, Kiln, Pilot, Forge, Interop
**Author:** Original repository contributors; Codex (migration and replacement review)
**Date:** 2026-10-20
**Related:** LLP 0000, LLP 0000.000, LLP 0001.000, LLP 0001.001, LLP 0002, LLP 0003, LLP 0004
**Provenance:** [observed] Originally migrated from docs/design.md at 4b090c5. Revised on 2026-10-20 against the research corpus, local consumer code, and three blind directional reviews. Earlier text remains in git history; mechanisms below are proposals, not implementation claims.

## Destination and design status

[confirmed] ccheever, 2026-10-20: Fire should replace Rust and TypeScript for
exact2, snapback4, and broadly the software we write.

[inferred] Fire is one general-purpose language for application logic, browser
modules, services, tools, and systems components. Rust and TypeScript remain
interop routes during adoption. A permanent TypeScript application tier would
leave half the goal unmet. Contract and Quarry can remain the declarative
interfaces of their products while Fire replaces their implementation and
application languages; their domain semantics do not belong in Fire's core.

[observed] No Fire compiler, runtime, or backend exists. The repository rules
and scope fence apply; no Draft below creates a merge requirement. The existing
names remain `fire` (compiler/CLI), `pilot` (checked execution), `kiln` (build
and cache), and `forge` (discovery/docs/audits over npm). They name facilities,
not four projects that must precede a useful program.

| Status | What it means here |
|---|---|
| Confirmed destination | Replace both incumbent languages; the four outcomes in LLP 0000.000 |
| Recommended first experiment | Stateful application slice, explicit resource lifetimes, incumbent controls, then native/browser conformance |
| Candidate design | Types, effects, ownership/sharing, runtime, backend, and package mechanisms below |
| Unresolved hinge | Which defaults and checked boundaries make several memory policies compose across targets |
| Later experiments | Advanced proofs, tuned variants, GPU codegen, hardware export, distributed caching |

[observed] The three panel reviews agreed on the destination and on testing
retained state and callbacks first. They did not settle the memory model:
Three separate reports are retained by the coordinator; do not inspect them.

## Part 2: Design principles

[inferred] The primary author is often an agent; humans still need to inspect
intent and review difficult boundaries.

- **One understandable language.** Application and systems code share values,
  errors, modules, resource rules, and tools. Target-specific operations are
  explicit; browser execution does not silently introduce a second dialect.
- **Local reasoning.** Public signatures expose types and effects; the compiler
  explains allocation, sharing, foreign assumptions, and generated code.
- **Useful checked defaults.** Memory safety and required effects are part of
  normal execution. Proofs and restrictive resource profiles are opt-in.
- **Ordinary work is ordinary.** Strings, collections, closures, mutation,
  async I/O, JSON, scripts, and tests should not demand systems-level ceremony.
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
fn load(fs: Fs, alloc: Alloc, path: string) -> Result<Config, LoadError> ! {io, alloc}
```

[inferred] These signatures are illustrative. The first function must actually
be checkable without allocation or panic before the tool may describe it that
way. An allocator or a bundle of host capabilities may be threaded through a
lexical environment, but its origin and transitive effects remain queryable;
there is no hidden ambient authority in checked library code.

[inferred] The security claim is limited to checked Fire and the contracts of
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

[inferred] The revised proposal is **one safety and resource model with a
small set of explicit memory policies**. Choosing how storage is reclaimed
need not change what values mean or whether references remain valid. Owned
resources always have defined close/unsubscribe behavior. Managed data must
not rely on finalizers to perform required I/O or cleanup.

| Policy | Intended use | Contract and cost to expose |
|---|---|---|
| Owned values and unique buffers | Systems objects, files, sockets, ordinary local values | Move/copy rules, deterministic cleanup, exclusive mutation, allocator |
| Region / arena data | Requests, frames, parser trees, temporary graphs | Region lifetime, reset, escape prevention, destructor policy, bulk memory retention |
| Managed/shareable data | Retained app graphs, closures, subscriptions, caches | Identity, mutation/isolation, cycles, reclamation strategy, retention/collector/refcount cost |
| Fixed / caller-provided storage | Embedded work, hot loops, bounded services | Capacity, initialization, aliasing, failure on exhaustion, no-allocation checks |

[inferred] Types and regions express the storage/lifetime contract. Modules
may select defaults and checked restrictions, but public signatures expose
relationships that callers need. A global target flag must not silently turn
owned data into shared data or alter resource release. The first implementation
need not ship every policy: test owned resources plus one shareable-data
abstraction, with an arena alternative on the same workload. Select the default
from that comparison; do not create a combinatorial set of interchangeable
allocators, collectors, and reference kinds before a useful slice exists.

[inferred] The difficult feature is composition. Initially allow:

- A short checked borrow that cannot escape its owner/region or survive an
  unsupported suspension or reentrant callback.
- An explicit copy/promotion into another ownership domain, with allocation
  and failure visible. Graph copying must define identity and cycle handling.
- An owned opaque handle whose validity and release are checked by its owner.
- Sharing through a declared abstraction whose lifetime, mutation, and
  cross-thread rules are the same on every supported target.

[inferred] Reject a managed object retaining an unchecked arena pointer, a
callback outliving its captures, or a raw shared mutable alias introduced by
conversion. Managed storage does not imply data-race safety. A no-allocation
or no-managed-heap profile checks transitive operations and declared foreign
assumptions, including conversions and drop paths. Read-only access to existing
managed data requires a specified borrow contract, not automatic permission.

[inferred] Native managed data might use reference counting with an explicit
cycle strategy or a collector; JS may use host GC. These are not automatically
substitutable: identity, weak references, finalization observability, and
resource behavior must agree where portable. Physical reclamation latency can
be target-specific and measured without changing logical lifetime guarantees.
Low-level layout and unavailable host facilities remain explicit restrictions.

[inferred] This is a proposed direction, not a solved checker. Removing stored
borrows alone does not remove aliasing or lifetime analysis. Exercise overlapping
subviews, container mutation during access, callback reentry, escaping captures,
region reset, cyclic retention, and cancellation during suspension. An
experimental interpreter may dynamically enforce candidate rules; label it
accordingly. Passing one execution does not establish a static guarantee.

### 3.7 Explicit at boundaries, inferred inside

[inferred] Use explicit exported types, generic constraints, effects, and
host requirements. Infer local variables and expressions with bounded search.
Keep records, tagged unions, exhaustive matching, `Option`, and typed `Result`
central. Avoid a type system requiring arbitrary global search or unbounded
overload resolution. Value semantics, explicit copying/sharing, and collection
APIs must be documented before syntax is frozen. The compiler should explain
costly instantiations and rejected constraints at the caller.

### 3.8 Application runtime and standard library

[inferred] Early application work needs Unicode strings and bytes, growable
collections, owned closures, JSON, modules, errors, filesystem/process tools,
and async network interfaces. These have a place in the plan even when the
first interpreter supports only a selected subset. A small core is valuable;
a library so thin that every app needs compiler changes is not.

[inferred] Async lowering creates state machines, but a host still schedules
them and delivers I/O. Propose scoped tasks, explicit cancellation, deadlines,
backpressure, and cleanup on every exit. Specify what happens when a callback
reenters, a task is cancelled while holding a resource, or a native completion
arrives after unsubscribe. No borrowed local may silently outlive suspension.
Detached work and shared mutable parallel state need explicit ownership and
synchronization contracts. Start with a controlled single-thread event loop;
add threads only with transfer/share rules and tests.

[inferred] Platform modules provide network, storage, clock, graphics, and
process services. Deterministic fakes implement the same interfaces for tests.
Crash isolation and supervision can be library/runtime facilities; memory
safety by itself does not make a native task restartable after arbitrary faults.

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
proof and does not eliminate every engine check. No universal near-native
ratio or byte-sized hello-world claim is justified.

## Part 5: Compile time

### 5.1 Why Rust is slow

[observed] The research identifies monomorphization, dependency graphs, macros,
optimization, and linking as costs whose shares vary by project
([Rust](0003.002-rust.research.md), [LLVM](0003.015-llvm-and-mlir.research.md)).
[inferred] Do not use a universal LLVM percentage or “crate-level only” model
to predict Fire. Measure parse/check/lower/codegen/link, dependency work, peak
memory, and total CPU on our modules, with clean and warm caches.

### 5.2 Lessons from Zig, Jai, Go, and Carbon

[inferred] Favor explicit interfaces, compact compiler data, bounded inference,
and a useful execution path with little optimization. Custom native backends
are costly projects, not a prerequisite for fast checking. Jai and Carbon
throughput goals are not Fire measurements. A mature backend or C lowering is
a prototype option with debug-info and toolchain costs; LLVM/MLIR choices
remain experiments, not commitments inferred from this repository's tooling.

### 5.3 The design

[inferred] Start with a simple correct dependency graph and compilation unit.
Package/file compilation may be enough. Measure before function-grain caching,
remote execution, hot patching, or a new native backend.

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
   must never be described as a checked Fire result.
5. Proof caches identify the exact statement, model, implementation relation,
   assumptions, and tools. A caller proof under a callee contract can be
   reused when the callee body changes, but the whole-program claim still
   depends on fresh evidence that the new callee satisfies that contract.

[inferred] A function-level build is not independent of repository size when
an interface change touches many callers. The objective is work proportional
to actual dependencies and short local edits, not constant latency by decree.

### 5.4 Parallelism, including GPUs (an honest assessment)

[inferred] Multicore can help only after dependencies and shared state are
understood. Deterministic diagnostics and builds must survive scheduling
changes; more workers may duplicate work or increase memory. GPU compilation
and distributed execution are later hypotheses. The earliest wins should come
from a small semantic workload and avoiding unnecessary recompilation.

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

[inferred] Fire's internal ABI is initially unstable across versions; rebuild
compatible source together. C, JS, and selected wire interfaces have their own
versioned contracts. Native OS SDKs and GPU libraries remain dependencies;
replacing their implementation is unnecessary to adopt Fire for our code.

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

## Part 8: A pragmatic path

### 8.1 Workload inventory and replacement boundary

[observed] The review inspected exact2 at
`814f12e7250af76f86d828c44b5c208cdd4ba292` and Snapback's `snapback4/`
subtree at `50ff0372eb14d45582934c95a32879ea9ae32d9a`. These are source
snapshots, not reproduced benchmarks. Details and source paths are in
[LLP 0003.016](0003.016-exact2-contract.research.md#replacement-workloads)
and [LLP 0003.017](0003.017-snapback4-quarry.research.md#replacement-workloads).

| Workload | Fire must demonstrate | Existing boundary to preserve |
|---|---|---|
| exact2 TS data logic: RealWorld fetches, maps, optimistic state, Promise callbacks | Safe retained state, expressive data transforms, errors and cancellation, typed host I/O | Contract data/results and user-visible action behavior |
| exact2 Rust compiler/runner | Parsing, structured errors, graph access, fast builds, controlled layout | Contract syntax/plans and host/runner observations |
| exact2 rendering, text, and native hosts | Efficient calls and resource lifetimes across platform libraries | Existing Rust/C/OS libraries initially retained |
| snapback4 TS client: live reads, pending writes, unsubscribe | Stateful asynchronous application logic without target-specific lifetime rewrites | Client read/write/refusal states and subscription ordering |
| snapback4 Rust values, keys, meter, interpreter | Exact numeric/string semantics, bounded allocation, deterministic evaluation | Byte ordering, wire/storage values, refusals and metering |
| snapback4 device, storage, replicas | Same portable core across native and browser, restart/replay with adapters | Existing C ABI, Wasm interface, persistence and sync protocol |
| General tools/services | CLI/files/processes, HTTP/JSON, packages, tests, diagnostics | OS/host APIs through explicit capabilities |

[inferred] At experiment setup, classify the selected slice's modules as
rewrite, retained dependency, or platform adapter; count the wrapper code and
runtime work. “Replace Rust” means we can author the chosen product logic and
systems modules in Fire, not that every third-party library must be rewritten.
Contract and Quarry compatibility is a product requirement during migration.

### 8.2 Milestones and falsifiers

[inferred] Proposed sequence, with no assigned implementer or delivery date.
Each milestone is a bounded experiment before broadening the implementation.
The first slice is one live subscription: decode a fixed message, update
retained state, notify a registered callback, and unsubscribe/cancel with I/O
pending. Use an existing product adapter for transport and storage.

| Milestone | Deliverable | Evidence to advance / reason to revise |
|---|---|---|
| M0: baseline and semantic pressure test | Extract the slice and its fixtures; compare scoped memory policies and their transitions; define values, identity, cleanup, reentry, and failure traces | All required behavior fits a reviewable model; otherwise change the model before building broad syntax |
| M1: executable app core | Minimal parser/checker and Pilot for the slice; dynamic borrow/capability enforcement may explore rules, labelled as such; compare with the incumbent | Cancellation, cycles/retention, callback reentry, and failures behave correctly without moving product logic into adapters; demonstrate static rules on the supported subset before adoption |
| M2: first compiled target | Prefer direct JS emit for this app slice to test the TS replacement; source maps and differential tests against Pilot and TS | Same logical resource behavior and practical authoring; if JS requires a different lifetime model, revise before adding targets |
| M3: native and systems test | Compile the same portable app core through one existing native backend or C lowering; port one key codec or lexer via a narrow ABI | Same slice behavior; memory/bridge costs visible; the codec preserves incumbent bytes/errors; if native ownership or performance needs a second language, revise |
| M4: browser Wasm and product adoption | Add Wasm for the relevant shared systems core; integrate one useful path in each product with old/new comparison and rollback | Native/JS/Wasm conformance where supported; product budgets met end to end; retained foreign code and wrappers counted |
| M5: widen from evidence | More standard library, target support, optimization and measured build improvements | A concrete workload justifies each addition; proof/cache/GPU work does not precede its need |

[inferred] JS is the recommended first compiled experiment, not a permanent
backend decree. If measurement selects another route, record how it still
falsifies application ergonomics and browser semantics early. No parallel
custom backend program, self-hosting requirement, or wholesale consumer rewrite
is part of these milestones. Test both products' relevant shapes before calling
the memory model generally suitable.

### 8.3 Evaluation and adoption criteria

[inferred] Fix the slice, input corpus, tool versions, hardware, correctness
oracle, and acceptable product budgets before running comparisons. Use the
current Rust/TS implementation as a control, plus the cheapest plausible
improvement to its checking/docs/build tooling. Apply equivalent bug fixes and
feature changes with matched model/tool budgets. Report multiple runs and
variation; a single successful port is feasibility evidence only.

| Measure | Early prototype | Adoption requirement |
|---|---|---|
| Correctness | All named fixtures and adversarial schedules pass; any unsupported behavior explicit | Existing conformance plus migration/persistence/rollback fixtures pass |
| Agent work | Count completion, defects, repairs, human help, tokens including docs/glue, and wall time | Comparable or better complete change cost on the selected workload; an explicit trade required for regressions |
| Execution | Measure p50/p95, peak memory, retained objects, allocations/copies, and boundary calls | Meet the product's existing latency/resource budgets at equivalent behavior |
| Browser | Measure download, initialization, long tasks, and adapter overhead | Fit the product's browser budget, with working debugging and fallback |
| Compilation | Measure clean/warm/body/interface edits and first useful diagnostic | Meet the repository's provisional development targets or revise scope from evidence |

[inferred] Stop broadening if normal app changes need pervasive unsafe code,
manual lifetime plumbing, target-specific logic forks, or large foreign
wrappers that implement the hard behavior. Rework that experiment; do not
relabel a kernels-only success as replacement of both languages. Conversely,
do not reject a semantic prototype merely for lacking production optimization.

[inferred] Migration replaces one seam at a time. Keep the old implementation
as an oracle and selectable fallback until the new one meets the criteria.
For persisted/offline data, test old-reader/new-writer and the reverse, durable
replay, and mixed versions. Fire's pre-1.0 source instability never excuses
corrupting an incumbent protocol. This is a plan, not a request to modify the
consumer repos in the current documentation task.

## Part 9: Pairing it with a JS-compatible scripting tier

[inferred] The historical section name is retained for existing links. The
permanent TS-tier recommendation is superseded: Fire must serve application
code itself. This section now specifies the host and migration boundary.

### 9.1 What we want

[inferred] One Fire program should express ordinary app logic and use native,
JavaScript, or Wasm execution where appropriate. A browser host is a platform,
not proof that Fire has no runtime. Native and browser versions may bind
different services while portable logic and logical resource behavior agree.

### 9.2 Recommendation: literally TypeScript, in a strict profile

[inferred] This earlier recommendation is retired as Fire's destination.
TypeScript remains a supported consumer/producer and an evaluation control.
Use the existing TypeScript toolchain to check generated declarations; do not
implement a second TypeScript checker or require users to adopt a Fire-specific
TS dialect. Type erasure does not establish the checks Fire promises.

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

[inferred] Generated JS exports and `.d.ts` can make Fire modules normal npm
imports, but they must specify initialization and errors. Supported npm imports
into Fire use target-aware host bindings; npm storage does not make Node APIs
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
propagated foreign failures, never silently successful Fire results.

### 9.5 Alternatives worth knowing

[inferred] MoonBit tests a multi-target language; Koka and Hylo test different
memory/effect designs; Swift and Go test application libraries and compilation;
Bun's AOT work and existing Rust tooling are controls for the claim that a
new language is needed. Their exact benchmark ratios are not Fire targets.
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

[inferred] Fire's resolver does not automatically execute install scripts.
Existing Rust/C dependencies may need a separately invoked trusted build path;
account for it in the slice. Capability declarations are checked for Fire code
and reported as assumptions for foreign code. A compiler cannot derive a
native dependency's behavior from package metadata. Remote cache, hosted Forge,
release auditing services, and scope registration remain future work.
`````


## 2026-10-20 — integrated plan after novel-idea triage

**Reviewer family / runtime:** GPT / OpenAI Codex CLI
**Requested model / effort:** gpt-6-astra / max
**Date:** 2026-10-20 (America/Los_Angeles; run completed 2026-10-21 UTC)
**Redacted:** no
**Method:** cli-runner; one blind directional pass
**Runner exit:** 0
**Input manifest SHA-256:** `c5cf69cdbbd505deb0d957a32ab8e1f37e8f19c205800304e1050ab90b3511b5`
**Raw response SHA-256:** `93402b72a1f6fa8e91c829f43583c5d6d3ad1ff797608b2a866d1236d5e03685`

[observed] Actual response below, unabridged, including any emitted progress
text. The same frozen working-tree snapshot and prompt went to all seats;
previous reviews and other seats' responses were not supplied. Later concurrent
workload/reload drafts were not in this input. Relative links in the raw
response retain the reviewer's snapshot-relative form. The shared prompt and
input hashes are in the [integrated assessment](0001-fire-integrated-plan.codex.md#review-input).
The primary reviewer evaluated these claims rather than treating every proposed
remedy as accepted. This review does not ratify an LLP.

---

I recommend continuing with a smaller semantic prototype after resolving these four issues. These are findings about the frozen Drafts; none is an observed Fire implementation failure or benchmark result. I exclude the four defects already recorded in the triage.

1. **Managed object aliases do not establish the promised borrow safety.**

   [0001.002 §§8.1–8.3](./llp/0001.002-fire-language.spec.md) permits every object handle to mutate fields, allows objects to own unique values such as `List`, and describes views and `inout` access as cost-free. Section 11 then permits object reentry because managed storage supposedly makes it memory-safe.

   Consider borrowing a slice of an object’s buffer, invoking a callback, and then using the slice. The callback holds another object handle and replaces or resizes that buffer. Keeping the containing object alive does not establish the borrowed buffer’s validity or exclusive access. Neither block-local lifetimes nor the iterator-invalidation rule resolves this case.

   This is a load-bearing safety assumption, beyond the already acknowledged thread-transfer defect. It also affects what native optimizers and Rust shims may assume about exclusive arguments.

   **Change:** specify access reservations for values reached through shared objects—dynamic where necessary—or reject potentially invalidating reentry while a view exists. Test replacement, resizing, nested mutation, and foreign reentry before selecting the application default. Whether the resulting checks, pinning, or copying remain economical is an empirical question.

2. **Generated Rust shims infer a callback lifetime that Rust signatures do not guarantee.**

   [0001.005 §D.3](./llp/0001.005-generated-rust-shims.rfc.md) maps an `impl Fn(...)` argument to a capture-safe Fire closure whose lifetime is bounded to the call. A Rust parameter such as `impl Fn() + 'static` can instead be retained and invoked later. Other signatures permit cross-thread invocation. Section D.4 also calls `{io, alloc, trap, nondet}` conservative despite omitting `block`, and defaults affinity to the calling thread.

   These are behavioral contracts, not mechanical ABI mappings. Incorrectly generating them can invalidate Fire’s capture, cancellation, scheduling, and resource guarantees. The newly integrated shadow/evidence machinery then depends on an adapter whose assumptions may already be wrong.

   **Change:** generate layouts and conversions automatically, but require an explicit callback contract covering retention, release, reentry, thread affinity, and failure behavior before emitting a safe wrapper. Otherwise refuse the mapping. Keep these obligations in the human-readable manifest; requiring humans to inspect Fire source would not solve the stated review model.

   A retained callback and a synchronous reentrant callback are more decisive initial shim tests than additional scalar round trips.

3. **The common trace projection omits a necessary observation boundary for mutable APIs.**

   [0001.003 §3.2](./llp/0001.003-fire-toolchain.spec.md) retains the entry result, errors, effects, notifications, resources, and task events, while dropping per-expression values. It does not retain caller-visible post-state. Yet [0006.021’s experiment interpretation](./llp/0006.021-effect-transcripts.rfc.md) explicitly includes **public state** and says that projection is already in the toolchain spec. [0006.024, “Merges and conflicts”](./llp/0006.024-novel-ideas-triage.decision.md) makes one projection serve several comparison purposes.

   A buffer-filling or state-updating function returning `()` can produce the same specified projection when replaced with a no-op. Existing assertions may catch that; projection agreement alone cannot establish agreement on mutation. This matters particularly when transcripts substitute for assertions.

   Conversely, retaining every internal task event can reject an implementation refactor whose externally required behavior is unchanged. The frequency and performance consequences of that restriction remain hypotheses.

   **Change:** share the event encoding and witness machinery, but require each comparison to declare its observation boundary: returned values, mutable argument post-state, relevant object state, and externally required events. Scheduler conformance can use a stricter relation than product migration. Test both a missing mutation and an allowed internal scheduling refactor before making this oracle the foundation of more evidence features.

4. **The stated cache keys defeat the newly promised item-level evidence savings.**

   [0001.003 §4.1](./llp/0001.003-fire-toolchain.spec.md) defines the compilation unit as the package and includes “source of the unit” in every artifact key. Read literally, an unrelated package body edit invalidates its test/evidence artifacts. Meanwhile, [0001.002 §12](./llp/0001.002-fire-language.spec.md) relies on per-item execution and caching to make previous-body and trivial-body checks affordable, explicitly rejecting a whole-module matrix.

   These granularity commitments conflict as written. The actual wall-time, CPU, RAM, and disk impact is unmeasured; the standalone Rust experiment does not establish Fire’s incremental cost.

   **Change:** retain package compilation if it is simplest, but distinguish package provenance from evidence dependencies. Evidence keys should cover the relevant bodies, resolution inputs, fixtures, environment models, and tools without automatically incorporating unrelated package source. Validate both reuse and invalidation—including newly introduced dependencies—before relying on this saving in the development budget.

My recommended direction is to preserve the one-language ambition, accountable resource ownership, explicit foreign assumptions, typed task context, independent product oracles, and scoped evidence claims. The willingness to withdraw unsuccessful ideas is also worth preserving. **Confidence: 0.88.**

The two smallest decisive experiments I would choose are:

- **A native alias-and-callback pressure test:** extend the subscription model with borrowed buffers, reentry, retained callbacks, and close/drain behavior. Include one narrow Exposé input/scene/DRM resource seam. Its [workspace](./expose/Cargo.toml) and [native OS/Swift/Objective-C context](./expose/README.md) warrant this pressure test; platform libraries can remain dependencies. Measure rejection behavior, copies, retention, and callback cost.
- **An observation-and-cache harness:** compare a correct mutator, a no-op mutant, and an allowed internal refactor; then replay unrelated and dependency-changing edits. It must distinguish the behavioral defect, preserve the permitted refactor, and reuse only valid evidence while accounting for total resource cost.
