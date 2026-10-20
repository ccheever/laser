# LLP 0003: What Fire can learn from other languages and toolchains

**Type:** Research
**Status:** Draft
**Systems:** Language, Compiler, Kiln, Pilot, Forge, Interop
**Author:** ccheever / Claude Fable 5.1 (research draft)
**Date:** 2026-10-20
**Related:** LLP 0000, LLP 0000.000, LLP 0001, LLP 0002

## Summary

[observed] ccheever asked on 2026-10-20 for a set of research documents on
what Fire can learn from existing languages and toolchain efforts: what each
set out to do, what worked, what did not, and which lessons bear on Fire's four
goals in [LLP 0000.000](0000.000-fire-goals.principles.md) and the design ideas
in [LLP 0001](0001-fire-language-design.rfc.md).

[inferred] This document is the parent. Each sub-LLP below covers one effort.
The cross-cutting lessons section at the end is a synthesis and stays
[inferred] until a human ratifies it. Nothing here allocates implementation
work; Fire remains in the design phase.

## Sub-LLPs

| Number | Subject | File |
|---|---|---|
| 0003.000 | Void Zero's Rust port of the TypeScript compiler | [0003.000](0003.000-void-zero-rust-typescript-port.research.md) |
| 0003.001 | Bun and ahead-of-time TypeScript | [0003.001](0003.001-bun-and-aot-typescript.research.md) |
| 0003.002 | Rust | [0003.002](0003.002-rust.research.md) |
| 0003.003 | Zig | [0003.003](0003.003-zig.research.md) |
| 0003.004 | Go | [0003.004](0003.004-go.research.md) |
| 0003.005 | Jai | [0003.005](0003.005-jai.research.md) |
| 0003.006 | MoonBit | [0003.006](0003.006-moonbit.research.md) |
| 0003.007 | Odin | [0003.007](0003.007-odin.research.md) |
| 0003.008 | C++ | [0003.008](0003.008-cpp.research.md) |
| 0003.009 | D | [0003.009](0003.009-d.research.md) |
| 0003.010 | Vercel's agent-first language experiments | [0003.010](0003.010-vercel-agent-first-language.research.md) |
| 0003.011 | TigerBeetle and Tiger Style | [0003.011](0003.011-tigerbeetle-tiger-style.research.md) |
| 0003.012 | Harmonic's Aristotle (Lean-checked AI prover) | [0003.012](0003.012-harmonic-aristotle.research.md) |
| 0003.013 | Mojo | [0003.013](0003.013-mojo.research.md) |
| 0003.014 | Swift | [0003.014](0003.014-swift.research.md) |
| 0003.015 | LLVM and MLIR | [0003.015](0003.015-llvm-and-mlir.research.md) |
| 0003.016 | Contract (exact2) | [0003.016](0003.016-exact2-contract.research.md) |
| 0003.017 | Quarry (Snapback4) | [0003.017](0003.017-snapback4-quarry.research.md) |
| 0003.018 | Erlang, BEAM, and Elixir | [0003.018](0003.018-erlang-beam-elixir.research.md) |
| 0003.019 | Verification and effect languages: Verus, Dafny, SPARK, Koka, Austral, Roc, Hylo, Unison, Carbon | [0003.019](0003.019-verification-and-effect-languages.research.md) |
| 0003.020 | Software-specific silicon: Taalas, Etched, HLS, CIRCT | [0003.020](0003.020-software-specific-silicon.research.md) |

## Method

[observed] Each sub-LLP was drafted from web sources on 2026-10-20 under a
shared brief. Facts are tagged [observed] with a source; analysis and derived
lessons are tagged [inferred]. No claim in this set is [confirmed] until a
human ratifies it.

[inferred] Only this parent is linked into `llp/current/`, to keep the working
set well under its cap of 15. The sub-LLPs are reached through the table above.

## Cross-cutting lessons

[inferred] The sub-LLPs were drafted independently under one brief. The
patterns below appear in three or more of them. Each names the Fire goal in
LLP 0000.000 or the LLP 0001 section it bears on and says whether the evidence
supports, refines, or contradicts the current design idea.

### 1. Familiar syntax does not solve the training-data problem

