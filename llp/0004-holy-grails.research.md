# LLP 0004: Holy grails for Fire

**Type:** Research
**Status:** Draft
**Systems:** Language, Compiler, Kiln, Pilot, Interop
**Author:** ccheever / Claude Fable 5.1 (research draft)
**Date:** 2026-10-20
**Related:** LLP 0000, LLP 0000.000, LLP 0001, LLP 0002, LLP 0003

## Summary

[confirmed] ccheever, 2026-10-20: asked which "holy grails" of programming
languages would unlock a lot if Fire achieved them; whether pure functional
programming is interesting for Fire and would unlock massive parallelism;
whether Fire could emit code that runs massively parallel on GPUs, as Cheng
Lou's handwired does; and what would be huge on any of the four goals in
[LLP 0000.000](0000.000-fire-goals.principles.md).

[inferred] Findings in one paragraph:

1. **Pure functional programming is not the lever.** The property it buys,
   that a function's meaning depends only on its inputs, is what LLP 0001
   already plans per function through effects and second-class references,
   and what LLP 0002 names as the purification theorem. Pure FP pays for it
   with persistent structures, a GC, and pointer chasing. Its promise of free
   parallelism did not arrive in decades of attempts because the obstacles
   were granularity, layout, and allocation, not aliasing. The pure languages
   that care about speed now compile to in-place mutation.
2. **Checked data parallelism is the lever.** The restricted array languages
   that did deliver parallelism (NESL, Futhark, Halide, ISPC) share one
   shape: pure bodies, first-order arrays, fixed-size scalars, bounded loops,
   no recursion. That shape is the Tiger-style subset in LLP 0001 §4.1. A
   loop whose body stays inside it and carries no `io`, `alloc`, or `nondet`
   effect is a kernel, and the compiler can reject the loop when the body is
   not parallelizable. One subset can target CPU SIMD, threads, WebGPU, and
   native GPUs. The hard part is fusion and host-device data movement, not
   code generation.
3. **WebGPU makes GPU emission a goal 4 story.** It is the only GPU API in
   every browser, so Fire to Wasm plus WGSL is the only route to massive
   compute inside an ordinary web application.
4. **Handwired is hand-built predication plus differentiability.** Its
   control-flow-as-arithmetic is the if-conversion every GPU compiler does;
   its programs are built by hand from builder code, not translated from
   arbitrary JavaScript; and its own numbers show the GPU losing to the CPU
   on irregular small work. The reusable lesson is the evidence that regex
   and JSON parsing fit a branch-free kernel at all. Differentiability is
   cheap to keep open on a pure IR and is not a grail for the four goals.
5. **Three bets pay into two goals each:** the checked parallel subset with
   four backends; agent-driven optimization whose equivalence a checker
   confirms; and resource contracts for memory, stack, and time.

[observed] This document allocates no implementation work and changes nothing
in [NOT-DOING](../rules/NOT-DOING.md), which excludes a GPU compiler from the
current scope. Under the [rules](../rules/RULES.md) it is unassigned
exploration and stays Draft.

## Method

[observed] Drafted on 2026-10-20 from the Fire LLPs, Cheng Lou's handwired
repository and site, and the web sources listed at the end. Facts are tagged
[observed] with a source; analysis is [inferred]. The question named the four
goals as verifiability, performance, build times, and JS/TS/browser
compatibility with scripting. LLP 0000.000 calls the first goal "agent
native" and treats verifiability as part of it. This document uses ccheever's
framing and notes where the agent-native goal is what makes a grail reachable.

## Findings

### 1. Pure functional programming

