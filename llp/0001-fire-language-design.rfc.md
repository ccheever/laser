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