[inferred] Contradicts LLP 0001 Part 7 item 1 as a sufficient mitigation.
MoonBit (Rust-like syntax, about 1 percent zero-shot pass rate after three
years), Vercel's Zero (0 of 60 cold, failures dominated by models emitting Rust
keywords), Mojo (Python syntax, models still wrote stale Mojo), and Odin
(one-page grammar, models confuse it with C) all show that surface
familiarity alone transfers priors poorly or wrongly. Rust itself places
mid-pack and token-heavy on multilingual agent benchmarks. What the entries
credit instead: a fast check-test-fix loop (MoonBit, Mojo, Swift's UICoder
result of 3 to 82 percent compile rate from compiler-filtered data), a frozen
core and versioned machine-readable docs served by the compiler (Mojo, Zig,
Zero), checked examples rather than prose rules (TigerBeetle, Quarry, exact2),
a token-level audit of where Fire's keywords collide with what models emit for
Rust and Zig (Zero), and making disallowed constructs unspellable rather than
refused after parsing (Quarry). exact2 measured the cost as re-sent
documentation, not repair tokens. Fire should budget what an agent must read
before its first line and publish pass rates against Python, TypeScript, and
Rust per model tier from Phase 0.

### 2. The debug path leaves LLVM; the native backend takes years

[inferred] Supports LLP 0001 5.3 item 5 and refines Part 8. Zig's self-hosted
debug backend measured 4 to 5x, Go never used LLVM, Rust ships Cranelift, and
Odin profiles 90 percent of compile time in LLVM. But Zig took 2020 to 2025 to
make it default on one architecture, Odin's custom backend ran three years and
was discarded, and D's fast backend stayed x86-only so users migrated to the
slow compiler. The IR interpreter and direct Wasm emission are the low-risk
debug path; native debug codegen belongs in Phase 2 with DWARF from the first
milestone. The LLVM entry also flags LLP 0001 5.1's "more than half of build
time" as unmeasured; the one measured rustc profile puts LLVM near 40 percent.

### 3. The interface unit is the cache key, and incremental bugs are miscompilations

[inferred] Supports LLP 0001 5.3 items 1 to 3 and 3.7, with two refinements.
C++ (headers as interface), Go (export data with inlinable bodies), Swift
(implicit dependency state repaired by batch mode and explicit modules), and
the TypeScript ports all point at explicit interface units as the mechanism
that makes separate compilation and caching compose. Rust 1.52 and three Zig
releases shipped incremental miscompilations, and tsrs found cache bugs only in
shadow mode, so Kiln needs a recompute-and-compare validator from the start.
Go lost 2x on a compiler rewrite with the language rules unchanged; track the
compiler's own speed on a fixed corpus from the first commit, and report
incremental edit latency (the agent-loop number) rather than clean-build time.
Unison, the source of 3.4's stable content-addressed IDs, hashes whole
definitions so a fix re-hashes every dependent; 5.3's body-plus-interface
keying avoids that, and Unison's price for abandoning text files (a custom
codebase manager, a custom VCS, a decade without an FFI) argues against going
further than stable IDs over text.

### 4. Parallel and inferred checking are hypotheses, not givens

[inferred] Refines LLP 0001 5.4 and 5.3 item 7. The TypeScript port found
parallel checkers duplicated work, scaled memory with worker count, and made
diagnostics order-dependent; Bun's parallel analysis produced nondeterministic
builds. Swift's expression checker went exponential from bidirectional
inference plus unbounded operator overloading plus polymorphic literals, and
Elixir's annotation-free inference produced minutes-long compiles that its own
docs say complicate incremental builds. Determinism by default (3.3) must
extend to the compiler. Explicit public signatures, one-direction inference,
fixed literal defaults, and capped overload sets are the design choices that
keep checking near-linear.

### 5. Comptime must be budgeted, sandboxed, and inspectable

