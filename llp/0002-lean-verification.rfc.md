# LLP 0002: Lean for verifying Fire and Fire programs

**Type:** RFC
**Status:** Draft
**Systems:** Language, Compiler, Kiln, Pilot, Forge
**Author:** Claude (Fable 5.1), requested by ccheever
**Date:** 2026-10-20
**Related:** LLP 0000, LLP 0000.000, LLP 0001

## Summary

[confirmed] ccheever, 2026-10-20: explore whether using Lean to verify Fire
would help, with the general goal of enhancing correctness and verifiability.
Two uses are in scope: using Lean to verify the language itself, and using Lean
as a tool for verifying a user program's correctness.

[inferred] Short answer: yes to both, at different costs, and the two uses pay
for each other. The proposal in one paragraph:

1. **Language.** Write a small executable Lean model of Fire's core (types,
   effects, capabilities, second-class references, contracts). Use it as the
   oracle for differential testing of Pilot and the compiler, and prove effect
   and capability soundness for that core. Do not attempt a fully verified
   compiler; validate individual translations where the payoff is clear.
2. **Programs.** Make that model the shared meaning behind the graded ladder in
   [LLP 0001 §3.2](0001-fire-language-design.rfc.md#32-graded-verification-assert--property-test--model-check--proof).
   A function that opts into the proof tier is extracted to a pure Lean
   definition, its contract becomes the theorem statement, automation runs
   first, agents write what remains, and the Lean kernel is the only checker
   anyone has to trust. Proofs are an asynchronous, cached tier in Kiln and
   never sit on the blocking gate.
3. **Next step.** A design-phase experiment that needs no compiler: formalize
   the effect calculus and the `transfer` example from LLP 0001 §3.2 in Lean,
   and record what the formalization forces LLP 0001 to pin down.

[observed] This document allocates no implementation project and changes
nothing in [NOT-DOING](../rules/NOT-DOING.md). Under the
[rules](../rules/RULES.md), unassigned exploration stays a Draft RFC.

## Motivation

[observed] LLP 0001 already makes verification claims that have no definition
precise enough to prove: "the compiler proves it" for capability isolation
([§3.1](0001-fire-language-design.rfc.md#31-effects-and-capabilities-in-the-type-system)),
a proof tier discharged by SMT solvers (§3.2), modular and cached verification
([§5.3](0001-fire-language-design.rfc.md#53-the-design), item 8), and the
argument that a checkable language is an ideal RL environment
([Part 7](0001-fire-language-design.rfc.md#part-7-the-training-data-problem-the-main-risk)).
Every tool named for the proof tier (Verus, Dafny, SPARK, Liquid Haskell)
trusts a solver and says nothing about Fire's own metatheory.

[inferred] Against the goals in [LLP 0000.000](0000.000-fire-goals.principles.md):

- **Agent native.** The agent loop is generate, check, fix. A proof checker is
  the strictest checker available, and agents prove things when a checker
  gives feedback. Lean also moves human review from proofs to contracts, which
  are shorter and closer to intent.
- **Performance ceiling.** A proved bound removes a runtime check. Refinement
  types and `noalloc`/`nopanic` are only worth what their checker is worth.
- **Fast compilation.** Proofs are expensive, so they must be modular, cached by
  hash, and off the critical path. Lean's per-module artifacts fit Kiln's
  content-addressed design if extraction is done at function granularity.
- **TypeScript boundary.** A proved postcondition holds only under its
  precondition, which is exactly the guard
  [§9.4](0001-fire-language-design.rfc.md#94-the-boundary-is-the-product)
  already generates for untrusted callers.

## What Lean offers in 2026

[observed] Facts with sources; the sources are listed at the end.

| Area | State | Relevance to Fire |
|---|---|---|
| Automation | `grind` (E-matching, congruence closure, theory solvers), `bv_decide` (CaDiCaL with a kernel-checked certificate), `omega`, `simp`. Lean 4.34.0 (2026-09-14) runs `bv_decide` inside `grind`. The FRO roadmap for Sep 2026 to Feb 2027 lists `grind`/`bv_decide` integration, failing fast with an explanation, and agent-facing docs and errors. | Fixed-width integers and bounded loops (LLP 0001 §4.1) are what `bv_decide` decides. |
| Program verification in Lean | `vcgen` (experimental): a verification-condition generator for monadic `do` code with `@[spec]` lemmas and loop invariants, discharged with `grind`. The roadmap continues the VC generator, a new `do` notation with intrinsic verification, and SymM. Lean-SMT replays cvc5 proofs in Lean (about 200 of 662 proof rules), kernel checked. | Infrastructure for a Dafny-style tier that still ends in a kernel-checked proof. |
| Velvet (NUS VERSE Lab) | A Dafny-style verifier as a Lean library over a shallow monadic embedding (`Id`, `Option`, `StateT`, `ExceptT`), ghost state, nondeterminism, SMT-style automation with Lean tactics as fallback, and `#derive_tester_for`, which turns a contract into an executable tester. CAV 2026 distinguished paper; v0.1.0 on Lean 4.34.1; Apache 2.0. | The closest existing shape of Fire's graded ladder, with one spec serving test and proof. |
| Aeneas / Charon | Rust to pure Lean models. SymCrypt work (Sept 2026): 16.7 KLOC of Rust verified with 237 KLOC of Lean, SHA-3 and ML-KEM, agents writing proofs. Ownership is what makes the model pure. A May 2026 experience report names toolchain drift, extraction limits, missing lemmas, and tactic gaps as the practical problems. | Evidence that ownership-disciplined systems code extracts to pure models and that agents can close proof obligations at scale. |
| Cedar (AWS) | Executable Lean model, mechanized proofs, and differential random testing against the Rust implementation. Proofs found 4 validator bugs; DRT and property testing found 21 more. The compiled Lean model runs at about 5 µs per test case versus 7 µs for Rust. Releases are gated on model, proofs, and DRT being current. | The pattern for "verify the language": model in Lean, implement separately, test the two against each other. |
| Lean-MLIR | SSA IR with regions formalized in Lean; peephole rewrites, DCE, and CSE proved; 54 of 93 modeled Alive rewrites proved automatically in the ITP 2024 paper. | Compiler-side verification is practical at the rewrite level, not the whole-compiler level. |
| CSLib | A library "for computer science what Mathlib is for mathematics", authors including de Moura and Barrett (Feb 2026). Talos is a Wasm interpreter in Lean 4, still in development; the mature Wasm mechanizations are in Isabelle and Rocq. | PL semantics infrastructure is arriving but thin; a Wasm target semantics in Lean is not yet available. |
| Agents | AI provers (Aristotle, Aleph, Seed-Prover, DeepSeek-Prover-V2, Goedel-Prover-V2, AlphaProof); `lean-beam` and `lean-lsp-mcp` expose Lean to agents, with speculative execution of tactics at a position. The Verus side reports repository-level proof synthesis on 849 tasks, with frontier models only, and the human-written spec staying in the trusted base. | The proof-writing half of Fire's loop inherits Lean's training data even though Fire is new. |
| Trust | The kernel is several thousand lines of C++. Summer 2026 saw several soundness bugs, including an illicit disproof of Collatz, found by security researchers using frontier models and fixed. About 25 alternative checkers exist; Con-Leche is a verified kernel; Lean4Lean runs 20 to 50 percent slower than the C++ kernel. The roadmap adds `lake check --paranoid` (all shipped kernels) and ships the comparator for axiom audits. A `sorry` still compiles. | Release-grade claims should be checked by more than one kernel and audited for axioms and `sorry`. |
| Embedding | Lean compiles to C; `@[extern]`/`@[export]` and `lean.h` exist but are documented as designed for internal use and unstable; structs cannot pass by value. Compiler performance work is deferred to 2027. | Drive Lean as a process with a file interface, not as a linked library. |

## Use A: verifying the language itself

### A.1 An executable model

[inferred] The highest value per unit of work is the Cedar pattern: define
Fire's core in Lean as an executable definitional interpreter, keep the real
toolchain separate, and run differential random testing between them. The
model becomes the oracle for Pilot and for the compiler's debug backend, with
inputs generated from types and preconditions as LLP 0001 §3.2 already
proposes. Determinism by default
([§3.3](0001-fire-language-design.rfc.md#33-determinism-by-default)) is what
makes such testing meaningful: there is no nondeterminism to reconcile, and
capabilities as values make I/O a monad in the model.

[inferred] The model also answers a goal LLP 0001 Part 7 sets for the prose
spec: one small, unambiguous definition that fits in context. Whether the Lean
definition or the prose is normative is an open question below. Either way,
the act of writing the model will force decisions LLP 0001 currently leaves
informal: the effect lattice and its subtyping, closure capture under
second-class references, integer overflow (trap or wrap), the pinned float
semantics, the snapshot meaning of `old()`, panic versus `Result`, and the
evaluation rules for comptime.

### A.2 What to prove, in priority order

[inferred] Each theorem below corresponds to a claim Fire already makes.

1. **Effect and capability soundness.** A function whose signature lacks `io`
   performs no I/O on any input, through any callee or closure. This is the
   security product in §3.1 and the audit story in Part 10. Shape: an
   instrumented operational semantics that records an effect trace; the
   theorem says the trace is within the declared set. `noalloc` and `nopanic`
   are instances.
2. **Purification.** Every well-typed function under second-class references
   ([§3.6](0001-fire-language-design.rfc.md#36-simpler-ownership-than-rust))
   denotes a pure function from input values to output values, with `&mut`
   parameters as explicit input and output state. This is the theorem that
   licenses Use B: it is why a Fire function can be extracted to a Lean
   definition without aliasing or liveness reasoning, the same property Aeneas
   gets from Rust ownership. It also covers no use-after-free.
3. **Determinism.** Same inputs and same capability behavior give the same
   outputs and the same trace; seeds replay (§3.3).
4. **Contracts.** A precise meaning for `requires`, `ensures`, and `old()`,
   including what a failed precondition means at the TypeScript boundary.
5. **Comptime.** Evaluation in the same semantics with no capabilities
   ([§3.5](0001-fire-language-design.rfc.md#35-remove-opaque-metaprogramming)).

### A.3 The compiler

[inferred] A fully verified compiler in the CompCert style is a multi-year
research project and is not recommended as a goal. Two cheaper forms fit
LLP 0001's function-level design:

- **Translation validation per function.** Because compilation units are
  functions with explicit signatures (§5.3), the compiler can emit, alongside
  each artifact, a Lean obligation that the artifact refines the model of the
  source function. Where automation closes it, the artifact carries a
  certificate; where it does not, nothing is lost but the certificate.
- **Verified rewrites.** Lean-MLIR shows IR rewrites with regions can be stated
  and proved in Lean, and `bv_decide` decides the bitvector cases. Fire's
  data-oriented IR could carry a Lean semantics for the subset of rewrites the
  optimizer uses.

[inferred] Validating the IR-to-Wasm step needs a Wasm semantics in Lean. None
is mature, so this is the part of Use A to defer or to pursue jointly with
the Talos or CSLib efforts.

### A.4 Lean as the compiler's implementation language

[observed] NOT-DOING excludes choosing an implementation language by
implication from tooling, and this document does not choose one.

[inferred] The trade is recorded for later: writing the compiler in Lean would
collapse model and implementation into one artifact, as Cedar's model and
AMO-Lean's generated code suggest, but LLP 0001 §5 wants a data-oriented
compiler with tight control of layout and allocation, the Lean FRO has deferred
code-generator performance work to 2027, and the FFI is documented as unstable.
The Cedar split, model in Lean and implementation elsewhere with differential
testing between them, keeps both options open and is the default assumption
here.

## Use B: verifying user programs

### B.1 Mapping Fire to Lean

[inferred] The mapping is simple because of Fire's design choices, not in
spite of them.

| Fire construct | Lean counterpart | Note |
|---|---|---|
| Function with `&mut` and second-class references | Pure function; `&mut` becomes input and output state | Licensed by the purification theorem in A.2 |
| Effects `io`, `alloc`, `panic`, `nondet` | Monad stack over capability interfaces (`StateT`, `ExceptT`, or a Fire monad) | The shallow embedding Velvet uses |
| `Result` / `Option` | `Except` / `Option` | Direct |
| Fixed-width integers | `UInt64`, `BitVec n` | `bv_decide` territory |
| Refinement `u32 where < buf.len` | `Fin`, `Subtype`, or a hypothesis | Proves the absence of a bounds check |
| `requires` | Hypothesis of the theorem | |
| `ensures` with `old()` | Conclusion relating output state to input state | |
| Bounded loops `bound 1024` | Structural recursion or `for` with a fuel bound | Termination is free |
| Linear resources | Consumed values in the state | |
| Capabilities | Explicit interface records | No ambient effects to model |

### B.2 Pipeline options

[inferred] Three shapes were considered.

1. **Extract, then prove in Lean.** `fire` emits one Lean module per function
   opted into the proof tier: the model, the contract as a theorem statement,
   and a proof slot. Automation runs first; a human or agent fills what
   remains. This is the Aeneas shape.
2. **VCs in `fire`, SMT first, Lean for the residue.** `fire` generates
   verification conditions itself and discharges them with an SMT solver, as
   LLP 0001 §3.2 proposes; what the solver cannot close goes to Lean, and
   solver answers are replayed as Lean proofs where reconstruction exists.
   This is the Velvet shape.
3. **Lean only.** No separate solver; every obligation is a Lean goal with
   Lean's own automation. Smallest trusted base, weakest automation today.

[inferred] Recommendation: option 1 as the semantic anchor with option 2's
layering of automation on top. The extracted model is what makes assert,
test, bounded check, and proof agree about what a contract means. Lean-SMT
and `bv_decide` already give solver-strength automation with a kernel-checked
result, so option 2's solver can be reached from inside option 1 rather than
by building a second verification engine in `fire`. Option 3 is the fallback
if the solver reconstruction gap stays wide.

### B.3 The graded ladder with one meaning

[inferred] LLP 0001 §3.2 lets each function pick a level. With a Lean model
the levels share one statement:

| Level | Mechanism | What it establishes |
|---|---|---|
| assert | Runtime check in debug builds | This run |
| test | Inputs generated from types and preconditions, run against the compiled function and the model | Sampled inputs, and that the model and the implementation agree |
| check | `bv_decide` or `grind` over the extracted model with fixed widths and bounds | All inputs of bounded size |
| proof | A Lean proof of the extracted statement, kernel checked | All inputs |

[inferred] Tiger-style constraints (fixed-size types, bounded loops, static
allocation, LLP 0001 §4.1) make the "check" level unusually strong for Fire:
the programs are finite enough that a SAT-backed decision procedure often is
the proof.

### B.4 Agents and the trusted base

[inferred] The evidence from Verus and from the Aeneas cryptography work is
consistent: frontier agents can write proofs against a fixed specification at
repository scale, and the specification stays in the trusted base. For Fire
the specification is the contract in the signature. Human review therefore
concentrates on contracts and on the fidelity of extraction, not on proofs.
Three operational rules follow:

- A proof containing `sorry` or a non-standard axiom is a test, not a proof,
  and Forge must say so. The standard axioms are `propext`, `Quot.sound`, and
  `Classical.choice`; the comparator tool audits the rest.
- Release-grade certificates should be checked by more than one kernel, as the
  summer 2026 soundness bugs showed is prudent.
- The agent interface is Lean's own (`lean-beam`, LSP), not a Fire wrapper,
  so proof-writing agents keep their existing priors and tools.

### B.5 Budgets and operations

[observed] The rules say nothing blocks on verification slower than 60
seconds, and NOT-DOING excludes SMT solver integration from the current
adoption.

[inferred] Consequences:

- Proofs are an asynchronous tier. Automation gets a bounded attempt inside
  the test budget; everything else runs in Kiln, attributed to the commit,
  with results cached by the hash of model, statement, proof, callee
  contracts, and toolchain. A body edit re-proves one function; an interface
  edit re-proves its callers, exactly as §5.3 item 8 intends.
- One Lean module per function keeps checking parallel and cache-friendly at
  the same grain as compilation.
- Pin one Lean toolchain per Fire edition and do not depend on Mathlib in
  generated code (Velvet's root build makes the same choice). Toolchain drift
  is the top practical complaint in the 2026 experience reports.
- Drive Lean as a subprocess over files; do not link against its runtime.

## Design sketch

[inferred] Illustrative only; neither syntax is a parser spec. The Fire side
adds a per-function level to the contract block of LLP 0001 §3.2:

```
fn transfer(l: &mut Ledger, from: AccountId, to: AccountId, amt: u64) -> Result<(), TxError>
    requires from != to
    ensures  l.total() == old(l.total())
    verify   proof              // assert | test | check | proof
```

The extracted Lean module, generated by `fire`, edited only through the
source or a proof block:

```lean
-- generated from ledger.fire :: transfer
def transfer (l : Ledger) (src dst : AccountId) (amt : UInt64) :
    Except TxError Ledger := ...   -- `&mut Ledger` becomes input and output state;
                                   -- `from` is renamed because it is a Lean keyword

theorem transfer.ensures (l : Ledger) (src dst : AccountId) (amt : UInt64)
    (h_req : src ≠ dst) :
    ∀ l', transfer l src dst amt = .ok l' → l'.total = l.total := by
  grind [transfer]                 -- or an agent-written proof when automation stops
```

The certificate Kiln stores and Forge displays:

```jsonc
{
  "definition": "sha256:…",          // content-addressed ID, LLP 0001 §3.4
  "contract": "sha256:…",
  "callee_contracts": ["sha256:…"],  // interfaces only, LLP 0001 §5.3 item 8
  "model": "sha256:…", "proof": "sha256:…",
  "toolchain": "lean-4.34.1",
  "checkers": ["lean", "nanoda"],
  "axioms": ["propext", "Quot.sound", "Classical.choice"],
  "sorry": false
}
```

[inferred] Phasing, aligned with
[LLP 0001 Part 8](0001-fire-language-design.rfc.md#part-8-a-pragmatic-path).
Each phase needs an implementer and a date before it binds anything.

| Phase | Lean work | Depends on |
|---|---|---|
| 0 (design, now) | Core calculus as an executable Lean model; soundness theorems stated; the `transfer` example proved by hand; a list of decisions the model forced | Nothing runnable |
| 1 (front end) | Extraction of the pure subset; differential testing of Pilot against the model; effect soundness proved for the core | A parser and type checker |
| 2 (backend, cache) | Automation layering, Kiln certificates, Forge status, translation validation of selected rewrites and of IR to Wasm for a core | Kiln, a backend, a Wasm semantics in Lean |

## Alternatives considered

[inferred]

- **Rocq (Coq).** The strongest PL-metatheory and verified-compiler track
  record (CompCert, Iris, WasmCert). Lean is preferred because the AI prover
  ecosystem, the agent tooling, and the FRO's verification roadmap are
  concentrated there, and because Lean is a credible programming language for
  the executable model.
- **Isabelle.** Mature Wasm mechanization and strong Sledgehammer automation;
  same ecosystem argument against.
- **SMT-only (Verus, Dafny, Why3).** Best automation and latency, proven at
  scale at Microsoft and AWS. No proof terms, a solver in the trusted base,
  and no path to Fire's own metatheory. Kept as the automation layer inside
  the Lean design rather than as the foundation.
- **F\*.** Strong SMT automation and an Aeneas backend; a smaller community
  and no comparable agent ecosystem.
- **K framework.** Executable semantics with derived tools; not a proof
  assistant with a small checkable kernel.
- **No formal tier.** Keeps LLP 0001's claims as claims. Rejected by the
  stated goal of this exploration.

## Risks and costs

[inferred]

- **Two semantics to keep in sync** (model and implementation). Mitigated by
  differential testing and by modeling only the core; this is the Cedar
  cost, and Cedar found it worth paying.
- **Proof churn before 1.0.** The language is unstable and "delete; don't
  deprecate" means proofs break. Agents regenerating proofs is the intended
  answer, and it costs compute that Kiln should meter.
- **Latency.** Lean elaboration runs seconds to minutes; it must never reach
  the 60-second gate or the 100 ms Pilot target.
- **Toolchain drift.** Monthly Lean releases and fast-moving libraries; pin
  per edition, avoid Mathlib in generated code.
- **Specification fidelity.** The contract is the trusted base. Bad contracts
  prove the wrong thing; review budget moves there.
- **Kernel soundness.** Real bugs occurred in 2026; multi-kernel checking for
  release claims, and no single-kernel claims in Forge.
- **Novel extraction shapes.** AI provers know Lean, not Fire's generated
  Lean. Keep the extraction idiomatic and small.
- **Scope.** NOT-DOING fences SMT integration and the compiler. This RFC
  proposes, and Phase 0 needs only a Lean toolchain and a directory of
  definitions, but even that addition needs explicit authorization.

## Open questions

- Which is normative, the prose spec or the Lean model? One must be, and the
  other derived or tested against it.
- Is the extracted model a shallow embedding (Velvet style) or an instance of
  the deep core semantics with an adequacy proof? The former is practical
  now; the latter is what makes A.2 item 2 apply to real programs.
- Where do proofs live: a sibling `.lean` file, an inline proof block in
  `.fire`, or only in Kiln? Agents edit them, humans review contracts.
- What is the bounded automation budget per function, and what does a
  partial result look like in the compiler's query API (§3.4)?
- Does the proof tier get a toolchain name alongside `fire`, `kiln`, `pilot`,
  and `forge`, or is it a mode of `fire`?
- Should the Wasm backend wait for a Lean Wasm semantics, or should the first
  translation validation target the C backend of Phase 1?
- Who implements Phase 0, and by when? Until answered, this RFC binds nothing.

## Sources

- Lean release notes: [4.34.0](https://lean-lang.org/doc/reference/latest/releases/v4.34.0/), [4.33.0](https://lean-lang.org/doc/reference/latest/releases/v4.33.0/), [4.30.0](https://lean-lang.org/doc/reference/latest/releases/v4.30.0/)
- [Lean FRO Year 4 Part 1 roadmap](https://lean-lang.org/fro/roadmap/y4-1/)
- [The `grind` tactic](https://lean-lang.org/doc/reference/latest/The--grind--tactic/) and [the `vcgen` tactic](https://lean-lang.org/doc/reference/4.36.0-rc1/The--vcgen--tactic/)
- [Lean FFI reference](https://lean-lang.org/doc/reference/latest/Run-Time-Code/Foreign-Function-Interface/)
- [Lean-SMT](https://arxiv.org/abs/2505.15796)
- [Velvet on Reservoir](https://reservoir.lean-lang.org/@verse-lab/Velvet), [CAV 2026 award note](https://www.comp.nus.edu.sg/bytes/associate-professor-ilya-sergey-and-team-win-distinguished-paper-award-at-cav-2026/)
- [Aeneas](https://github.com/AeneasVerif/aeneas), [Scaling Verification of Cryptographic Software with Aeneas, Rust, and Lean](https://arxiv.org/abs/2609.15648), [A Rust-to-Lean Verification Pipeline with AI Provers](https://arxiv.org/abs/2605.30106)
- [How We Built Cedar: A Verification-Guided Approach](https://arxiv.org/abs/2407.01688), [AWS: Lean into verified software development](https://aws.amazon.com/blogs/opensource/lean-into-verified-software-development/)
- [Verifying Peephole Rewriting in SSA Compiler IRs](https://arxiv.org/abs/2407.03685)
- [CSLib](https://arxiv.org/abs/2602.04846), [Talos](https://github.com/ashm1tr/talos), [Two Mechanisations of WebAssembly 1.0](https://hal.archives-ouvertes.fr/hal-03353748)
- [Lean4Lean](https://arxiv.org/abs/2403.14064)
- [What mathematicians should know about the Lean Theorem Prover](https://terrytao.wordpress.com/2026/10/09/what-mathematicians-should-know-about-the-lean-theorem-proverquestions-of-reliability-and-ai/) (guest post by Thomas Hales, October 2026)
- [PAgE 2026 keynote: Can Coding Agents Write Verifiably Correct Software?](https://wal.sh/events/pldi-2026/page-2026/keynote-shan-lu/), [Verus](https://github.com/verus-lang/verus)
- [lean-beam on Reservoir](https://reservoir.lean-lang.org/@leanprover/beam), [lean-lsp-mcp talk](https://researchseminars.org/talk/LT2026/32/)
