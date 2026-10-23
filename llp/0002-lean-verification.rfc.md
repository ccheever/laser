<a id="llp-0002-lean-for-verifying-fire-and-fire-programs"></a>

# LLP 0002: Lean for verifying Laser and Laser programs

**Type:** RFC
**Status:** Draft
**Systems:** Language, Compiler, Sunfish, Pilot, Chandler
**Author:** Claude (Fable 5.1), requested by ccheever; Codex (replacement review)
**Date:** 2026-10-20
**Related:** LLP 0002.000 (raises this document's ceiling: full verification of the language and proofs by default for programs, 2026-10-23), LLP 0002.002 (100 ways to make verification cheaper, and the first costed proof experiments, 2026-10-23), LLP 0000, LLP 0000.000, LLP 0001, LLP 0001.001, LLP 0001.002, LLP 0001.003, LLP 0003.012, LLP 0003.019, LLP 0003.047, LLP 0006.009, LLP 0006.010, LLP 0006.020

## Summary

[confirmed] ccheever, 2026-10-20: explore Lean for verifying the language and
user programs, to improve correctness and verifiability.

[inferred] Keep Lean as a candidate semantic and proof foundation. The first
payoff is a small executable model and differential tests for the behavior the
first product slice actually uses. Deeper proofs apply to supported subsets;
they do not determine which ordinary applications Laser may express. A proof
of a model, an extraction correctness argument, and a compiled program's
correctness are separate claims.

[inferred] The replacement goal and selectable memory policies in
[LLP 0001 §3.6](0001-fire-language-design.rfc.md#36-simpler-ownership-than-rust)
change the scope: owned values may support simple functional extraction;
managed identity, mutable graphs, region transitions, async cancellation, and
foreign callbacks need explicit state and lifetime semantics. Second-class
references alone do not prove that every function is pure or memory-safe.

[observed] This remains a Draft. No Lean files, solver integration, checker,
new CI gate, or assigned implementation project is added by this revision.

[observed] [LLP 0002.002](0002.002-cheaper-formal-verification.research.md)
(written on 2026-10-23 as LLP 0002.000 on a separate machine and renumbered
at merge, because that number was already taken by the full-verification RFC)
evaluates 100 ways to reduce verification cost, develops 18 candidates, and
records the first costed proof experiments on the key encoder: a source-linked
integer-codec claim package proved with Z3 by direct arithmetic and by complete
bit-vector unrolling, a lifecycle protocol checked by finite exploration and
induction, and a real reuse trial against a Snapback consumer. Requested by
ccheever on 2026-10-23, it remains Draft research and does not change this
RFC's implementation scope or accept new syntax.

## Motivation

[inferred] Verification should shorten the route to trustworthy changes in
exact2 and snapback4. Model the visible values, errors, effects, callback and
resource events needed to compare with their existing implementations. A
smaller independently executable model can expose mistakes even before a
soundness theorem is finished. Tests of that model remain tests.

[inferred] Contracts help only when they state the intended requirement. A
function that always returns failure may satisfy a success-only postcondition.
Review success, failure, mutation, progress, and termination claims separately.
Keep examples and independently chosen tests alongside formal statements.

## Recommendation

[confirmed] ccheever, 2026-10-20: asked whether either or both uses are worth
pursuing, with Lean or other methods, and whether to use Aristotle.

[inferred] The author's assessment, offered for ccheever to accept, reject, or
take to the panel. Pursue both uses, each in a bounded form, in this order.

1. **Verifying the language: yes, as an executable model now; theorems once
   the core stops moving; no verified compiler.** The M0 slice's observable
   semantics (callback registration, completion, cancellation, unsubscribe,
   resource release, one bounded codec) should exist as an independently
   executable model used as the oracle for differential tests against Pilot and
   the compiled targets. Its value is not theorems; it is that writing the model
   forces the semantics to be stated, which is M0's pressure test, and it gives
   the lockstep and shadow comparisons in
   [LLP 0006.020](0006.020-cross-target-lockstep.rfc.md) and
   [LLP 0006.010](0006.010-shadow-oracles-and-the-evidence-ledger.rfc.md) a
   reference that is not itself an implementation. Lean is the right host
   because the same definitions can later be proved about and compile to a
   fast runtime (Cedar's model runs faster than its Rust). State the effect,
   memory-policy, and determinism theorems now as obligations; prove effect
   and capability soundness for the core after M2, when the core has stopped
   changing. Validate backend lowering rules (Crocus-style) at M4, when a
   backend exists; do not pursue a fully verified compiler.

2. **Verifying programs: yes, as the top rung of a ladder whose lower rungs
   carry most of the value.** For exact2 and snapback4 application code, the
   `tested`, `shadowed`, and `bounded` claims of
   [LLP 0001.003 §4.4](0001.003-fire-toolchain.spec.md#44-the-evidence-record)
   deliver nearly all of the benefit, and the exploit check in
   [LLP 0006.009](0006.009-spec-strength-and-unobserved-surface.rfc.md) guards
   the weak point every 2026 study reports, specification fidelity. The
   `proved` claim pays for a small, stable, high-consequence subset: codecs
   and parsers, authority attenuation, crash-safe durable state, and scheduler
   invariants, which are Exposé and snapback4 storage shapes. The first
   deliverable is therefore not a prover but a formal meaning for `requires`,
   `ensures`, and `old()` and an extraction of a named subset (pure value
   functions and unique mutable inputs) to the model, as
   [LLP 0001.002 §12](0001.002-fire-language.spec.md#12-tests-contracts-and-examples)
   already anticipates. Lean is the right anchor for that rung: kernel-checked
   certificates fit the evidence record, the prover market is converging on
   Lean so the prover stays replaceable, and the model and the proof target are
   one artifact. SMT-backed tools give better automation today at the cost of
   instability and a solver in the trusted base; their place is inside the
   bounded rung and as automation whose results are reconstructed or labelled
   `trusted`.

3. **Aristotle: use it, do not depend on it.** It is accessible now and good at
   Lean, but proprietary, unpriced, and evaluated by its own vendor; Aleph is
   built for code and not yet open; general coding agents with Lean tools close
   many obligations. Put a stable interface (a Lean module with a `sorry`)
   between Laser and every prover, and run one calibration experiment once a
   dozen M1 obligations exist: the same goals to Aristotle, a general agent,
   and an open-weight prover, recording proved, counterexample, unknown, and
   cost ([LLP 0003.012](0003.012-harmonic-aristotle.research.md)).

[inferred] Sequence and what would change the recommendation:

| When | Work | Reason to revise |
|---|---|---|
| M0 | Executable model of the slice; contract semantics for the named subset | If the model needs separation logic or exceeds about two weeks of agent effort, keep differential testing in plain code and drop Lean for the application slice |
| M1 | Prover calibration on a dozen real obligations | If automation closes under roughly a third at acceptable cost, the `proved` claim stays an experiment |
| M3 to M4 | `proved` claim for the named subset; lowering-rule validation when a backend exists | If proof churn from language changes exceeds the subset's value, narrow the subset |
| After M2 | Effect and capability soundness for the core | Only once the core calculus has stopped changing |

[inferred] Not recommended: linking Lean into `laser` (drive it as a process),
choosing the compiler's implementation language by implication (A.4), any
product claim that contracts are proved before the evidence exists
([NOT-DOING](../rules/NOT-DOING.md)), whole-language metatheory before M3, or
a verified compiler.

## What Lean offers in 2026

[observed] Cedar documents an executable Lean model, separate Rust production
code, and differential random testing between them
([AWS account](https://aws.amazon.com/blogs/opensource/lean-into-verified-software-development/)).
Aeneas is a verification toolchain for supported Rust programs
([project](https://github.com/AeneasVerif/aeneas)). These are useful shapes,
not evidence that arbitrary Laser code can already be extracted.

[observed] The broader research on provers, tactics, throughput, and limitations
is retained in [LLP 0003.012](0003.012-harmonic-aristotle.research.md) and
[LLP 0003.019](0003.019-verification-and-effect-languages.research.md).
[inferred] Choose pinned tools and supported constructs at experiment time.
A vendor's proof benchmark, a development roadmap, or a tactic's existence
cannot establish Laser's coverage or budget. Lean has a useful ecosystem;
competitive automation also exists for Verus/Dafny and other systems.

[observed] The second-pass survey, covering Lean's 2026 automation and trust
state, ISA and Wasm semantics in Lean (Sail, LNSym, SpecTec), validated
backends (Crocus, Pancake), harness automation (the Rust standard library
contest, Flux), specification-fidelity studies, and cost ratios, is
[LLP 0003.047](0003.047-verification-infrastructure.research.md).

## Use A: verifying the language itself

### A.1 An executable model

[inferred] First model the selected application slice's value operations and
observable state transitions: callback registration, completion, cancellation,
unsubscribe, and owned resource release. Make the scheduler and host events
explicit inputs. Separately model a bounded codec/key operation to check
integer, string, and byte semantics. These need not constitute a complete
formal semantics of the whole future language.

[inferred] Write the model from the stated semantics and fixtures, not by
copying the interpreter algorithm. Define the observation relation: results,
errors, effect traces, state visible to the caller, and resource events.
Allocator internals and physical garbage collection may be unobservable, while
logical cleanup and invalid-handle behavior cannot silently differ by backend.
When model and implementation disagree, neither is automatically right.
Resolve the specification and keep a regression case.

### A.2 What to prove, in priority order

[inferred] Candidate obligations for the implemented subset:

1. Type and memory-policy safety: valid access, exclusive mutation where
   required, no escaping region borrow, and sound inter-policy transitions.
2. Effect/capability soundness relative to trusted primitive and foreign
   contracts. An annotation on arbitrary FFI code is an assumption, not a
   proof of containment.
3. Determinism under a fixed schedule and fixed capability observations.
   Production concurrency and distributed convergence are separate claims.
4. Contract meaning, including error paths, `old()` snapshots, resource
   ownership, and the difference between partial and total correctness.
5. Extraction adequacy for a named subset, if user-program extraction is
   implemented. Add comptime or optimization theorems only when those exist.

[inferred] A purification theorem may cover alias-controlled, first-order
code where state can be made explicit. It cannot be assumed for arbitrary
managed graphs or callbacks. Heap models, separation reasoning, or a restricted
proof subset may be necessary. Unsupported extraction is reported, not
silently simplified into a different program.

### A.3 The compiler

[inferred] Distinguish four links:

```
user requirement → contract/model → checked Laser semantics → target artifact
```

[inferred] Kernel checking validates a theorem in its formal setting. It does
not validate the first arrow, a buggy Laser-to-Lean translator, missing FFI
assumptions, or an unverified code generator. Report which links have evidence
and which remain trusted. Differential testing is valuable evidence for a
translation but not a general proof of it.

[inferred] Later, translation validation can certify a selected rewrite or
lowering under a pinned target semantics. An unsupported instruction, memory
operation, or foreign call leaves that obligation unknown. A verified
arithmetic rewrite does not verify the surrounding program. A fully verified
compiler is not a prerequisite for Laser adoption.

### A.4 Lean as the compiler's implementation language

[inferred] No choice is made here. Model in Lean and implementation elsewhere
preserves an independent oracle. Writing both in one language may ease reuse
but can also reproduce the same mistake. Choose the compiler implementation
language and backend on the first slice's engineering and feedback costs;
this document's verification preference does not choose them indirectly.

## Use B: verifying user programs

<a id="b1-mapping-fire-to-lean"></a>

### B.1 Mapping Laser to Lean

[inferred] Each mapping has an obligation:

| Laser construct | Candidate model | Required scope |
|---|---|---|
| Pure value function | Lean function | Match arithmetic, evaluation order, failure, and termination |
| Unique mutable input | Input/output state | Prove supported alias/ownership translation |
| Managed graph or arena | Explicit heap, identity, and validity state | Model sharing, mutation, cycles, reset, and policy transitions |
| Async task / callback | State machine and observable events | Model capture, cancellation, reentry, and resource release |
| Foreign call | Abstract operation with assumptions | Record the trusted binding contract |
| Fixed-width arithmetic | Bitvectors or checked integer operations | No substitution of unbounded math for machine overflow |
| Bounded loop | Fuel or finite iteration | Define exhaustion and prove any claimed bound |
| Contract | Proposition over the stated executions | Include assumptions, failure behavior, and termination if claimed |

### B.2 Pipeline options

[inferred] Start with an independent executable model and differential tests.
For supported program proofs, compare extraction to Lean with verifier-generated
conditions and solver automation. If a solver result cannot be reconstructed
or otherwise independently checked, report the solver as trusted. Do not call
it kernel-checked. A solver-backed tool may be the better engineering choice
for a particular obligation; the research does not justify banning it.

[inferred] The proof format should remain inspectable and idiomatic. Pin
libraries and measure whether using Mathlib or a smaller library improves
proof maintenance and checking; neither an unconditional ban nor a mandatory
large dependency follows from the agent training-data argument.

### B.3 The graded ladder with one meaning

| Level | What the result establishes |
|---|---|
| assert | The predicate held on this execution; record checks enabled |
| test | Selected executions met expectations under the supplied model/host |
| bounded check | All states/inputs in the explicitly encoded finite domain satisfy the stated property, if the checker completed soundly |
| proof | The formal theorem holds under the recorded axioms and model assumptions |

[inferred] Return `proved`, `counterexample`, `unknown`, or `unsupported`
where appropriate. Timeouts and resource limits are unknown results, not
proof failures showing a defect. Report the bound and abstraction; bounded
search proves unbounded correctness only with a separate completeness argument.
Finite bitvectors and bounded loops can still produce infeasible state spaces.
SAT/SMT or tactic automation is not guaranteed to finish cheaply.

### B.4 Agents write proofs; statements are reviewed independently

[inferred] Proof generation can be delegated to an agent while the statement
and trusted assumptions remain independently reviewed, by a different agent
family or by a human reading the specification rather than the Laser source
([confirmed] ccheever, 2026-10-20, recorded in
[LLP 0000.000 §1](0000.000-fire-goals.principles.md#1-extremely-agent-native)). A `sorry`, admitted
assumption, or changed theorem cannot count as closing the original obligation.
A proof containing an admission is an incomplete/assumption-dependent proof,
not automatically a test result. Report all axioms and the permitted logical
baseline rather than silently accepting any declaration with a proof-shaped
name. Lean's reference distinguishes proofs and axioms
([reference](https://lean-lang.org/doc/reference/latest/Axioms/)).

[inferred] Additional independent kernels can reduce checker implementation
risk when available and compatible. They do not repair a wrong model or a
missing source-to-model argument. Record actual checkers used; do not impose
multi-kernel infrastructure as a prerequisite for the first useful slice.

[inferred] Keep the prover replaceable. The obligation format is a Lean module
with the statement and a `sorry`; any prover may fill it, and the certificate
records which one did and at what cost
([LLP 0003.012](0003.012-harmonic-aristotle.research.md#peers-and-access-october-2026)).
Statement review stays independent of whichever prover wrote the proof.

### B.5 Budgets and operations

[inferred] Expensive proof search stays outside the repository's 60-second
blocking gate and Pilot's interactive path. A claimed release guarantee must
still have completed evidence for the exact artifact; asynchronous execution
does not waive that obligation. Ordinary code can ship with clearly stated
static checks and tests rather than pretending to be proved.

[inferred] Cache by model, statement, source/IR, relevant callee contracts and
implementation obligations, target, memory policy, compiler/extractor, solver,
kernel, library versions, options, and admitted assumptions. A body edit may
invalidate callers through extraction, inlining, or shared model definitions.
Separate reusable caller reasoning from the obligation that the new callee
still meets its contract. Do not promise exactly one function rechecked.

[inferred] Use simple files/process interfaces initially. One module per
function, dedicated certificate services, or remote proof farms require
measurements showing their benefit. Cost overruns become explicit unknown
results and observations for tuning the proof tier, not a new repository gate.

## Design sketch

[inferred] For a transfer operation, the contract should say what succeeds
and what failure preserves, for example:

```
success: the requested debit/credit occurs, checked balances stay in range,
         unrelated accounts are unchanged, and total is conserved
failure: the specified error is returned and the ledger is unchanged
termination: claimed separately, if supported
```

[inferred] A proof artifact would identify the precise statement, semantic
model, source revision, memory policy, domain bounds, assumptions, tool versions,
actual checkers, and compilation relation. A model proof without validated
lowering is labelled “model proved; lowering trusted.” No illustrative JSON
record substitutes for an implemented checker.

| Language milestone | Verification work to consider |
|---|---|
| M0 | Define observations and tiny state/resource models for the policy comparison |
| M1–M2 | Differential tests of Pilot and the first compiled target; support and refusal fixtures |
| M3–M4 | Cross-target codec and lifetime conformance; selected proof/extraction experiment if it removes real risk |
| M5 | Extend conformance and selected verification to remaining product migrations; add automation, caching or translation validation only where measured risk or cost justifies it |

## Alternatives considered

[inferred] Lean, Rocq, Isabelle, SMT-backed tools, and executable models each
have relevant strengths. Existing tool support and the target semantics matter
more than prover branding. Reuse mature verification at retained dependency
boundaries. Keep the first Laser prototype useful without making a novel
whole-language proof pipeline its critical path.

[inferred] Why Lean is the anchor rather than a peer, as of October 2026
([LLP 0003.012](0003.012-harmonic-aristotle.research.md#peers-and-access-october-2026),
[LLP 0003.019](0003.019-verification-and-effect-languages.research.md),
[LLP 0003.047](0003.047-verification-infrastructure.research.md)):

| Candidate | Strength | Why not the spine |
|---|---|---|
| Rocq | Strongest record for metatheory and verified compilers (CompCert, Iris, WasmCert); agent tools exist (Rango, AutoRocq) | Prover ecosystem, agent tooling, and the FRO verification roadmap concentrate on Lean; Lean also runs the executable model fast |
| Isabelle | Sledgehammer automation; a Wasm mechanization | No comparable 2026 AI prover activity found |
| Dafny, Verus, Why3 | Best automation and latency today; proven at Microsoft and AWS; agents close far more goals | Solver in the trusted base, measured instability, no small kernel, no path to Laser's own metatheory; Verus is Rust-specific. Kept as the automation layer, not the foundation |
| F* | SMT plus dependent types; an Aeneas backend | Smaller community, no prover ecosystem |
| K framework | Executable semantics with derived tools | Not a proof assistant with a small checkable kernel |
| Imandra | Commercial neurosymbolic reasoning over Python, Java, COBOL | Proprietary engine, no small kernel, no community corpus |
| No formal tier | Nothing to maintain | Leaves LLP 0001's claims as claims |

## Risks and costs

[inferred] Primary risks are specification fidelity, unsupported extraction,
FFI assumptions, memory-policy composition, proof churn, solver instability,
and maintaining independent semantics. Pin versions, expose evidence scope,
and concentrate verification on the chosen product behavior. No benchmark from
another prover or language fixes Laser's proof-to-code ratio or success rate.

[inferred] Gaps with no mature Lean answer in October 2026
([LLP 0003.047](0003.047-verification-infrastructure.research.md)):

| Need | State | Consequence for Laser |
|---|---|---|
| Concurrency proofs | Iris-Lean lacks atomic triples and total weakest preconditions | Async and data-race claims stay on the test, bounded, and shadow rungs |
| Floating point | FloatSpec's Flocq port is incomplete; `Float` is opaque to the kernel | Pinned-float claims need a model before any proof |
| Wasm semantics | SpecTec's Lean backend is begun, Talos is early | First translation validation targets the C lowering or LNSym's Arm semantics |

## Open questions

[inferred] Which slice semantics are normative once implemented; which
memory-policy transitions are supported; whether program extraction is worth
its maintenance cost; and which obligations need proofs rather than tests.
These are experiments within LLP 0001 Part 8, with no implementer or date yet.

## Sources

- [AWS: Lean into verified software development](https://aws.amazon.com/blogs/opensource/lean-into-verified-software-development/)
- [Aeneas](https://github.com/AeneasVerif/aeneas)
- [Lean reference](https://lean-lang.org/doc/reference/latest/), [axioms](https://lean-lang.org/doc/reference/latest/Axioms/)
- [Lean-SMT](https://arxiv.org/abs/2505.15796), [Lean-MLIR](https://arxiv.org/abs/2407.03685)
- [Verus](https://github.com/verus-lang/verus)

[observed] The replacement review re-read the AWS and Aeneas primary accounts
and the Lean reference. Detailed historical prover studies stay in the research
children; their measurements have not been reproduced for Laser.