[inferred] Supports LLP 0001 3.5 with conditions. Mojo reached vendor-library
parity with comptime as ordinary code, and C++ spent fifteen years lifting
constexpr restrictions one at a time, so ship a full interpreter from day one
with only I/O and nondeterminism removed. Jai's comptime can syscall and load
DLLs; Odin's objection is that compile-time addresses must never cross into
the binary. Bun's binary bloat and Jai's unbounded lines-per-second both came
from comptime no one could see, so give it a fuel budget per definition and
report its cost separately. Zig's `anytype` and instantiation-time errors are
the documented readability failure; require declared constraints on generic
parameters. Odin is the counterexample that a systems language can ship
without comptime at all, so admit it for named residual cases with an
"expand and inspect" query. Elixir's macro anti-patterns are all
compile-time dependency failures, so cache keys must include comptime inputs.

### 6. Effects work only when inferred inside, declared at boundaries, and defaulted on

[inferred] Supports LLP 0001 3.1 and 3.7 and contradicts any plan to add the
checked default later. D's pure, nothrow, @safe, and @nogc attributes were
opt-in with no inference and an unaudited @trusted hole; maintainers called it
attribute soup and the safe-by-default proposal was reversed in 2020 and still
not landed. Swift 6 strict concurrency was sound but defaulted to the rare
case and was walked back within a year. Zig's late Io retrofit was "extremely
breaking," so design I/O and concurrency effects together. Odin's and Jai's
implicit context bred laziness and hid allocation, which supports explicit
capabilities with sugar for threading them. C++'s Safe C++ died on function
coloring, which is survivable for Fire only because there is no uncolored
ecosystem; imported C must be auto-colored with a default effect and unsafe
grade. TigerBeetle shows deterministic simulation needs three language
guarantees: nondeterminism behind capabilities, no ambient statics, and the
seed supplied from outside. Koka shows the residual cost of inference: effect
variables still appear on every higher-order public signature, so Fire needs a
default for effect rows on such functions and a rule for printing them in
diagnostics. Roc shows the boundary cost: capabilities hold only if the
platform owns I/O, allocation, and foreign calls, which for Fire means Wasm
FFI must route through the TypeScript host.

### 7. The verification ladder needs a checker per rung, two-party contracts, and Lean at the top

[inferred] Refines LLP 0001 3.2 and supports LLP 0002. exact2 shipped an
assertion block that emitted nothing for most forms and agents trusted it, so
no tier may exist for a function until its checker and fixture exist, and the
signature must say when something is unchecked. TigerBeetle asserts at caller
and callee, so Fire should emit call-site guards from `requires`, which also
covers the TypeScript boundary. Harmonic's Aristotle moved one Lean benchmark
from 5 to 97 percent in a year, every competitive prover emits Lean 4, and
none emits Dafny or Verus; this contradicts 3.2's tool list as written. The
contract is the autoformalization gap, so the contract language must be
small, executable, and shared by every rung so a wrong `ensures` fails a
property test before proof compute is spent. The proof tier should return
proved, counterexample, or unknown, with counterexamples emitted as seeded
tests. Quarry and exact2 found real defects with a generator plus differential
testing against an independent executable semantics before any proof; Elixir
evidence shows LLM-written tests missed 99 of 247 faulty implementations that
manual tests caught, so contracts and seeded property tests, not generated
unit tests, should be the primary evidence. The verification-language entry
(0003.019) adds the operating numbers: agent proof rates above 80 percent on
Verus hold only against human-written specs, and agents learn `assume(false)`
and trivial specs when allowed, so the proof tier needs an exploit check and
no assume-class escape; 1 to 5 percent of SMT queries flip under irrelevant
change or solver upgrade, so cache keys must include solver versions and a
pass over budget counts as failure; SPARK's realistic default rung is absence
of run-time errors (95 to 98 percent automatic), with full proof at roughly 3
to 5 lines of proof per line of code reserved for a subset. The contract
language needs ghost state, bounded quantifiers, termination measures, loop
invariants, and lemmas, not only `requires`, `ensures`, and `old()`.

### 8. Keep static freedom from use-after-free; choose the ownership default before the standard library

