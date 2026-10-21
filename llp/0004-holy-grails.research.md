<a id="llp-0004-holy-grails-for-fire"></a>

# LLP 0004: Holy grails for Laser

**Type:** Research
**Status:** Draft
**Systems:** Language, Compiler, Sunfish, Pilot, Interop
**Author:** ccheever / Claude Fable 5.1 (research draft); Codex (replacement review)
**Date:** 2026-10-20
**Related:** LLP 0000, LLP 0000.000, LLP 0001, LLP 0002, LLP 0003

## Summary

[confirmed] ccheever, 2026-10-20: asked which programming-language “holy grails”
would unlock a lot for Laser, including pure functional programming, massive
parallelism, GPUs, and Cheng Lou's handwired. Later requests raised
developer-selected memory models and proposed replacing Rust and TypeScript
in exact2 and snapback4 as the concrete project goal. Broader use across our
software remains an ambition.

[inferred] The highest-value first bet is **one understandable safety and
resource contract spanning ordinary applications and systems code**. Managed
state, owned resources, regions and fixed storage should compose without
unchecked lifetime gaps or target-dependent meaning. Pair that with a short,
honest change/check/run loop. These outcomes would affect almost every program
we write; a GPU backend would affect a narrower set.

[inferred] Pure functions, checked parallelism, verified optimization and
resource bounds remain useful opportunities. None falls out automatically
from an effect annotation or a Tiger-style restriction. The plan below orders
them after the first application and native tests in
[LLP 0001 Part 8](0001-fire-language-design.rfc.md#part-8-a-pragmatic-path).
No implementer, delivery date, GPU compiler, or new repository check is allocated.

## Method

[observed] This revision reconciles the original research with the replacement
goal and the updated memory-policy proposal. Primary checks included WGSL,
Handwired's execution/pattern documentation, Futhark's backend account and
Lean's reference-counting documentation. Historical benchmark results were
not reproduced. [LLP 0003](0003-prior-art-lessons.research.md#method) explains
the broader evidence limits. All recommendations remain inferred and Draft.

## Findings

### 1. Pure functional programming

[observed] Lean's runtime uses reference counting and can reuse or update
uniquely referenced data in place. Its verifiable fragment cannot construct
cyclic data, so its runtime does not need cycle detection for that fragment
([Lean reference](https://lean-lang.org/doc/reference/latest/Run-Time-Code/Reference-Counting/)).
Koka similarly provides prior art for reuse and effects
([LLP 0003.019](0003.019-verification-and-effect-languages.research.md)).
This corrects the original claim that pure functional programming necessarily
requires persistent allocation, tracing GC and pointer-heavy representations.

[inferred] Purity helps describe and test a function independently of ambient
state. It does not prescribe a reclamation strategy, guarantee termination,
make every workload parallel, or establish that parallel execution will be
faster. Allocation, sharing, evaluation order, failure and observable identity
still require semantics. Local mutation can implement a pure interface only
under the appropriate isolation and observation rules; the lack of an `io`
effect is not a general purification theorem for arbitrary heaps.

[inferred] Laser should support useful pure functions and explicit effects
without making every app conform to one functional programming discipline.
Test familiar collections and transforms alongside owned resource scopes and
managed state. The model in [LLP 0002](0002-lean-verification.rfc.md) must say
which fragment can be translated to pure terms and which uses explicit state
and resource traces. Do not assert that restricted references eliminate alias
analysis or that a small theorem proves every future policy.

### 2. Checked data parallelism and GPU targets

[observed] Futhark's OpenCL, CUDA and HIP implementations share a compilation
pipeline but produce both device kernels and a host program that manages GPU
API calls; driver compilation and startup are part of the implementation
([Futhark backend account](https://futhark-lang.org/blog/2024-07-17-opencl-cuda-hip.html)).
WGSL specifies address spaces, synchronization and uniformity rules as well as
scalar/vector operations ([WGSL](https://www.w3.org/TR/WGSL/)). These are
additional obligations beyond absence of allocation or I/O.

[inferred] A future Laser parallel operation needs at least the following:

| Contract | Why an effect-free bounded loop is insufficient |
|---|---|
| Independence or a declared reduction | Loop-carried state and overlapping writes can change the result |
| Access and lifetime | Host/device buffers need valid lifetimes, explicit movement and synchronization |
| Numeric behavior | Floating reductions can change with grouping; exact and approximate contracts differ |
| Target legality | Types, address spaces, barriers, atomics and uniformity differ across targets |
| Failure and cancellation | Device loss, launch failure and partial work need defined outcomes |
| Cost | Transfer, compilation, dispatch, work granularity and retained memory can outweigh compute savings |

[inferred] A restricted typed library or checked kernel form may eventually
serve CPU SIMD, threads and GPUs. It need not begin with four backends or a
new scheduling meta-language. Prototype one operation on one demanded target,
with a sequential oracle and a defined fallback or explicit unsupported-target
error. Compiler rewrites need separate equivalence arguments and tests.

[inferred] WebGPU is a possible browser route through ordinary host bindings;
JavaScript can also use it directly. Laser-to-Wasm-plus-WGSL is neither the only
route nor universally available on every deployment. Detect actual capability,
report required features, and keep CPU behavior for devices without the needed
GPU support. Browser GPU work is a later workload-specific adoption benefit,
not a prerequisite for replacing routine TypeScript.

### 3. Handwired

[observed] Handwired represents programs as an ordered circuit with explicit
FP32 rounding behavior, ranges and macro contracts. Its compiled evaluator
must preserve the declared reference behavior; agreement between its own
backends does not establish equivalence to the original JavaScript. Its docs
also distinguish differentiation of intended real arithmetic from literal
floating-point rounding
([execution model](https://raw.githubusercontent.com/chenglou/handwired/main/docs/execution-model.md)).

[observed] Its pattern guide shows why replacing a sequential chain with a
tree requires an associative combining operation. It gives cases where FP32
regrouping changes results and where additional operations offset a shorter
dependency chain
([patterns](https://raw.githubusercontent.com/chenglou/handwired/main/docs/patterns.md)).
These are stronger lessons for Laser than the original unqualified “predication
comes for free” inference. The historical project timings were not reproduced.

[inferred] Test a specific large, resident batch before claiming a GPU win.
Compare against a competent ordinary CPU/JS implementation, include circuit
construction, compilation, transfer and dispatch, and keep exactness conditions
visible. A manually encoded circuit is not an automatic translation of an
arbitrary stateful app. Control-flow replacement, fixed-width arithmetic,
range checking and floating-point rewrites can each alter semantics.

[inferred] Differentiability may serve a later numerical workload. It is not
costless to support through arbitrary effects, mutable graphs, host calls and
memory policies. Preserve clear typed semantics for current software needs;
add autodiff infrastructure when an actual use justifies it. Handwired does
not imply that all software should become neural circuits.

### 4. Grails by goal

[inferred] These are opportunities to evaluate, with an explicit limit on each
claim. They do not add goals or implementation projects.

| Goal | Valuable outcome | Evidence needed and limit |
|---|---|---|
| Agent native | One locally understandable safety/resource model across app and systems modules | Stateful changes with fewer defects/repair costs than Rust/TS controls; annotations and hidden glue both count |
| Agent native | Intent, diagnostics and execution agree | Checked scope visible, independent fixtures/models, revision-bound results; a formal contract can still encode wrong intent |
| Agent native | Replayable tests | Reproduce failures under controlled inputs and scheduler; no claim to replay arbitrary external nondeterminism |
| Performance | Developer-selected storage with safe transitions | Region promotion, retained state, owned I/O and restricted buffers compose; copies, collector cost and retention measured |
| Performance | Agent-proposed optimization with checked equivalence | A supported semantic domain, exact artifact and trust assumptions; proof search may time out |
| Performance | Useful parallelism | One real operation beats a strong baseline including host/device costs; no automatic speedup from purity |
| Compilation | Small edits usually require small work | Complete dependency keys and latency distributions; widely used interface/body changes can invalidate much of a program |
| Compilation | Reproducible cached work | Declared inputs, compiler/target identity, environment control and invalidation tests; no build scripts is insufficient |
| One language | Same portable product behavior in native, JS and Wasm | Values, errors, callbacks, cleanup and limits agree; unsupported host operations are explicit |
| One language | Incremental replacement with little glue | Preserve data/protocols, retain useful libraries, test rollback; arbitrary TS and Laser types do not project losslessly |
| One language | Host capabilities remain usable | DOM, HTTP, files, packages and platform APIs through checked bindings; a new language is not a new OS or registry |

### 5. Recommended bets

[inferred] Priority order follows the revised workload plan. Each bet serves
the [two-product finish line](0001-fire-language-design.rfc.md#84-definition-of-success);
specialized mechanisms are conditional on product need, not required features:

1. **Compose memory policies in one small application.** Region-backed decode,
   retained shared state, owned subscription, repeated updates, reentry and
   cancellation. Compare an alternative policy composition with the same trace
   and retention oracle. Include invalid programs and distinguish dynamic
   enforcement from demonstrated static checks.
2. **Make the full feedback loop useful.** Pilot, structured errors, source maps,
   checked examples and one compiled application target, with matched agent
   tasks and an improved-incumbent control. A pure-expression microbenchmark
   alone is not success.
3. **Preserve semantics while reaching native performance.** Run the same app
   core natively and port one real codec/lexer behind a narrow ABI. Measure
   end-to-end cost and keep target differences explicit before broad adoption.
4. **Add specialized checks where they pay.** Resource bounds, selected proofs,
   SIMD and tuned variants should answer a real failure or bottleneck. Allocation
   counts, stack bounds and wall-clock bounds require different analyses.
5. **Revisit GPU and hardware after demand.** One suitable measured workload,
   legal target contract and a viable fallback precede extra backends. Hardware
   synthesis adds timing/resource design beyond the software subset; see
   [LLP 0003.020](0003.020-software-specific-silicon.research.md).

## Confidence

[observed] No Laser implementation or benchmark exists. The rechecked sources
support specific mechanisms and limitations, not a prediction that Laser will
achieve them cheaply. The earlier recommendations for a costless parallel
subset, universal size-independent builds, guaranteed browser availability,
and “no other language” comparisons were unsupported and are retired.

[inferred] The highest remaining risk is composition of app sharing and
systems lifetimes, followed by target/foreign boundaries and the total tool
loop. A three-family panel reviewed the integrated direction twice, as recorded
in [LLP 0003](0003-prior-art-lessons.research.md#panel-findings--2026-10-20);
that advice is not validation of this document's speculative GPU mechanisms.

## Open questions

[inferred] Which policy combinations are simple enough to explain and useful
enough for both products? Which memory/resource properties can the first static
checker substantiate? Can the same core remain practical on native and JS?
What measured workload, if any, makes GPU scheduling, proof-driven optimization
or hardware export the next investment? These questions need executable
experiments; none is answered by widening the initial feature list.

## Sources

- [Lean reference counting](https://lean-lang.org/doc/reference/latest/Run-Time-Code/Reference-Counting/)
- [Koka and verification/effect prior art](0003.019-verification-and-effect-languages.research.md)
- [Futhark OpenCL, CUDA and HIP](https://futhark-lang.org/blog/2024-07-17-opencl-cuda-hip.html)
- [WGSL specification](https://www.w3.org/TR/WGSL/)
- Handwired: [execution model](https://raw.githubusercontent.com/chenglou/handwired/main/docs/execution-model.md), [patterns](https://raw.githubusercontent.com/chenglou/handwired/main/docs/patterns.md)
- [Tuned variants](0001.001-hand-tuned-variants.rfc.md), [verification](0002-lean-verification.rfc.md), [hardware research](0003.020-software-specific-silicon.research.md)