[observed] Data Parallel Haskell shipped as an add-on for GHC 7.4 with code
vectorisation and multicore execution. Its wiki records that "the
implementation has many limitations and probably also many bugs," including
that vectorised and non-vectorised code cannot mix in one module
([DPH wiki](https://wiki.haskell.org/DPH)). [inferred] It was not carried
forward; no release after GHC 7.4 was found.

[observed] NESL achieved nested data parallelism by flattening, a
transformation that "eliminates nested parallel constructs, introducing flat
parallel (vector) operations in their place" (Blelloch and Sabot 1990, via
[Reppy and Wingerter](https://par.nsf.gov/servlets/purl/10309644)). Futhark
descends from it. It generates CUDA, OpenCL, and HIP from one pipeline, has a
multicore C backend and an ISPC backend for SIMD, and has a WebGPU backend
from a student thesis that reports "major limitations"
([Futhark blog](https://futhark-lang.org/blog/2024-07-17-opencl-cuda-hip.html),
[futhark ispc](https://futhark.readthedocs.io/en/stable/man/futhark-ispc.html),
[thesis](https://futhark-lang.org/student-projects/sebastian-msc-thesis.pdf)).

[observed] The pure languages that care about speed compile to in-place
mutation. Perceus (Koka, PLDI 2021 distinguished paper) does "garbage free
reference counting with reuse" so updates happen in place, framed as
"functional but in-place"
([Perceus](https://www.microsoft.com/en-us/research/publication/perceus-garbage-free-reference-counting-with-reuse/)).
Lean 4's runtime does the same ("Counting Immutable Beans", IFL 2019,
[paper](https://ar5iv.arxiv.org/html/1908.05647),
[Lean reference](https://lean-lang.org/doc/reference/latest/Run-Time-Code/Reference-Counting/)).

[observed] Bend, the language on HVM2, claims "near-ideal speedup" on
massively parallel hardware
([HVM2 README](https://cdn.jsdelivr.net/gh/higherorderco/hvm2@main/README.md)).
In the launch discussion, commenters reported that summing a range on an
RTX 4090 took 1.88 s while a single-threaded C++ loop took 1.7 s, and under
80 ms with vectorization ([HN thread](https://news.ycombinator.com/item?id=40390287)).
Bend's own bitonic sort lists 12.15 s interpreted, 0.96 s compiled to C, and
0.21 s on the 4090 ([bend-lang](https://lib.rs/crates/bend-lang)).

[inferred] Assessment against Fire's goals:

- The reasoning benefit of purity is already planned per function. Effects in
  signatures ([LLP 0001 §3.1](0001-fire-language-design.rfc.md#31-effects-and-capabilities-in-the-type-system))
  and second-class references ([§3.6](0001-fire-language-design.rfc.md#36-simpler-ownership-than-rust))
  give it, and [LLP 0002 A.2](0002-lean-verification.rfc.md#a2-what-to-prove-in-priority-order)
  states it as the purification theorem that licenses extraction to Lean.
  Fire gets referential transparency at the signature while keeping in-place
  mutation inside bodies, which is where Koka and Lean arrive from the other
  direction.
- Pure FP's costs land on goals 2 and 4. Persistent data structures and boxed
  values defeat layout control and SIMD, a GC contradicts the no-runtime Wasm
  target in §4.3, and pointer chasing is the worst case for both caches and
  GPUs.
- "Free parallelism" failed because purity grants permission to parallelize,
  not profit. The obstacles were task granularity, memory layout, allocation,
  and scheduling. Bend is the modern test: it scales, and its absolute
  throughput on a GPU matched one unvectorized CPU core.
- What worked was restricted purity over arrays. The restriction, not the
  purity, is the active ingredient, and Fire can express the restriction as
  an effect-and-shape check on a loop body rather than as a language-wide
  evaluation model.

Recommendation: do not make Fire pure. Keep the checkable per-function purity
LLP 0001 already has and add the array-shaped restriction as a subset.

### 2. Checked data parallelism and GPU targets

[observed] ISPC maps each "program instance" to one SIMD lane, runs a gang of
instances the width of the SIMD unit, and converts branches into masks so
lanes stay in lockstep; Pharr and Mark reported speedups up to 35x on a
four-core system over serial C++
([ispc paper](https://llvm.org/pubs/2012-05-13-InPar-ispc.html)). Fortran
compilers vectorize aggressively because the language has prohibited aliasing
between dummy arguments "since Fortran acquired subroutines and functions in
Fortran II," whereas C needs `restrict`
([Flang aliasing](https://flang.llvm.org/docs/Aliasing.html)).

[observed] Halide separates an algorithm from its schedule (tiling, fusion,
vectorization, parallelism) so changing the schedule never changes the
algorithm ([Halide](https://people.csail.mit.edu/jrk/halide12/)). Exo
(PLDI 2022) moves scheduling out of the compiler into user-level composable
rewrites, with "effect analyses [that] guarantee program equivalence and
memory safety through these transformations"
([Exo](https://cap.csail.mit.edu/sites/default/files/research-pdfs/Exocompilation%20for%20Productive%20Programming%20of%20Hardware%20Accelerators.pdf)).
Reinking's dissertation reports that formalizing Halide "found and corrected
several serious bugs and design flaws"
([dissertation](https://www2.eecs.berkeley.edu/Pubs/TechRpts/2022/EECS-2022-271.html)).

[observed] Mojo writes GPU kernels in the host language
([Mojo GPU manual](https://mojolang.org/docs/manual/gpu/fundamentals.md));
an Oak Ridge study found it "competitive with CUDA and HIP for memory-bound
kernels" on H100 and MI300A, with gaps on atomics and on fast-math
compute-bound kernels ([arXiv 2509.21039](https://arxiv.org/html/2509.21039v1)).
Triton exposes tile-level GPU programming from Python
([Triton](https://github.com/triton-lang/triton)).

[observed] WebGPU, with compute shaders, ships in Chrome since 113, Safari 26
(September 2025), and Firefox 141 on Windows with macOS following
([web.dev, Nov 2025](https://web.dev/blog/webgpu-supported-major-browsers)).
Wasm reaches it through JavaScript: wgpu's browser path builds for
`wasm32-unknown-unknown` and runs wasm-bindgen to generate the glue, and
WebGPU requires a secure context
([wgpu web docs](https://wgpu.rs/doc/wgpu/documentation/platforms/web/index.html)).
Wasm threads need `SharedArrayBuffer`, which browsers hide unless the page is
cross-origin isolated with COOP and COEP headers
([MDN](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/SharedArrayBuffer)).

[inferred] The observation this document exists to record: the Tiger-style
subset in [LLP 0001 §4.1](0001-fire-language-design.rfc.md#41-what-tiger-style-teaches-and-how-a-language-can-enforce-it),
with no recursion, bounded loops, fixed-size types, no allocation after init,
and the `soa` layout of §4.2, is almost exactly the restriction set that GPU
kernel languages and ISPC impose. Fire does not need a kernel sublanguage. It
needs a check that a loop body is inside the subset it already plans.

[inferred] Design sketch, illustrative only:

- A `parallel` loop form over a bounded range. The compiler accepts it when
  the body has no `io`, `alloc`, `nondet`, or `panic` effect, no loop-carried
  dependency, and writes only to disjoint indices or through a declared
  reduction. Otherwise it rejects the loop and names the dependency.
  "Parallel" is a checked property, like `noalloc`, not a hint.
- One subset, four backends: SIMD lanes on CPU in the ISPC model, threads,
  WGSL for WebGPU, and SPIR-V, PTX, or Metal natively. Pilot runs the same
  loop sequentially in debug, so the semantics stay one thing.
- Second-class references supply the Fortran no-alias guarantee everywhere,
  so vectorization needs neither `restrict` nor alias analysis.
- The work is in fusion and data movement, not instruction selection. Without
  fusing adjacent parallel loops a GPU program is memory bound and loses to a
  CPU loop, which is what handwired's own measurements show (finding 3).
  Host-device transfer should be as visible as the boundary tiers in
  [§9.4](0001-fire-language-design.rfc.md#94-the-boundary-is-the-product).
- Scheduling as comptime. Tiling, fusion, and placement expressed as ordinary
  code the compiler runs, with the algorithm untouched, is the Halide and Exo
  split. Exo's equivalence guarantee is the model, and the verified rewrites
  in [LLP 0002 A.3](0002-lean-verification.rfc.md#a3-the-compiler) are where
  Fire could ground it.

[inferred] Why this is a goal 4 result and not a side quest: WebGPU is the one
GPU API in every browser. Fire to Wasm plus WGSL is the only path to massive
compute inside an ordinary web application, and the dispatch glue is one more
thing the `.d.ts` and ESM shim in §9.4 should emit. Wasm threads in the
browser are gated on cross-origin isolation, so the WebGPU path is often the
more deployable of the two.

### 3. Handwired

[observed] Handwired's README opens: "Turn your regular JavaScript code into a
neural net; no training, exact, yet also fully differentiable!" It explains
that "a program's made of if-else, loops, and state. Handwired transforms them
into matrix multiplication + reglu over floats," then collects them "into a
giant matmul, and either run it on JS or WebGPU, for fun"
([README](https://raw.githubusercontent.com/chenglou/handwired/main/README.md)).

[observed] Programs are written by hand as builder code, not translated. The
tutorial: "You don't write the list itself: you write builder code, i.e.
ordinary JavaScript that runs once and appends operations to a `Circuit`, so
nothing in the program branches or loops at runtime"
([tutorial](https://raw.githubusercontent.com/chenglou/handwired/main/docs/tutorial.md)).
The program has four instructions: affine, reglu, boolean, and index read.
Comparisons become relu expressions over declared ranges, for example `a >= b`
is `relu(1 - relu(-D))` on a grid, and "a loop becomes a count, a tree, a
table, or the same work on every item"
([execution model](https://raw.githubusercontent.com/chenglou/handwired/main/docs/execution-model.md),
[patterns](https://raw.githubusercontent.com/chenglou/handwired/main/docs/patterns.md)).
Declared ranges "are promises from the caller, not proofs."

[observed] Measurements, all the author's, on an Apple M5 Max in headless
Chrome: JSON search over 100,000 documents resident on the GPU takes about
5 ms, versus 13 to 14 s for the same compiled program as generated JavaScript.
Against native RegExp, "RegExp on one thread takes 1.5 to 9 times the GPU's
time, and RegExp in 8 workers about the GPU's time." HandwiredOS takes about
2 ms per evaluation on WebGPU and under 0.1 ms on the CPU executor. A
Knuth-Plass paragraph takes 0.47 ms on WebGPU and 0.04 to 0.07 ms as a plain
JavaScript loop. A program of 2.4 million operations builds in about 3 s and
the process reaches 4 to 5 GB
([patterns](https://raw.githubusercontent.com/chenglou/handwired/main/docs/patterns.md)).

[observed] On differentiability: "Backpropagation differentiates the intended
real arithmetic, not literal floating-point rounding," and backpropagation
"throws when a gradient reaches a boolean atom" unless a straight-through
estimator is requested. The README's training ideas are posed as questions
with no reported results. On correctness: "That the two evaluators agree
doesn't show that a program does what the JavaScript it replaces did. Check
that separately against a plain JavaScript reference."

[inferred] What this means for Fire:

- Handwired is two ideas. Replacing branches with arithmetic is predication,
  the if-conversion every GPU and SPMD compiler performs so lanes do not
  diverge; a GPU backend for the parallel subset gets it for free, with the
  fixed-width integer semantics Fire already pins. The second idea, a program
  as a fixed-weight differentiable network, is novel and is not what makes
  the JSON search fast.
- The measurements are the useful part. Irregular work such as regex and
  JSON fits a branch-free kernel and wins when the data stays resident and
  the batch is large. The same machinery loses to the CPU by an order of
  magnitude when the program is many different small pieces of logic
  (HandwiredOS) or when per-item work is tiny. That is the fusion and
  residency argument of finding 2, measured.
- The transform is manual and its correctness is checked per program against
  a JavaScript reference. Fire's form of the same guarantee is the subset
  check plus differential testing of the GPU and Pilot executions of one
  loop, which [LLP 0002 A.1](0002-lean-verification.rfc.md#a1-an-executable-model)
  already proposes for the compiler generally.
- Differentiability is autodiff over IR. Enzyme does it on LLVM IR
  ([Enzyme](https://enzyme.mit.edu/)), and Rust exposes it on nightly as
  `std::autodiff` through an `enzyme` rustup component, still experimental
  ([rustc dev guide](https://rust.googlesource.com/rust-lang/rustc-dev-guide/+show/refs/heads/main/src/autodiff/installation.md)).
  A pure, alias-free IR like Fire's planned one is a markedly easier AD
  target than LLVM IR. It is cheap to keep open and worth a line in the IR
  design; it does not serve the four goals directly.

### 4. Grails by goal

[inferred] Each item names what would change if achieved and where Fire
already stands. "Grail" means a property that would change what programs
people and agents can write, not an incremental improvement.

**Verifiability (goal 1)**

| Grail | What it unlocks | Where Fire stands |
|---|---|---|
| The decidable fragment is the default fragment | Most contracts close by SAT with no human proof effort; "check" is the normal tier and "proof" the exception | [LLP 0002 B.3](0002-lean-verification.rfc.md#b3-the-graded-ladder-with-one-meaning) points here; needs a measured rate, not a claim |
| Deterministic simulation testing as a language feature | Every bug replays from a seed, for every program, with no heroic architecture | In [§3.1](0001-fire-language-design.rfc.md#31-effects-and-capabilities-in-the-type-system) and §3.3; underrated as a goal in its own right |
| Proof-carrying diffs | A change arrives with a machine-checked statement of which public contracts it preserves; the trust primitive for agent fleets | Content-addressed definitions in §3.4 plus cached per-function proofs in [LLP 0002 B.5](0002-lean-verification.rfc.md#b5-budgets-and-operations); not yet named as a product |
| Contract-to-intent fidelity | The one nobody can give you; the contract is the trusted base | Mitigate with many cheap views of one contract: generated tests, examples, differential tests against a reference |

**Performance (goal 2)**

| Grail | What it unlocks | Where Fire stands |
|---|---|---|
| Checked data parallelism | Finding 2: SIMD, threads, and GPUs from one checked subset | The Tiger-style subset exists on paper; the `parallel` check and backends do not |
| Algorithm and schedule separation | Autotuning with correctness fixed; agents search schedules | Comptime in §3.5 is the natural schedule language; Exo is the model |
| Agent optimizes, checker verifies | Superoptimization and schedule search where equivalence is proved, not tested | Unique to Fire's combination of cheap agents and a proof tier in one loop. AlphaDev's small-sort routines entered LLVM's libc++ after exhaustive testing ([DeepMind](https://deepmind.google/blog/alphadev-discovers-faster-sorting-algorithms/)); Alive2 and Souper show translation validation and synthesis at IR level ([Alive2](https://alive2.llvm.org/), [Souper](https://github.com/google/souper)) |
| Resource contracts | Memory, stack, and time bounds as checked properties, so a performance regression is a type error | Static memory budget in §4.1; time bounds need Resource Aware ML style analysis ([RaML](https://raml.co/)), tractable only because of bounded loops and no recursion |

**Build times (goal 3)**

| Grail | What it unlocks | Where Fire stands |
|---|---|---|
| Latency independent of codebase size | Check and test cost scales with the edit, never the repository | Function-level content addressing and Pilot in [§5.3](0001-fire-language-design.rfc.md#53-the-design); name the invariant explicitly |
| Compilation as a pure function | Every compile step deterministic and cacheable, so distribution is free | No build scripts and no proc macros already imply it; the compiler itself as a Fire program with no `io` effect would make it checkable |
| Compiling on the GPU | Lexing, parsing, and dataflow at millions of lines per second | The assessment in [§5.4](0001-fire-language-design.rfc.md#54-parallelism-including-gpus-an-honest-assessment) stands: not doing work beats parallel work |

**TypeScript and browser (goal 4)**

| Grail | What it unlocks | Where Fire stands |
|---|---|---|
| Lossless type projection both ways | A module moves between tiers with no API change | [§9.3](0001-fire-language-design.rfc.md#93-one-type-language-two-execution-models) |
| Verified progressive hardening | Porting a TS module to Fire is a mechanical agent task checked by generated boundary tests against the original | The §9.3 hardening path plus differential testing; not yet specified |
| Fire to WGSL as a browser target | The only route to massive compute in a web app | Finding 2 |
| Compiling TS semantics natively | The anti-grail | [LLP 0003.010](0003.010-vercel-agent-first-language.research.md) lesson 11: scriptc's compute ran several times slower than V8; keep JS on V8 and harden by porting |

### 5. Recommended bets

[inferred] Three directions are reachable, distinctive to Fire, and each pays
into two goals at once.

1. **The checked parallel subset with four backends** (goals 2 and 4). It
   falls out of effects plus Tiger style, and it is the only credible path to
   GPU compute in the browser. First milestone: the `parallel` check and a
   CPU SIMD backend, measured against ISPC on the same loops; WebGPU second.
2. **Agent-driven optimization with checker-confirmed equivalence** (goals 1
   and 2). Schedule search and superoptimization where `bv_decide` or Lean
   confirms equivalence. No other language has cheap proofs and cheap agents
   in the same loop.
3. **Resource contracts** for memory, stack, and time (goals 1 and 2),
   decidable because of the same restrictions.

[inferred] Two mechanisms already in LLP 0001 deserve promotion from
mechanism to goal: deterministic simulation testing and the size-independent
build. Differentiable programming deserves one sentence in the IR design so
nothing precludes it, and no more for now.

## Confidence

[inferred] The handwired account is from its README, tutorial, and two design
documents read directly on 2026-10-20; its numbers are the author's on one
machine and were not reproduced. The Bend comparison is from the launch
discussion and the project's own listing, not a controlled benchmark. The
Data Parallel Haskell conclusion rests on an undated wiki page and the absence
of later releases. WebGPU and Rust autodiff status come from secondary pages
that disagree on exact versions. The central claim, that Fire's Tiger-style
subset coincides with the GPU-kernel restriction set, is analysis of two
documents and has not been tested on code. Nothing here has been reviewed.

## Open questions

- What is the exact grammar of the parallel subset, and which Tiger-style
  restrictions does it need beyond the effect check? Reductions, scatter, and
  nested parallelism are the usual trouble.
- Where does fusion live: a compiler pass, a comptime schedule, or both?
- Is the parallel subset a Phase 1 or Phase 2 item in
  [LLP 0001 Part 8](0001-fire-language-design.rfc.md#part-8-a-pragmatic-path),
  and does it need the C backend or Wasm first?
- Which equivalence checker confirms an agent's optimization at scale: SAT
  over bounded inputs, translation validation, or a Lean proof per rewrite?
- Should resource contracts cover time at all, given that worst-case time
  depends on the target, or only memory and stack?
- Who implements the first measurement, and by when? Until answered, this
  document proposes and binds nothing.

## Sources

- Handwired: [site](https://chenglou.me/handwired/), [README](https://raw.githubusercontent.com/chenglou/handwired/main/README.md), [tutorial](https://raw.githubusercontent.com/chenglou/handwired/main/docs/tutorial.md), [execution model](https://raw.githubusercontent.com/chenglou/handwired/main/docs/execution-model.md), [patterns](https://raw.githubusercontent.com/chenglou/handwired/main/docs/patterns.md)
- [Data Parallel Haskell wiki](https://wiki.haskell.org/DPH)
- [Reppy and Wingerter, Shapes and Flattening (NESL lineage)](https://par.nsf.gov/servlets/purl/10309644)
- Futhark: [OpenCL, CUDA, and HIP backends](https://futhark-lang.org/blog/2024-07-17-opencl-cuda-hip.html), [futhark ispc](https://futhark.readthedocs.io/en/stable/man/futhark-ispc.html), [WebGPU thesis](https://futhark-lang.org/student-projects/sebastian-msc-thesis.pdf)
- [Perceus](https://www.microsoft.com/en-us/research/publication/perceus-garbage-free-reference-counting-with-reuse/), [Counting Immutable Beans](https://ar5iv.arxiv.org/html/1908.05647), [Lean reference counting](https://lean-lang.org/doc/reference/latest/Run-Time-Code/Reference-Counting/)
- Bend and HVM2: [HVM2 README](https://cdn.jsdelivr.net/gh/higherorderco/hvm2@main/README.md), [launch discussion](https://news.ycombinator.com/item?id=40390287), [bend-lang listing](https://lib.rs/crates/bend-lang)
- [ispc: A SPMD Compiler for High-Performance CPU Programming](https://llvm.org/pubs/2012-05-13-InPar-ispc.html)
- [Aliasing in Fortran (Flang)](https://flang.llvm.org/docs/Aliasing.html)
- [Halide](https://people.csail.mit.edu/jrk/halide12/), [Exocompilation (PLDI 2022)](https://cap.csail.mit.edu/sites/default/files/research-pdfs/Exocompilation%20for%20Productive%20Programming%20of%20Hardware%20Accelerators.pdf), [Reinking, User-Schedulable Languages](https://www2.eecs.berkeley.edu/Pubs/TechRpts/2022/EECS-2022-271.html)
- [Mojo GPU manual](https://mojolang.org/docs/manual/gpu/fundamentals.md), [Oak Ridge Mojo study](https://arxiv.org/html/2509.21039v1), [Triton](https://github.com/triton-lang/triton)
- [WebGPU is now supported in major browsers (web.dev)](https://web.dev/blog/webgpu-supported-major-browsers), [wgpu web platform docs](https://wgpu.rs/doc/wgpu/documentation/platforms/web/index.html), [SharedArrayBuffer (MDN)](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/SharedArrayBuffer)
- [Enzyme](https://enzyme.mit.edu/), [rustc dev guide: autodiff installation](https://rust.googlesource.com/rust-lang/rustc-dev-guide/+show/refs/heads/main/src/autodiff/installation.md)
- [AlphaDev (DeepMind)](https://deepmind.google/blog/alphadev-discovers-faster-sorting-algorithms/), [Alive2](https://alive2.llvm.org/), [Souper](https://github.com/google/souper), [Resource Aware ML](https://raml.co/)