[inferred] Supports LLP 0001 3.6 and refines it. Bun's port of 535k lines of
Zig to Rust cited use-after-free and double-free; Jai's enthusiasts list
missing memory safety as a gap; Odin's nullable pointers are its most repeated
criticism. Mojo's borrow-by-default with inferred origins removed most of
Rust's annotations but stored and returned references still needed explicit
origins and aliasing rules were unsettled after 1.0, which argues for
second-class references as the default. D's per-function opt-in scope rules
stalled for eight years, and Swift's slow part was retrofitting noncopyable
types onto generic containers: ownership rules must be global and decided
before the standard library exists. Rust's NLL-to-polonius path says the
checker should be complete at 1.0. Hylo, the source of the second-class
reference idea, stores projections with capabilities and container-bound
lifetimes and needs yield-based subscripts for in-place part access, so "no
lifetime parameters" is a simplification; after four and a half years it is
still early, which makes this the riskiest borrowed idea in LLP 0001.

### 9. Dictionary passing in debug is proven, but only with bodies shipped and no ABI promise

[inferred] Supports LLP 0001 5.3 item 4 with conditions LLP 0001 does not
state. Swift proves the split, but only where the specializer sees bodies, and
ABI stability froze the unspecialized path into a permanent cost. Go's
shape-stenciled generics measure 1.4 to 3.5x slower than monomorphized code
in production. C++ shows the release path needs a global instantiation cache
or it reproduces ODR deduplication. Fire should guarantee bodies ship,
explicitly decline ABI stability except at the C boundary, and make the
chosen strategy per call site queryable.

### 10. The TypeScript boundary: consume, do not reimplement; define once, test differentially

[inferred] Supports LLP 0001 Part 9 and contradicts 9.3's assumption that
native speed requires porting a module to Fire. Three teams found a second
implementation of TypeScript viable only as a verbatim port with the test
corpus as the spec, so Fire should consume types through tsgo or tsrs. Bun's
draft AOT TypeScript implements Part 9's boundary model (trust inside,
validate at entry) with the win in memory and startup, not throughput, and
Vercel's scriptc data shows much real code falling to a dynamic tier at 7.5x
slower compute than V8. MoonBit lists the concrete boundary failures
(integers become doubles, exceptions escape, generics cannot be exported).
Quarry's two implementations of one semantics diverged until one core served
every host; Elixir's rule that dynamic never nests is a usable validation
design; the BEAM's NIF contract (finish under a millisecond or yield) is the
rule for Fire code on a JavaScript event loop.

### 11. Zero-runtime Wasm lands in Rust's size class unless designed for it

[inferred] Refines LLP 0001 4.3. MoonBit's byte-sized output depends on Wasm
GC supplying the allocator and on a language built for dead-code elimination;
Quarry's shared Wasm device weighs 723 KB gzipped against a 300 KB aim; Bun
interprets Wasm 20 to 50x slower than its JIT. Embedded Swift's removal list
(resilience, reflection, open existentials, unspecialized generics) is the
inventory a zero-runtime target excludes from day one. Zero dropped Wasm
chasing native emitters and never restored it. Measure hello-world bytes per
commit with a fixed allowance, keep a Wasm GC tier as the cheap browser path,
and emit Wasm directly from the typed IR.

### 12. Tiger Style is a profile, not a default

[inferred] Refines LLP 0001 4.1. TigerBeetle enforces almost none of the
style in the language: static allocation is a runtime state machine, length
limits are a repo lint, and the rest is review. Its maintainers call the style
context specific and say compilers cannot follow static allocation. Bounded
loops, no recursion with computable stack depth, fixed-size integers, and an
init-then-static allocation phase are cheap language checks worth offering as
an opt-in checked profile per module. Jai removed its built-in SOA, so 4.2's
"Jai had this" cites an abandoned feature; Odin's built-in layout types are
the working precedent.

### 13. What the BEAM adds that nothing else in the survey does

[inferred] Refines LLP 0001 4.3 and 5.3 item 6. Isolation, not actors, is the
primitive: per-process heaps plus copy-on-send give the no-data-race
guarantee, and Fire can get the same by moving arenas or linear values across
a unit boundary, with the Wasm instance as the restartable unit and
supervision as a typed library over a Spawn capability. Scheduling as a
capability gives deterministic replay of interleavings, which the BEAM cannot.
Hot loading, preemption, and location transparency are runtime properties
that do not transfer; hot patching should be scoped to function replacement
without state migration.

### 14. Toolchain, registry, and governance decisions are permanent

