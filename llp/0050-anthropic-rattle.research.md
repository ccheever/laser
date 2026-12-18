# LLP 0050 — What can Laser K learn from Anthropic Rattle?

**Type:** Research
**Status:** Draft
**Systems:** Language, Compiler, Verification, Pilot, Sunfish, Interop, Ibex3, Exact3, Exposé
**Author:** Codex
**Date:** 2026-12-18
**Related:** [K objectives](0000.000-fire-goals.principles.md#laser-k-objectives), [What verified K promises](0039-verifying-k.research.md), [Proof replay](0046.040.008-proof-replay.rfc.md), [Independent tuning](0048.002.000-replayable-optimization.rfc.md), [Rattle experiments](0050.001-rattle-lessons-for-laser.research.md#implementation-decisions)

## Findings

[observed] Anthropic released three linked research artifacts. Rattle is a Rust-like systems
language with contracts, checked unsafe code and three native code generators. AnTT is the
proof language and checker. The x86 and Linux models define what the resulting executable
means. The most extensive claim starts at the MIR that Rattle's frontend actually produced and
ends at executable bytes running under the modeled environment. The frontend, the checker
invocation and real hardware conformance each have separate evidence. Anthropic published this
as an unaudited, unmaintained research preview. [Release overview][release] · [Threat
model][threat] · [Backend theorem][refinement]

[inferred] The most transferable idea is a single reviewable behavioral contract for the
portable implementation and every tuned implementation. Make the proof's endpoint visible in
the build result. Let an agent iterate locally on a named obligation, then check that the same
promise applies to the published artifact. Rattle gives evidence that this can accommodate
substantially different algorithms and authored machine code. Its own limits, and [K's recent
trials](0050.001.007-installed-calls.rfc.md#implementation-decision), favor starting with one K
routine and an independently checked final link.

[inferred] The first payoff is better evidence for work K already does. K has portable bodies,
ownership checks, exact Arm64 requests and an existing Lean path. Rattle offers a stronger
model for composing those pieces, a way to expose proof repair without reopening the
specification, and a concrete example of the costs of coupling proof search, compilation and
release. Its compiler-speed goals, wide backend superiority and agent productivity remain
separate research questions. [K
objectives](0000.000-fire-goals.principles.md#performance-priorities-for-k) · [Release
overview][release] · [O3 scope and measurements][o3]

## Source and method

[observed] Read the initial release at
[`3237c1496bb7566637d2bacf51c67d8c984d4e56`][release-tree] (2026-12-17), including the
language guide and reference, program logic, backend and bootstrap, threat model, AnTT checker
and documentation, x86 claims, agent skills, example contracts and benchmark methods. Checked
selected statements in source, including `IsCompiledFrom`, the expression compiler's `Prints`,
the `.dev` Bazel rule and the slot accessor's writeback contract. Timings and demonstrations
below are upstream reports. This was source inspection on Darwin Arm64. The Rattle bootstrap,
proofs and benchmarks were outside this run. [Platform and build requirements][rattle] ·
[Executable theorem source][executable] · [Process claim source][expr-process] · [Development
rule source][dev-rule] · [Slot contracts][slots]

## The proof chain and its boundaries

```text
Rattle source and intended contracts
    | trusted parsing, elaboration and source-to-MIR lowering
    v
MIR and elaborated contracts
    | generated derivations, author proof terms, AnTT checking
    v
Proved MIR linked with the modeled runtime
    | verified backend theorem for a covered verdict build
    v
Executable bytes under modeled x86-64 and Linux
    | empirical model validation and launch assumptions
    v
Actual processor, kernel and environment
```

| Boundary | What the release establishes or assumes |
| --- | --- |
| Source to MIR | [observed] The surface language lacks formal semantics. A proof can faithfully describe a different method, operation or contract from the one a reader believes was written. The frontend's own memory-safety proofs say something about running the compiler, with exceptions around its AnTT calls. Source-to-MIR correctness remains trusted. Anthropic reports silent frontend miscompilations and tests a separate frontend. [Detailed threat model][threat-details] |
| MIR to contract | [observed] The untrusted borrow checker and generator propose derivations. AnTT checks the terms against the MIR program logic. Contracts and imported specification definitions, generated types, the logic's adequacy and the path that binds a verdict to those inputs still matter. A normal `ensures` constrains returns. Panics, termination, resource exhaustion and external effects need their corresponding clauses or qualifications. [Program logic][logic] · [Whole-program guarantees][guarantees] · [Threat model][threat] |
| MIR to executable | [observed] For a covered verdict with fault-free MIR, a fair machine run corresponds to a fair MIR run, with matching per-thread modeled system calls and outcomes subject to the theorem's exceptions. It abstracts the runtime's own memory, thread and waiting calls. A stack abort at a call or insufficient storage for generic tables is allowed, and the process can be killed. `IsCompiledFrom` names the actual file, target, program and entry. [Backend theorem][refinement] · [Executable theorem source][executable] |
| Foreign calls | [observed] Foreign contracts become axioms in `NAME.verdict.axioms`. A false foreign axiom can invalidate even memory safety. Such verdicts stop at MIR and trust the backend, linker, libc and foreign code for execution. The guide requires an unproved build for foreign code calling into Rattle. [Threat model][threat] · [Language limits][guide] |
| Machine to world | [observed] The model describes x86-64-v3 and Linux 6.18 intent for the backend, with extra CPU features for selected assembly. Assumptions include scheduler fairness for progress, launch descriptors, permitted syscalls, memory ownership of the process, signal behavior and kernel replies. The model has documented gaps. System call traces cover what is requested and observed at that interface. File persistence, time, side channels and real-world availability are outside this claim. [Backend theorem][refinement] · [Processor claim][chip] · [Linux process claim][linux] |
| Build to published bytes | [observed] Driver, build rules and caches are trusted along with the fast checker and normally the running compiler. The project documents stale-check reuse, source edits during proof runs, ambiguous source contracts and library-only checks that lack link-time obligations. A successful `.dev` trial gives no whole-program verdict. `--unproved` skips even proof-dependent memory safety. [Threat model][threat] · [Development rule source][dev-rule] · [Build guide][rattle] |

[observed] Anthropic reports comparing frontends and fuzzing the backend against the MIR
interpreter. Its audit found defects in source translation, foreign code and contract
handling, with no verified-backend miscompilations reported for programs without foreign code
in that audit. The audit scope excluded AnTT and the machine model. AnTT instead publishes its
own soundness record. This makes the tested boundary visible alongside the theorem boundary.
[Threat model][threat] · [Detailed audit account][threat-details] · [AnTT soundness
record][record]

[inferred] A K report can show the exact checked statement and its effect, proof and artifact
endpoints, including function symbol, reachable code and hash of the linked artifact when
checked. Expose residual runtime guards, conditional native assumptions, foreign contracts and
unchecked lowering in the same result. Put one report near the command that emitted the
executable. A Pilot result, a Lean certificate and a final Mach-O or Wasm result then give a
caller different, actionable evidence. The existing [claim-evidence
trial](0039.001-claim-evidence.rfc.md) and [replay
proposal](0046.040.008-proof-replay.rfc.md#revision) give this a home. Require a valid
reference execution and an explicit success condition for examples where a normal-return
theorem could hold by doing no work.

## What an author writes

[observed] A Rattle crate keeps code and contracts in `src/`, mathematical vocabulary in
`specs/`, proof terms in `proofs/` and reusable lemmas in `lemmas/`. A reviewer reads the
clauses and their transitive definitions, plus the build configuration that selects code and
assumptions. Contracts quantify over mathematical values such as a list view of a vector. An
immutable borrow exposes `now`. An exclusive borrow has an `old` value and a `new` value when
the loan ends. A returned loan can relate its eventual writeback to the parent. The slot
library's `at_mut` specifies both the initial slot and exactly which slot the final value
replaces. Ghost fields carry type invariants, and `Model` supplies a representation for
clauses that can stay stable as storage changes. [Guide][guide] · [Reference][reference] ·
[Slot contracts][slots]

[observed] Plain Rattle uses proof obligations for ordinary indexing, arithmetic overflow and
certain casts. A logically justified access can execute with zero bounds checks. Explicit
wrapping and optional or checked APIs express different behavior. The Rust dialect instead
inserts dynamic checks that abort and supplies implicit drop behavior, using the same MIR and
verifier. It supports an incremental migration surface with concrete incompatibilities in
libraries, panic behavior, editions and trait resolution. Verified raw-pointer code uses
separation-logic proofs. Linear values must be consumed on normal control-flow exits unless
their type opts into `Drop`. Panic aborts without running destructors, and linearity by itself
permits retention in a static or a cycle. [Guide][guide] · [Rust dialect][dialect] ·
[Handwritten proofs][by-hand]

[observed] Proof generation splits ordinary ownership reasoning from goals about model values.
It cuts derivations at joins and loop heads, passing named facts to each proof. An invariant
and any needed decreasing measure go in a generated record. A default tactic can solve simple
goals, with explicit lemmas or handwritten proofs for the rest. Callees expose contracts and
their proofs can change privately. Unsupported safe code, raw pointers and step limits can
still force the user to restructure code or write significantly more proof. The borrow checker
tries a cheap approximation per loan and follows difficult paths individually. Its lifetime
and trait system remains much richer than K's intended common path. [Derivations][derivations]
· [Proof term generation][proof-terms] · [Borrow checking][borrows] · [Guide][guide]

[observed] Rattle also uses the type contract to check algebraic laws of comparison
implementations and obligations on closures passed to generic code. Its SIMD integer operators
wrap and may see different exceptional behavior from scalar source operators, while the lane
model describes their effects in contracts. Its standard library includes allocator and raw
pointer proofs, but many iterator methods lack behavioral contracts. The heap documentation
reports memory retention and cross-thread free costs from arguments and measurements. Those
costs remain separate from allocator safety. [Guide][guide] · [SIMD lane model][simd] · [Heap
design and limitations][heap]

[inferred] K can apply this to an Exact3 output writer or a persistent index `take`/`put`
contract. State which owning field or borrowed window changes, which initialized cells remain
unchanged, what token is returned, and what happens on each failure path. Test a kept-owner
leak, a wrong writeback index, overlapping edits and a success that leaves required cells
unchanged. Keep the ordinary local ownership rules and runtime checks usable. A certificate
should make a specific guard redundant under the same safety promise and name the caller fact
on which that depends. The [K writer
experiment](0039-verifying-k.research.md#memory-model-and-cost-before-extending-k) and [owner
regressions](0050.001.005-interrupted-owners.rfc.md#implementation-decision)
supply both positive and negative examples.

## Effects, cleanup and progress

[observed] Rattle models computations as trees of possible runs with open calls. A contract
constrains those runs. Its separation logic tracks exclusive access, shared state and
synchronization. Ghost accounts assign responsibilities such as releasing a lock or accounting
for a thread. `total_if` lets a call's termination depend on caller conditions such as the
locks it holds. Panic abort, cancellation and system-call failure each need their own
treatment. IO clauses express preconditions and properties on traces, including properties
that hold at every step. The crate linker checks assumptions about available system calls.
Model-specific atomic rules matter, including the Rattle guide's acquire or release behavior
for `Relaxed`. [Program logic][logic] · [MIR semantics][mir] · [Guide][guide] · [Cancellation
example][cancel] · [Parallel chunks][chunks]

[inferred] This suggests a progression for Exposé and Ibex3 from single-owner handoff to
checked cancellation and then concurrency. Write the ownership transition, the result on
failure and the externally visible sequence separately. A trusted host effect should come with
a named contract that says which other evidence depends on it. A property over successful
returns can coexist with permitted failures, rollback or blocking. A progress claim also needs
scheduling, resource and peer assumptions, and a side-channel claim would need observations
absent from this model. Prefer a small device or event-loop model with a stated boundary
before attempting an OS model or borrowing x86 concurrency rules for Arm64. [K's
observable-event and replay experiment](0046.045.002-fact-replay.rfc.md#observable-events) ·
[Backend theorem][refinement] · [Processor claim][chip]

## The default compiler and exact machine code

[observed] The baseline generator compiles shared generic code with runtime layout and method
descriptors. The dev path specializes and inlines within a fuel budget, fuses the walk with
quick code generation and can use the baseline fallback. O3 does additional MIR rewriting and
code generation through Mid and Low. They share an ABI and a theorem for covered builds, so a
function can use the baseline when an optimizer declines. O3 records what a rewrite read and
checks it against the proved program. Allocation and emission feed checks, with optional
transformations or entire passes able to fall back. Tests track declines, code size and frame
size, properties left out of semantic preservation. [Backend architecture][backend] · [Build
composition][backend-build] · [O3 coverage][o3] · [Specialization and fuel][specializer]

[observed] Separately compiled development objects export the reachable generic and inline
bodies. A private edit outside that reach can preserve the export. The object linker records
versions of bodies actually read by specialization, rejects some stale inputs and documents a
gap for `pub use` resolution. A proved executable is assembled from proved crates in a
whole-program verdict path. The specializer also documents a speed cliff when fuel forces
shared calls and an example of a never-executed tree costing about one second and 900 MiB.
Stack use can vary substantially between presets. [Backend architecture][backend] ·
[Specialization and fuel][specializer]

[observed] An `asm fn` pairs a portable body with a target-specific instruction term. Both
must meet the same contract, which for this feature fixes the result. Proof obligations cover
legal memory areas, branches and loops, preserved registers, results and mutated arguments.
The backend theorem connects that routine to executable bytes. The interface is deliberately
narrow. The routine is a non-inlined leaf with a fixed stack area and supported argument
layouts. It cannot call, use atomics or access arbitrary memory. The verdict requires
agreement on CPU features at crate and program level, and the file itself lacks a runtime
feature check for the selected AVX-512 variant. The interpreter and unproved mode run the
portable body. [Assembly design][assembly] · [Backend composition][backend-build]

[inferred] For K, the most interesting boundary is a semantic choice between a portable
routine and a decoded, linked native routine. The final proof should pin the ABI, entry and
exit states, initialized memory touched, allowed flags and register clobbers, instruction
words and deployment conditions. Reuse a portable theorem across a relink only when the
changed link is checked against it. Track whether an intended exact routine actually runs.
This would reduce dependence on generated names and fixed loop shapes. K
also has reason to study inlined exact regions and physical register control. A
verified leaf ABI alone can concede the call and packing costs the author was trying to
remove. [Machine authoring
evidence](0046.046-machine-authoring.research.md#cross-check-against-the-implementation) ·
[Linked
callers](0049.019.007-linked-callers.rfc.md)

[inferred] Shared generics are worth evaluating only where a measured K build or code-size
problem warrants them. Compare shared and specialized implementations over the same by-value
layouts, live registers, heap behavior and cross-call checks. Use the portable and native
alternatives already available as a starting point. Rattle's common ABI, bounded
specialization, recorded dependencies and named fallback reasons are useful even if K keeps
its current generic representation and relies on Clang for ordinary optimized code. [K
incremental builds](0034.004-k-frontend-and-incrementality.rfc.md#work-reuse) · [K compilation
priorities](0000.000-fire-goals.principles.md#performance-priorities-for-k)

## What the examples actually demonstrate

| Artifact | Upstream evidence and transferable lesson |
| --- | --- |
| Expression compiler | [observed] A small expression interpreter states the result. An emit pass establishes the computation in `rax`, and the link pass turns any such computation into a file that prints the corresponding text. The encoder is proved against the model's decoder. `Prints` depends on a valid host and launch, successful writes and fair execution, and specifies exit status zero. Its CLI driver has a safety claim. The Lean counterpart checks the same expression-language property. [Expression compiler][expr] · [Process claim source][expr-process] · [Lean counterpart][lean-demo] |
| zlib | [observed] A roughly 500-line executable decoder specification, with an AnTT twin, serves three implementation variants. The faster decoder proves that table entries consume the reference's bits and produce the same output bytes. The assembly variant adds six proved kernels and changes parts of the search. The compressor can validate certain search choices locally, while the fast decoder needs a simulation invariant. The reference is tested against zlib and the subset excludes streaming and preset dictionaries. [zlib example][zlib] |
| Ray tracer | [observed] The physics model over the reals, a set of acceptable approximate images, and executable floating-point implementations are distinct. Proofs connect the latter two and establish a convergence result for the idealized estimator on specified ordinary scenes. The shipped settings use four bounces and finite sample precision. The convergence proof gives no per-image error bound. A verified scene checker exposed overlapping faces and perfectly reflecting geometry in demo scenes. Tolerances allow SIMD, alternative layouts, BVH heuristics and parallel work under one specification. [Ray tracer][ray] |
| Correct rounding and disjoint work | [observed] One example checks a near-tie search inside AnTT to justify correctly rounded `f32` functions and trigonometry on a bounded interval. The search certifies that the listed hard cases are exhaustive within the theorem's domain. Another composes each worker's postcondition over its own slice chunk with termination left open. [Rounding search][rounding] · [Parallel chunks][chunks] |
| x86 and Linux model | [observed] The Lean model executes Linux boot and user workloads including a JIT, GCC and an nginx demonstration. It models decoding and encoding, memory ordering, paging, interrupts and virtualization. The user-model claim describes a one-sided simulation while assumptions hold. Hardware cross-checking and applications exercise the modeled boundary. The release acknowledges rare missing executions and assumes correspondence between the Lean and AnTT models. [Model overview][x86] · [Processor claim][chip] · [Linux process claim][linux] · [Backend assumptions][refinement] |

[inferred] K's [specification-driven optimization
study](0034.013-specification-driven-optimization.research.md#choose-the-result-before-the-instructions)
can distinguish three proof shapes. A cheap independently checkable result supports search
followed by validation. A streaming or incremental computation needs a simulation relation at
the loop or protocol boundary. An approximate result needs a caller-visible admissible set and
independently checked properties of that set. Exact3 can use the third only where its output
contract grants tolerance. If display ordering, ties or canonical output matter, preserve them
explicitly. A slowly executable reference is useful to Pilot and tests, but agreement with
that reference and adequacy to the product requirement need separate evidence. Rattle
maintains proved AnTT twins because contracts cannot call ordinary Rattle. K should measure
the maintenance cost before adding another handwritten specification language or model of the
same behavior. [Expression compiler][expr] · [zlib example][zlib] · [Ray tracer][ray]

## What the performance evidence can support

- [observed] **Mutually comparable codecs still have different operating points.** On the
  42-file held-out set, upstream reports AMD warm zlib decoding speed relative to libdeflate
  of `0.85×`, `1.51×` and `1.56×` for the reference-derived, faster and assembly variants. AMD
  fresh-process ratios were `0.84×`, `1.28×` and `1.31×`. On fresh 4 KiB pieces they were
  `0.23×`, `0.35×` and `0.36×`. Fresh timings omit process startup. The procedures check timed
  outputs, vary order, avoid repeating the same file in one process and publish scripts and
  timing tables. They report about 5% movement between repeats, use shared hardware and omit
  memory measurement. The docs disclose unequal allocator reuse and CPU dispatch work, and
  changes influenced by earlier measurements of much of the held-out set. These are
  workload-specific results combining algorithms, code generation, allocation and handwritten
  code. [Benchmark method and tables][zbench]
- [observed] **The ray-tracer result includes a costly construction phase.** Upstream reports
  `0.9–1.0×` Embree baseline elapsed time on million-shape scenes and `1.2–1.6×` on small
  scenes, with its BVH build alone `4–5×` slower on the large scenes. The reference is a
  vectorized port of the same tracer with tuned Embree calls, on a shared Ice Lake Xeon. The
  appendix reports about 10% ratio variation across runs, an earlier Rattle compiler and an
  absent benchmark implementation. [Ray-tracer benchmark][ray-bench]
- [observed] **Compiler targets need their own evidence.** The release states goals of 10×
  faster Rust debug builds and under 100 ms edit-to-binary. The O3 backend documentation
  identifies zlib as its measured workload. The documented toolchain bootstrap takes four to
  six hours on 12 cores with 32 GiB, and an initial verification build of logic and library
  takes about five minutes on 12 cores. These are different clocks. The agent skill describes
  a small crate's scoped checking loop in seconds. The release provides no matched Rust series
  establishing the two compiler targets. [Release overview][release] · [O3 measurements][o3] ·
  [Bootstrap requirements][rattle] · [Agent skill][rattle-skill]

[inferred] For a K comparison, fix the required outputs, checks, ownership, CPU, input
distributions and build configuration before timing. Separate parse/check, proof search,
replay, codegen/link, cold start and integrated runtime. Compare optimized Rust, including the
shipping path where different, and keep a same-binary noise control, paired intervals,
allocation counts, peak memory and artifact sizes. Report where assembly beats the ordinary
path and where the integrated ABI eats the gain. Preserve the Rust path where a primary
workload lacks evidence of parity. The [existing K tuning
protocol](0048.002.000-replayable-optimization.rfc.md#admission-before-timing) and [Ibex3
control comparisons](0045-ibex3-port.research.md#evaluation-plan) already establish how to
stage such a comparison.

## What AnTT and the agent workflow contribute

[observed] AnTT implements predicative Cartesian cubical type theory with indexed and higher
inductive types and computational univalence. It packages tactics as checking or synthesis
rules without mutable tactics goals. Opaque definitions by default, controlled unfolding,
explicit lemma sets and predictable implicit and instance resolution trade some annotation
work for more local searches. Checked declarations can be reused with early cutoff and tracked
unfolding dependencies. Reports distinguish elaboration from checking, and expose costly
declarations, tactic calls, unfolding and resource limits. Anthropic reports checking nearly
all translated Mathlib theorems, and checking about 1.4 GB of translated proof terms for a
previously authored GRH proof for Dirichlet L-functions. That demo checks its own separately
stated theorem with classical assumptions and an unpublished consistency argument whose scope
excludes axioms. The project reports no peer review of the original proof at release. The
scale results concern checker behavior and translation, with no comparison of K proof
authoring costs. [AnTT overview][antt] · [Parallel checking][parallel] · [Proof-cost
diagnostics][slow] · [Mathlib and GRH][mathlib] · [Release overview][release]

[observed] The normal checker trusts its kernel, term transport, caches, native extensions
where enabled, the runtime and that elaboration denotes the intended statement. A second tool
can recheck core terms and print the elaborated statement's dependencies. AnTT's documentation
describes a slower checked-kernel implementation whose partly mechanized correctness argument
concerns a particular calculus and excludes the surrounding code and parts of the feature set.
Rattle bootstraps from Cargo-built AnTT through a reference frontend and a small backend, then
self-hosts until two O3 builds match byte for byte. That match is a reproducibility
observation. The shipped compiler links AnTT and musl. The recheck recipe regenerates a
reference executable from proved MIR and reports its additional trust, resources and
restrictions, including limits on async, assembly, foreign calls and theorem universe levels.
[AnTT trusted base][antt] · [AnTT soundness record][record] · [Rattle bootstrap][bootstrap] ·
[Independent recheck][recheck]

[observed] The Rattle skill gives a concrete repair loop. Check a function prefix locally,
read the printed goal and available facts, add an invariant, then choose a lemma or supply a
focused proof. Its companion skill explains syntax, tactics, explicit bounds and how to
diagnose a resource limit. The Rattle skill explicitly forbids weakening postconditions,
tightening preconditions or changing proof/axiom settings to get a pass without authorization.
`.dev` stores a trial cache that verdict builds do not read. The source and skill label what a
successful trial omits. Build and syntax choices constrain code or contract selection. Rattle
excludes procedural macros and build scripts, and documents the effect of conditional
compilation in its Rust dialect. [Rattle skill][rattle-skill] · [AnTT skill][antt-skill] ·
[Development rule source][dev-rule] · [Rust dialect][dialect] · [Language limits][guide]

[inferred] The practice to copy into K is machine-readable expected obligations, assumptions
in scope, the first failed check, and a focused repeat command. The second author should be
able to see where a loop loses a fact or where an operand binding differs without searching
compiler internals. Record the checked obligation separately from the tactic that proposed its
witness. For replay, test invalidation for semantic dependencies such as imports, layout,
target, axioms, lowering, feature choices and front-end resolution. Bind release evidence to a
fresh input snapshot and a named toolchain. An independently replayable artifact can be
narrower than a whole toolchain bootstrap. Measure cache maintenance, misses, peak space and
cleanup alongside the warm-loop speed. [K fact
replay](0046.045.002-fact-replay.rfc.md#differential-test) · [K proof
replay](0046.040.008-proof-replay.rfc.md#after-the-second-review) · [AnTT cache and verdict
boundary][accepted]

## Candidate Laser experiments and what would change the assessment

These are research candidates under the current [scope
fence](../rules/NOT-DOING.md#scope-reset--laser-v2-clean-slate-restart-2026-12-11), with
sequencing chosen by the author.

| Order | Smallest useful trial | Evidence that would justify keeping it |
| --- | --- | --- |
| 1. See the exact promise | Run the same K writer through standalone, graph, checked and emission paths. Show the elaborated clause, verification status, residual checks and output identity. Ensure a deliberately weakened clause, unreachable success and changed final cells each produce a distinct observation. | A second reader can identify what each path established and which claim would catch each mutation. An ordinary checked build pays little for the report. [K claim evidence](0039.001-claim-evidence.rfc.md) |
| 2. One routine, portable and linked | Apply a fixed result and memory contract to one Ibex3 reverse-carry leaf. Start at a legal Arm64 entry and stop at return. Read words and relocations independently from the linked image. Include non-overlap, initialized ranges, writeback, flags and preserved registers. Repeat after changed placement and link order. | Harmless placement or register changes preserve the theorem. Wrong operands, lane order, destination, reachability and clobbers are refused before execution. Measure the call and adapter costs against inlined K and optimized Rust. Arbitrary Clang output and generalizing the bounded checker are distinct questions. [K link/replay proposal](0046.040.008-proof-replay.rfc.md) · [Placement diagnostic](0050.001.007-installed-calls.rfc.md#implementation-decision) |
| 3. Cheap proof repair and replay | Give fresh authors a checked bounds change with and without goal facts, a focused rerun and a known-invariant hint. Keep the spec and authoring task fixed. Compare optional memoization against a fresh run, including a body edit, a dependency weakening and a target edit. | The same obligations survive renames and unrelated edits, stale facts are refused, and successful authors take less time without losing diagnosis or proof coverage. Report search and replay separately along with attempts, wait time, CPU, RSS, retained bytes and proof churn. [K independent tuning trial](0048.002.000-replayable-optimization.rfc.md#isolate-the-cost-of-a-handoff) |
| 4. One host protocol | Model a bounded Exposé queue handoff or an Ibex3 cancellation boundary. Name which operations are trusted, which byte ranges can change, what transfers on success, and which state survives refusal or cancellation. Exercise failure at each transition and compare to a direct state-machine test. | The property prevents a concrete mistake missed by the cheaper control or unlocks a simpler implementation with equivalent guarantees. Termination and fairness stay explicit when applicable. [K verification study](0039-verifying-k.research.md#experiments-worth-ordering) |

[inferred] Confidence is high that the artifacts support the proof-chain and example readings
above. Confidence is moderate that named goals, fixed contracts and linked-byte checks
transfer to the chosen K routines because K already has working prototypes for parts of each.
A general solver, another proof language, a new optimizer, a full machine model and replacing
a shipping subsystem each require independent evidence of their cost and benefit. Rattle's
evidence supplies specific tests to run. It leaves relative authoring speed, compile-time
parity with Rust, the minimum useful K proof language and a portable concurrency proof open.

## Inspect the same upstream sources

```sh
git clone --no-checkout https://github.com/anthropics/rattle.git rattle-research
cd rattle-research
rattle_revision=3237c1496bb7566637d2bacf51c67d8c984d4e56
git show "${rattle_revision}:rattle/compiler/backend/refinement/linux/specs/Executable.antt"
git show "${rattle_revision}:rattle/examples/exprc/specs/Process.antt"
git show "${rattle_revision}:rattle/bazel/dev.bzl"
git show "${rattle_revision}:rattle/examples/zlib/benchmark/README.md"
```

[observed] Anthropic publishes build and reproduction instructions for the Rattle bootstrap,
the executable expression-compiler example, the AnTT standalone checks and the codec harness.
The codec harness requires Linux and a Rattle build, and upstream estimates its full timing
run at about 35 single-core hours. The Embree comparison lacks a runnable harness in this
release. [Build guide][rattle] · [Expression compiler][expr] · [AnTT guide][antt] · [Codec
harness][zbench] · [Ray-tracer benchmark][ray-bench]

[release-tree]: https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56
[release]: https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/README.md
[rattle]: https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md
[guide]: https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/GUIDE.md
[reference]: https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/REFERENCE.md
[threat]: https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md
[threat-details]: https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL_DETAILS.md
[by-hand]: https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/BY_HAND.md
[mir]: https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/logic/semantics/README.md
[logic]: https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/logic/README.md
[guarantees]: https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/logic/guarantees/README.md
[refinement]: https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/compiler/backend/refinement/README.md
[executable]: https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/compiler/backend/refinement/linux/specs/Executable.antt#L369-L384
[dev-rule]: https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/bazel/dev.bzl#L4-L29
[slots]: https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/library/alloc/src/vec/block.rt#L125-L155
[simd]: https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/library/core/specs/Numbers/Simd.antt
[heap]: https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/library/heap/README.md
[dialect]: https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/tests/dialect/README.md
[derivations]: https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/compiler/proving/derivation/README.md
[proof-terms]: https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/compiler/proving/proof-terms/README.md
[borrows]: https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/compiler/borrowck/README.md
[cancel]: https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/tests/programs/cancel
[chunks]: https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/examples/chunks/README.md
[backend]: https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/compiler/backend/README.md
[backend-build]: https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/compiler/backend/build/README.md
[o3]: https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/compiler/backend/codegen/optimizing/README.md
[specializer]: https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/compiler/backend/passes/quick-specialize/README.md
[assembly]: https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/logic/assembly/README.md
[expr]: https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/examples/exprc/README.md
[expr-process]: https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/examples/exprc/specs/Process.antt#L95-L109
[lean-demo]: https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/x86-model/x86-demo/README.md
[zlib]: https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/examples/zlib/README.md
[zbench]: https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/examples/zlib/benchmark/README.md
[ray]: https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/examples/ray_tracer/README.md
[ray-bench]: https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/examples/ray_tracer/README.md#performance-preliminary
[rounding]: https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/examples/rounding/README.md
[x86]: https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/x86-model/README.md
[chip]: https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/x86-model/x86/docs/CLAIM.md
[linux]: https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/x86-model/x86-user/docs/CLAIM.md
[antt]: https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/antt/README.md
[parallel]: https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/antt/docs/parallelism.md
[slow]: https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/antt/docs/slow-checks.md
[mathlib]: https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/antt/mathlib/README.md
[record]: https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/antt/docs/soundness-record.md
[accepted]: https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/antt/docs/what-accepted-says.md
[bootstrap]: https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/bootstrap/README.md
[recheck]: https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/bootstrap/recheck/README.md
[rattle-skill]: https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills/rattle/SKILL.md
[antt-skill]: https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills/antt/SKILL.md