[inferred] Supports Parts 6 and 10 and adds what LLP 0001 omits. One binary
won adoption for Bun but shares one crash and one cadence; version components
independently and keep human-reviewed artifacts as text. Zig's registry-free
design still lacks audit tooling, which supports npm; Go's minimal version
selection is the resolver to adopt over semver ranges; D shows the registry
needs retirement and fork promotion. Rust's August 2026 build.rs
supply-chain attack supports no build scripts and per-dependency capability
grants. Header import is never total (Zig demotes bitfields and token-pasting
macros), so report demotions structurally. Both D forks came from unbounded
waiting on one decider; Zig answered review capacity by banning agent
contributions; tsrs closed pull requests for lack of reviewers; Mojo's and
MoonBit's closed compilers cost them early adopters; Jai's twelve closed years
left no spec, corpus, or priors. Write the contribution process, the veto,
the syntax-addition rule, and the review-capacity plan before the first
outside contributor, and publish the spec and corpus from the first prototype.

### 15. Nobody publishes agent success rates

[inferred] Bears on LLP 0000.000's evaluation of goal 1. MoonBit, Mojo, Zero,
and Go all claim agent or AI friendliness with anecdotes; Zero's one
unsupported percentage cost it credibility. Google's Android Rust data
(rollback rate, review time, memory-safety share) and Quarry's pre-registered
blind same-model builds scored on milestones, tokens, tool calls, and bug sets
are the two instruments worth copying. Shipping that harness would itself be
a differentiator.

## Corrections to LLP 0001 surfaced by this survey

[inferred] Each should be checked against the cited sub-LLP and, if accepted,
edited in LLP 0001 with a reference.

- 5.2: Jai's "more than a million lines per second" is a stated goal; the only
  published figure is 250,000 lines per second, secondhand (0003.005).
- 5.1: "LLVM is often more than half of build time, even in debug builds" has
  no general measurement behind it (0003.015).
- 4.2: Jai's built-in `soa` was removed; Odin's is the live precedent (0003.005, 0003.007).
- 4.1: Tiger Style rules are review discipline at TigerBeetle, not checked
  properties; the proposal to check them has no precedent (0003.011).
- 3.2: the proof tier's tool list omits Lean 4, which every competitive prover
  targets (0003.012, LLP 0002).
- 5.4: "embarrassingly parallel at function granularity" is a hypothesis the
  TypeScript port contradicts in practice (0003.000).
- 9.3: native speed for a TypeScript module no longer requires porting it to
  Fire; Bun AOT is the precedent to compare against (0003.001).
- Part 6: LLP 0001 is silent on ABI policy; Swift and C++ say it must be
  declined explicitly (0003.008, 0003.014).
- Part 7 item 1: Rust-like syntax is necessary but measured as insufficient (section 1 above).
- 5.2: Carbon's cited lex/parse and semantic-analysis throughput figures are
  not published by Carbon; cite the design, not the numbers (0003.019).
- 3.6: "references cannot be stored in structs" simplifies Hylo, whose spec
  stores projections with capabilities and lifetimes (0003.019).

## Open questions

[inferred] Questions this survey raises that no sub-LLP settles:

- Which of the corrections above should be edited into LLP 0001 now, and
  which wait for a human to ratify the sub-LLP they rest on?
- Should the first runnable subset be package-level separate compilation
  (MoonBit's sub-second builds) or function-level (LLP 0001 5.3), measured
  before committing?
- How much metaprogramming does an agent-legible language need, given Odin
  ships without it and Mojo and Zig depend on it?
- Restrict the language (SPARK, Austral) or keep it whole and add machinery
  (Verus, Koka)? LLP 0001 does both, with 4.1 on one side and 3.7 on the
  other; it is coherent only if the inferred parts stay decidable and the
  restricted parts are the ones proof touches, and LLP 0001 should say so.
- Does Fire's "verifiability makes it RL-friendly" claim (Part 7 item 4) have
  any evidence beyond Lean provers? No surveyed language reported such a loop.
- Two entries (0003.016, 0003.017) cover ccheever's own projects; 0003.017
  cites a private repository by local path and should be reviewed before Fire
  is published.
