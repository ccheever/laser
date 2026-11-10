<a id="llp-0010-hand-tuned-speed-with-proofs-on-cpus-and-gpus"></a>

# LLP 0010: Hand-tuned speed with proofs, on CPUs and GPUs

**Type:** RFC
**Status:** Draft
**Systems:** Language, Compiler, Pilot, Interop
**Author:** Claude (Opus 5.5), requested by ccheever
**Date:** 2026-10-27
**Revision:** Claude (Opus 5.5), 2026-10-27, after two panel passes (GPT, Claude, xAI; §11). Pass 1: no general CPU backend of our own; C/LLVM for speed beside the certified fragment backend; scoring against the strongest Rust on product paths; the ratchet as search over schedules of certified passes; T1 split into check-removing proofs and mandatory GPU launch conditions; the GPU phase narrowed to bulk operations in MSL. Pass 2: the answer to "faster than Rust" restated as reaching the hand-tuned ceiling with proofs at lower cost, and the title changed to match; every speed figure reported with its proof tier; the GPU gate changed to parity with the hand-fused arm plus checked guarantees; GPU float results moved to the trusted base; GPU primitives built from bulk passes so the shared theorem covers them; the checker experiment given an expressiveness gap, a fixed pass set and kernels of different shape; T1 automation measured first; matrix-shaped GPU work raised as a decision; goal order no longer split. Then, the same day, ccheever answered decision 6 ("i think we might need a tile compiler"), named local inference in Exposé as the consumer, and accepted the panel's recommendations for decisions 1–5 (§9; route (b)'s stop was later overridden). A tile compiler was added, then reviewed by its own panel (§11.3). The panel advised deferring it behind a measured trigger; ccheever overrode that ("let's build the tile compiler now"), and §5.7.6 is the build plan. On 2026-10-28 all 24 build items landed; §5.7.7 records the results, the review findings and what remains open against §5.7.5.
**Related:** LLP 0000.000 (the five goals), LLP 0001.013 (GPU computation, the covering design for device contracts), LLP 0001.001 (variants), LLP 0002.000 and LLP 0002.001 (verification, `laser prove`), LLP 0002.003 and LLP 0002.003.001 (the validated backend and its measurements), LLP 0003.013 (Mojo), LLP 0003.015 (LLVM and MLIR), LLP 0003.048 (Bend), LLP 0006.033 (device memory), LLP 0009 (the verified core), [NOT-DOING](../rules/NOT-DOING.md). Reviews: pass 1 [input](reviews/0010-faster-than-rust-cpu-and-gpu.panel-input.md), [GPT](reviews/0010-faster-than-rust-cpu-and-gpu.astra.md), [Claude](reviews/0010-faster-than-rust-cpu-and-gpu.fable.md), [xAI](reviews/0010-faster-than-rust-cpu-and-gpu.grok.md); pass 2 [input](reviews/0010-faster-than-rust-cpu-and-gpu.pass2.panel-input.md), [GPT](reviews/0010-faster-than-rust-cpu-and-gpu.pass2.astra.md), [Claude](reviews/0010-faster-than-rust-cpu-and-gpu.pass2.fable.md), [xAI](reviews/0010-faster-than-rust-cpu-and-gpu.pass2.grok.md).

## Summary

[confirmed] ccheever, 2026-10-27, in conversation, after a status report on
the lexer showcase: "if being faster than rust is our most important goal
here, is there a path to that? what if we just wanted to focus on that, how
would we approach it?" Then: "if we made it faster than rust with 'provable
when you need it' in place, could we work towards making provable-by-default
or something like that? or is there naturally a lot of tension there?" Then:
"i think a lot more work will move to GPUs. does this language support that
in a first class way? can it? ... send all your thoughts to the panel and
write up an RFC". ccheever framed speed-first as a question, not a decision.

[inferred] **The answers, after two panel passes.**

- **Faster than Rust?** Faster than *idiomatic* Rust on fragment-shaped
  code: plausible, and one lexer image already gets there unproved. Faster
  than the *strongest* Rust (hand-tuned, built with LTO and PGO, with
  hand-fused shaders): there is no structural path. Hand-tuned code is the
  ceiling for every compiler. Laser's path is to **reach that ceiling with
  proofs attached, in far fewer agent-hours**. The proved UTF-8 validator
  already does, at simdutf parity (Claude and GPT seats, pass 2).
- **Provable by default?** Source safety proofs (T1) can be the default
  now and pay for themselves by deleting checks. Image proofs (T2) can
  become the default only if an experiment shows two things are small:
  the cost of certificates, and the gap between images the certified
  passes can express and the best images free search finds. Until then
  T2 stays optional, and every speed figure states its proof tier.
- **GPUs first class?** Not today. No Laser program has run on a GPU.
  But Laser can support them more naturally than Rust for *bulk-shaped*
  work, because GPU kernels already obey the fragment's restrictions.
  *Matrix-shaped* work, where the hard part is tiling and matrix units,
  needs a tile compiler that NOT-DOING currently excludes. ccheever
  answered decision 6 with "i think we might need a tile compiler". The
  panel then reviewed that and recommended deferring it behind a measured
  trigger. ccheever overrode the deferral ("let's build the tile compiler
  now"), so it is being built now, for local inference in Exposé (§5.7).

[inferred] **The plan.**

1. **The bar.** One hot path each from exact2, snapback4 and Exposé, plus
   fragment kernels and Exact's SVG filter pipeline. Each is scored against
   the best-crate and hand-tuned Rust arms, all built with LTO and PGO.
   Each path is marked in or out of the fragment.
2. **CPU.** No general backend of our own. The speed path is the existing
   C emitter, passing on facts Rust cannot state, through clang/LLVM. The
   existing certified fragment backend stays, and the two paths are
   compared on equal inputs.
3. **Proof.** T1 by default, after first measuring how many hot checks
   automation removes unaided. T2 behind a priced experiment on two
   kernels of different shape.
4. **GPU.** Metal. Bulk operations emitted as MSL, with fusion and
   residency. Scan and reductions are built as multi-pass compositions of
   bulk operations, so that one shared theorem covers them. Disjointness
   is checked before launch. Laser's lowerer, the vendor compiler and GPU
   float results are trusted. Success is parity with the hand-fused Metal
   arm plus guarantees that arm cannot state.
5. **Matrix work, for local inference in Exposé** (§5.7):
   - First run the model through MLX or llama.cpp kernels and profile it.
   - Then build decode primitives as checked MSL templates with bit-exact
     dequantization, and plan fusion across the model's graph with checked
     legality.
   - Build the tile compiler now, at ccheever's direction: a small tile IR
     of our own with searched schedules and no heuristic optimizer. The
     build plan is §5.7.6.

[inferred] The panel converged on keeping LLP 0000.000's goal order, and
ccheever accepted the panel's recommendations for decisions 1–5 (§9). Under
that order the headline is the distance to the hand-tuned ceiling, with
the proof tier attached, and agent-hours as the cost. Speed against Rust
on product paths is a floor, not the headline.

## 1. Where we are

### 1.1 CPU speed

[observed] On the exact2 lexer (LLP 0002.003 §S0, Studio A), time
relative to hand-written NEON (arm (b)): idiomatic Rust 1.85×, Laser's C
output through `clang -O3` (arm (c)) 1.89×, on `dev-accepted.cat`. On the
per-file geometric mean Rust is ahead, 2.02× against 2.29×. The Rust arm
was not built with PGO.

[observed] Relative to arm (c) (LLP 0002.003.001), with each image's proof
tier (§4.2):

| Image | × arm (c), dev | Tier |
|---|---:|---|
| proved V2 (§4) | 2.80–2.81 | T2 |
| proved inline, route (b) layer 1 (§7.7) | 2.50–2.51 | T2 |
| unproved promotion preview (§7.7) | 1.80 | T0 |
| unproved `parity-ranges` + profile-guided layout (§7.5) | 1.14 | T0 |
| unproved register state + layout, `tables-scavenge` (§7.4) | **0.95** | T0 |

[observed] The proved UTF-8 validator's words (T2) run at 0.992–1.003×
simdutf; Rust's `std::str::from_utf8` runs at 3.94–5.27× simdutf
(LLP 0002.003, UTF-8 table).

[inferred] The 0.95× image is one program on one concatenated input,
after an S4 search that spent tens of agent-hours on it. Projected onto the
per-file mean, it would sit near 2.18× NEON against Rust's 2.02× (Claude
seat). Its speed came from unproved image changes (layout and register
state), not from deleted checks. Among the lexer images, the fast one is
T0 and the proved ones are 2.5–2.8× behind. UTF-8 is the one program where
the fast image is the proved one.

### 1.2 GPUs

[observed] LLP 0001.013 (Draft) designs checked parallel computation
regions. The design covers:
- bulk operations with compiler-visible meaning;
- eligibility derived through callees;
- shared reads and disjoint writes;
- placement and completion-owned leases;
- three numerical contracts;
- failure at the computation boundary;
- strategies kept separate from algorithms.

Its §7 experiments ran a C++/Metal demonstrator and Exact's production SVG
filter shader on the M5 and Studio B:
- Fused resident GPU execution tied the best CPU control on the M5, and was
  about 1.5× faster at 1080p on Studio B.
- Small images favored the CPU.
- Keeping intermediates on the device cut host-to-host time 1.6–2.2×.
- Both GPUs flushed a subnormal sum to zero despite safe math settings.

[observed] Bend (LLP 0003.048 §5) runs uniform work 52–67× faster on the
GPU than one CPU thread, and loses divergent work to 16 CPU threads.

[observed] No Laser source has been lowered to a GPU. NOT-DOING lists "GPU
compiler" and "a general-purpose compiler backend of our own" as not being
built. The validated backend (LLP 0002.003) targets Arm64 CPU words only.

## 2. What to measure

[inferred] Three rules:

- **Score against the strongest Rust.** A mean against idiomatic Rust is
  hollow: `std::str::from_utf8` is 4–5× behind simdutf (xAI seat). Three
  levers are available to Rust through build flags: no-alias through
  `&mut`, a closed world through LTO with one codegen unit, and PGO (Claude
  seat). Every Rust arm is built with all three. Hand-tuned Rust also
  removes checks with `unsafe`, so against that arm, deleting checks by
  proof is a safety lever, not a speed lever (Claude seat, pass 2).
- **Measure product hot paths.** One path each from exact2, snapback4 and
  Exposé, plus the SVG filter pipeline and the existing fragment kernels.
  Each is marked in-fragment or not.
- **Keep two numbers apart.**
  - *The thesis number:* on in-fragment kernels and GPU pipelines, the
    distance to the hand-tuned arm, reported **at each proof tier
    reached**, with the agent-hours spent. UTF-8: 1.0× at T2. Lexer:
    0.95× arm (c) at T0 and 2.5× at T2, an open gap (xAI seat, pass 2).
  - *The floor:* whole programs through the C path must not be slower
    than Rust with LTO and PGO. Paths outside the fragment count toward
    the floor only. They do not enter the thesis number, and they do not
    expand the fragment for free.

| Program | Arms | CPU or GPU | Fragment |
|---|---|---|---|
| exact2 lexer | Existing arms (a), (b), (c) | CPU | in |
| UTF-8 validation | std, simdutf | CPU | in |
| JSON parse, the planned second program | serde_json, simdjson | CPU | to be determined |
| A snapback4 hot path | To be chosen from a profile | CPU | to be determined |
| An Exposé hot path | To be chosen from a profile | CPU | to be determined |
| Exact's SVG filter pipeline | Existing Metal, Rust and Core Image arms (LLP 0001.013 §7.1) | GPU | in |

[inferred] For GPU programs the comparison is end to end, as LLP 0001.013
§3 requires. The hand-tuned arm is a hand-fused, resident Metal pipeline.
Speed against an unfused Rust plus shader route is reported as a secondary
product number, because that is what ships today. Rust's own GPU route
mostly means kernels written in another language (WGSL, MSL or CUDA C++)
behind `wgpu` or vendor bindings. That characterization is the author's
knowledge as of mid-2026, not inspected for this document.

## 3. What Laser can offer that Rust cannot

[inferred] The narrowness that makes verification cheap also makes
optimization easier, but only some levers are Laser's alone:

| Lever | Laser's alone? | Basis |
|---|---|---|
| Checks deleted by proof | Against idiomatic Rust, yes; against hand-tuned `unsafe` Rust it buys safety, not speed | At `-O3`, clang kept 230 outlined trap stubs in the lexer that proved bounds would delete (LLP 0002.003 §S0 reviews) |
| Search against a checkable reference | Partly: agents can tune Rust too, as arm (b) shows | The S4 search; what is Laser's is that the result arrives proved |
| Fused, resident data parallelism in one language | Yes, against Rust's separate shader languages and hand-written host glue | LLP 0001.013 §7: residency 1.6–2.2× |
| No aliasing, closed world | No: `&mut` and LTO | Register-state images ran fewer instructions than clang (§7.3) |
| Profile-guided layout | No: PGO | Layout took the best image from 1.20× to 0.95× (§7.4) |

[inferred] The differentiated claim is therefore **"hand-tuned speed that
arrives with a proof, in fewer agent-hours"**, not "faster than Rust
everywhere". Without the proofs, Laser is a smaller Mojo (Claude seat).

## 4. Proof as a ratchet

### 4.1 Two kinds of proof, two different costs

[inferred] There are two kinds of proof.
- *Source proofs* show that the program has properties of its own: no
  traps, bounds hold, writes are disjoint, outputs are correct.
- *Image proofs* show that the machine code refines the program.

Source proofs rarely conflict with speed, and often fund it. Nearly all
the tension is in image proofs, because every optimization changes the
code and must be justified.

### 4.2 Four tiers

| Tier | Meaning | Default? |
|---|---|---|
| T0 Checked | The checker accepts it; tests and differential checks pass | Always |
| T1 Safe by theorem | Two kinds of obligation; see below | Default, once phase 0 measures its automation |
| T2 Image certified | A certified fragment kernel: its shipped words carry a checked refinement certificate | Optional, with its gap published, until phase 3 prices it |
| T3 Functional | The program meets a stated specification | Opt in |

[inferred] T1 has two kinds of obligation (GPT seat):

- **Check-removing proofs: bounds and arithmetic.** If a proof fails, the
  check stays and the build still succeeds. Each residual check is
  reported, so proof effort can follow the profile.
- **Mandatory conditions: race freedom and barrier participation on the
  GPU.** These have no sound runtime check. A race cannot be undone after
  execution, and trapping one lane can strand a barrier. They must be
  established before launch, either structurally or by a pre-launch check.
  Otherwise the operation runs on a CPU strategy or is rejected.

[inferred] **T1 is on the critical path** (Claude seat, pass 2). Every
Laser-specific speed claim depends on checks being deleted without a
campaign. The existing proofs were Lean campaigns measured in agent-hours,
and `laser prove` is opt-in (LLP 0002.001). Phase 0 therefore measures,
before phase 1 depends on it, what fraction of hot checks automation
removes unaided on the lexer, UTF-8 and the chosen product paths. That
number decides what phase 1 is:
- if automation removes most hot checks, phase 1 emits those facts to
  clang;
- if it does not, phase 1 builds the prover first.

### 4.3 Certificates and schedules

[inferred] Proving each optimization pass once, as CompCert does, is
expensive, and such compilers have historically lagged optimizing ones:
CompCert runs at roughly `gcc -O1`. Translation validation per build scales
better, but its economics are unmeasured here. A certificate can hold as
much program-specific work as the proof it replaces, and certified regions
must compose (GPT seat).

[inferred] The design follows five rules:

1. **Search schedules over a fixed pass set.** The optimizations are
   certified passes with parameters: inlining decisions, register-state
   promotion, unrolling, tiling and block layout. Agents search those
   parameters, and the frozen IR and Pilot remain the reference (Claude
   seat).
2. **Free search feeds the pass set but does not join it.** One-off wins
   from searching code, like the 0.95× image, stay labeled T0
   specializations outside the language claim. A transformation becomes a
   candidate pass only after the same uncertified transformation has won on
   two kernels of different shape (xAI seat, both passes).
3. **The schedule language has a stop rule.** A schedule language rich
   enough to express arbitrary register allocation and instruction
   selection is a general backend, which §4.4 rules out (xAI seat, pass 2).
   The pass set grows only through rule 2. Anything it cannot express
   stays on the C path.
4. **Price before promising.** Phase 3 certifies a fixed set of two
   interacting transformations. The first is block layout, whose permutation
   checker exists from the layout pilot; the second is inlining or
   promotion. The two kernels must differ in shape: the lexer, and JSON or
   a decompressor rather than UTF-8, which is another bounded byte-stream
   classifier (xAI seat, pass 2). Phase 3 measures two numbers:
   - **Certification cost:** the time to build certificates and to check
     them, and replay time and memory.
   - **Expressiveness gap:** on both kernels, the best image the schedule
     can express against the best image free search finds, at equal inputs
     (Claude seat, pass 2).

   T2 becomes a default only if both numbers are small and falling. If the
   cost is low but the gap is large, T2 stays optional permanently.
5. **Measure whole kernels.** The ratchet's metric is whole certified
   fragment kernels, with their trust boundaries listed, not a fraction of
   instructions (GPT seat).

### 4.4 Two CPU paths, not a new backend

[inferred] All three seats rejected a general CPU backend of our own.
The position:

- **Speed path:** the existing C emitter, extended to pass on proved
  bounds, no-alias and closed-world facts, through clang/LLVM with PGO.
  Whole programs take this path, including code outside the fragment.
- **Certified path:** the existing Arm64 lowering of LLP 0002.003, for
  fragment kernels, gaining passes only under §4.3.
- **Comparison:** both paths run on equal optimization inputs: the same
  specialization, check removal and profile. The existing 0.95× result does
  not separate backend quality from those inputs (GPT seat).
- **A possible end state:** if clang, given those facts and a profile,
  ties the fragment lowering, the certified path can become validation of
  clang's output for fragment kernels rather than a code generator (Claude
  seat, pass 2; GPT seat, pass 1). Phase 3 can test that route beside our
  own lowering.

### 4.5 Where the tension stays

[inferred]

- **The certification tax may cancel the win.** If certified code trails
  uncertified code by 5–20% on tuned kernels, a certified lexer image would
  land near 1.0–1.2× idiomatic Rust (xAI seat). Hence every figure states
  its tier.
- **New features** (general pointers, concurrency, a memory model, foreign
  calls) each cost semantics work. Until it is paid, they stay on the C
  path behind a labeled boundary, like Rust's `unsafe`.
- **Certification cost.** Kernel replays took 1.5–2.6 hours and about 67 GB
  (LLP 0002.003.001 §4). For T2 to be the default, checking must become
  10–100× cheaper, replay must become incremental, or both. It would run
  asynchronously, per the 60-second rule. Started 2026-11-02 in
  [LLP 0010.002](0010.002-cheap-checking.plan.md).

## 5. GPUs first class

### 5.1 Why the fragment fits bulk work

[inferred] A GPU kernel has no heap allocation, no recursion, no dynamic
dispatch, fixed data layouts and bounded loops. Those are the fragment
restrictions of LLP 0002.003, accepted there to keep verification cheap.
On a GPU they are not a Laser choice but the hardware's. Growing the
language toward general pointers costs proof machinery. Growing it toward
bulk GPU kernels mostly does not.

[inferred] This holds for bulk-shaped work: maps, stencils, gathers,
scatters and reductions. It does not hold for matrix-shaped work, where
the difficulty is tiling, data layout, pipelining and matrix units. Mojo
and Triton have years of work there, and Laser has none (Claude seat,
pass 2).

### 5.2 Bulk operations first

[inferred] Phase 2 builds only **bulk operations** (LLP 0001.013 §2.1):
- map, stencil and gather;
- scatter with checked disjoint destinations or a declared combine;
- the primitives of §5.4.

They lower to parameterized MSL templates, with fusion between adjacent
operations and residency across stages under LLP 0001.013's host
contracts. The SVG filter pipeline is stencils, elementwise maps and
reductions (Claude seat).

[inferred] An illustrative shape, not proposed syntax:

```text
fn blur_row(src: Grid<f32>, dst: GridMut<f32>, k: Kernel5)
  parallel over (y, x) in dst.extent      // bulk operation, serial meaning
  writes dst[y, x]                        // injective index map: disjoint
  reads  src[y, x-2 .. x+2] clamped       // bounds proved from the clamp
= k.apply(src.window(y, x))
```

[inferred] **Tile kernels** (a Triton-like middle end) are a GPU compiler,
added in §5.7 after decision 6. **SIMT thread-level code** in the style
of CUDA C++ is not a planned surface.

### 5.3 What the meaning covers, and floats

[inferred] Every bulk operation has a serial meaning: running its
iterations in order. "Where it runs does not change the result" holds for
the **structural** behavior: which elements are written, bounds,
disjointness, integer arithmetic and the reduction tree.

[inferred] It does not hold for **GPU floating-point results** (xAI seat,
pass 2). LLP 0001.013 §7 observed both GPUs flushing a subnormal sum to
zero under safe math settings. That is the device departing from the mode
it was asked for. The closed vendor compiler can also contract, reassociate
or flush differently as fusion and occupancy change. Teaching Pilot to
flush would reproduce one observed departure and bind nothing. So:

- **GPU float results are in the trusted base**, as a version-pinned
  envelope checked on the device against Pilot's reference, next to the
  lowerer and the vendor toolchain.
- **Schedules are scored on device runs**, not on Pilot's arithmetic.
- **A float contract enters a kernel's meaning** only after a recorded
  corpus is stable across the schedules and compiler versions that ship.
- **A CPU fallback must meet the kernel's declared envelope.** LLP 0001.013
  §7.1's 17×13 counterexample stays a fixture.

### 5.4 What is proved on the GPU, and what is trusted

[inferred] Proved at source:

- **Bounds** for every index, by the CPU machinery.
- **Disjoint writes:** the write index map is injective over the iteration
  space. For affine maps this is linear arithmetic, which Lean's `omega`
  decides. This is a mandatory launch condition (§4.2).
- **Parallel equals serial, for independent operations.** One generic
  theorem, proved once: a race-free bulk operation whose iterations do not
  read each other's writes produces the serial meaning under any
  interleaving, structurally. Per-kernel checks of this kind have prior art
  (GPUVerify, Faial); the shared theorem is the reusable part.
- **Primitives as compositions.** In phase 2, scan and reductions are
  built as multi-pass compositions of bulk operations over global memory: a
  pairwise tree reduction over logarithmically many passes, and a
  Hillis–Steele scan. The shared theorem and one Lean proof of each
  composition then cover them, with no barriers and no new trust (Claude
  seat, pass 2). This costs speed; the SVG pipeline's reductions are small
  enough to pay it. Sort and compaction follow the same route or wait.
- **Schedule legality.** Fusion changes dependencies between stages. A
  fusion is applied only when its legality is checked; otherwise it is
  listed as trusted.

[inferred] Trusted, and named in the trusted-base report with versions:

- **Laser's shader lowerer** (GPT seat), until it is validated.
- **The vendor shader compiler and driver.** Apple's GPU ISA and NVIDIA's
  SASS are undocumented, and `ptxas` and the Metal compiler are closed
  optimizers. **T2 does not exist on the GPU.**
- **GPU float results** (§5.3).
- **Any faster hand-written MSL primitive** (a threadgroup scan, for
  example) that replaces a composition. It is a trusted implementation
  with a Lean-stated specification, until a minimal threadgroup-and-barrier
  IR exists to check it. That IR would be the first slice of a tile surface.

### 5.5 Targets

[inferred] Metal first, which all three seats chose in both passes: the
fleet and the products' primary hardware are Apple Silicon, and LLP
0001.013's consumer evidence is on Metal. WGSL or SPIR-V and PTX come
later and need no decision now.

### 5.6 Host side

[inferred] Unchanged from LLP 0001.013 §§2.3–2.6 and LLP 0006.033. That
covers placement, resident pipelines, completion-owned leases, bounded
admission, failure at the boundary and inspectable plans. This RFC adds
the kernel path those contracts were waiting for.

### 5.7 Matrix work and the tile compiler

[confirmed] ccheever, 2026-10-27, answering decision 6 after the panel's
second pass: "i think we might need a tile compiler". Then: "local model
inference for expose seems reasonable", and "have the panel review the
tile section". [inferred] The panel reviewed a first version of this
section that committed to building a tile compiler (§11.3). All three seats
recommended **deferring the full compiler and gating it on measured product
evidence** (GPT 0.89, xAI 0.81, Claude 0.70). This section is the revision.
[confirmed] ccheever, 2026-10-27, after reading the panel's result: "let's
build the tile compiler now". [inferred] This overrides the deferral and
removes step 5's trigger in §5.7.3. Everything else the panel asked for
still governs the build: the end-to-end gate (§5.7.5), the design
constraints (§5.7.4), and checking the code that ships. The build plan is
§5.7.6.

#### 5.7.1 The product: local inference in Exposé

[inferred] Local inference of a language model has two regimes, and they
stress different hardware:

- **Prefill** processes the whole prompt at once. It is matrix-matrix
  work and is bound by compute. Matrix units and tiling decide its speed.
- **Decode** produces one token at a time. With a batch of one it is
  matrix-vector work over weights quantized to 4 or 8 bits, and is bound by
  memory bandwidth. Matrix units barely matter.

[inferred] Decode usually dominates interactive latency. Long prompts,
such as an agent's tool outputs, can make prefill dominate instead, and
long-prompt prefill is a known weakness of Apple Silicon (Claude seat).
Phase 0 measures the split on Exposé's chosen model before anything is
built for it.

[inferred] **Decode is not bulk-shaped** (Claude seat, checked). A
quantized matrix-vector product is a reduction along K. If each thread
computes one output row, adjacent threads read addresses K apart, so the
loads do not coalesce. §5.4's multi-pass reductions over global memory
multiply exactly the traffic decode is bound by. Fast implementations
assign a SIMD group to each row, or to a few rows, and reduce within the
group with SIMD-group sums and staged loads. That is the threadgroup and
SIMD surface §5.4 deferred, not phase 2's bulk operations. The draft's
claim that bulk operations reach much of decode is withdrawn.

#### 5.7.2 What Laser offers on inference

[inferred] On individual matrix kernels, nearly everything that decides
speed is trusted: the vendor compiler, the matrix-unit rounding and the
float envelope. Only the structural facts are proved: tile disjointness and
barrier uniformity, which hand-tuned libraries also satisfy. At kernel
level, a binding to MLX or MPS reaches the ceiling for the cost of a
binding (all three seats). Laser's differentiated levers are elsewhere:

- **Checked fusion across the model's graph.** llama.cpp hand-fuses
  dequantization, the product, normalization, residual, activation and
  attention into a few launches. Laser can plan that fusion in one
  language and check that each fusion is legal across the operation graph.
  A foreign boundary allows neither (Claude seat).
- **Bit-exact dequantization.** Unpacking each quantization format is
  integer work inside the fragment. A silent bug there loses model quality
  without failing a test. Proving it against a specification is cheap and
  valuable (Claude seat).
- **Residency and one host plan** under LLP 0001.013's contracts.

#### 5.7.3 The path

[inferred] Five steps, each gated on the one before:

1. **Baseline through bindings.** Run Exposé's chosen model through MLX
   or llama.cpp kernels, called from Laser behind typed resource adapters
   (LLP 0001.013 §7.2). Measure tokens per second for prefill and decode,
   and profile where the time goes.
2. **Decode primitives.** The quantized matrix-vector product with fused
   dequantization, and attention over the KV cache with a split-KV
   combine. Each is a parameterized MSL template using SIMD-group
   reductions and threadgroup staging. It is a named primitive with a
   Lean-stated specification, which §5.4 allows. Dequantization is proved
   bit-exact. Each primitive replaces its bound kernel only when it matches
   it on the profiled shapes.
3. **The structured pattern checker.** Templates emit code in one frozen
   pattern: fixed pipeline depth, uniform barriers and affine threadgroup
   indices. A checker validates race freedom and barrier uniformity on
   **the code that ships**, after every schedule choice, not before
   optimization (xAI seat). A kernel that needs a pattern outside the
   checker stays a trusted, named primitive.
4. **Checked fusion.** Fusion plans over the model's operation graph,
   checked for legality, with each fused kernel built from the primitives
   above. The gate is end-to-end decode and prefill in tokens per second,
   with the guarantees delivered and the agent-hours spent (GPT and Claude
   seats).
5. **The tile compiler, only on a trigger.** It is opened when the
   profile finds a kernel on the measured critical path that loses a
   needed fusion if it stays a foreign call, or that the templates cannot
   express without growing a scheduler (xAI and GPT seats).

#### 5.7.4 If the tile compiler is built

[inferred] The panel's design constraints, recorded now so the trigger
does not reopen them:

- **The source model.** One program per output tile, using whole-tile
  operations: load, store, elementwise operations, axis reductions and
  matrix products with a declared accumulator. Disjointness holds by
  construction, and Pilot runs each tile as plain array arithmetic (Claude
  seat: the right abstraction).
- **What it cannot express, and the escape.** Fused attention carries an
  ordered online-softmax state across KV tiles. Split-K and persistent
  programs give one output tile several writers. None of these fit the
  output-stationary model. Each enters as a named primitive with its own
  proof against a reference, the route §5.4 uses for scan. It is not
  admitted through a general scheduler (xAI seat).
- **No heuristic optimizer.** Tile sizes, SIMD mapping, staging depth,
  layouts and pipeline depth are schedule parameters. Agents search them
  on the device, and the pattern checker validates every candidate.
  Because the product's shapes are fixed at build time, the compiler can
  specialize completely, and an autoscheduler's generality is not needed
  (Claude seat; §4.3).
- **The interface is separate from the optimizer.** The source tile
  operations and the validation IR get small Lean semantics. Whatever
  lowers between them, our own or MLIR, stays trusted for functional
  preservation until a refinement validator exists. Race and barrier
  checks do not establish that the matrix computation is preserved (GPT
  seat).
- **Matrix units through vendor primitives.** As far as the panel knows,
  without inspection, Apple's matrix hardware is reachable only through
  shading-language primitives: SIMD-group matrix operations, and Metal 4's
  tensor operations, which are the route to the M5's per-core neural
  accelerators. There is no layout or instruction-level control beneath
  them. A tile compiler can choose only how tiles are staged around them
  (Claude seat). Phase 0 pins this.
- **The IR choice.** A small tile IR of our own, emitting MSL, was
  preferred by all three seats (Claude 0.75, xAI 0.68, GPT 0.65).
  Upstream MLIR does not emit Metal, and its value is tiling machinery that
  the two constraints above make unnecessary. No existing tile compiler
  has a mature Metal path.
- **The evidence for the choice.** One generic matrix multiplication
  cannot decide the IR (all three seats). Instead:
  - write the matrix multiplication by hand in MSL with Apple's primitive
    at the model's shapes, and compare it with MPS and MLX;
  - add one fused operation from the profile that exercises cooperative
    reduction and staged storage reuse (GPT seat).

  If the hand-written kernel cannot reach MPS, no MSL route can, and
  matrix work stays bound to MPS whatever the IR.

#### 5.7.5 The bar

[inferred] End to end, on Exposé's chosen model:
- decode and prefill tokens per second against MLX and llama.cpp;
- the guarantees delivered: bit-exact dequantization, checked fusion
  legality, and the pattern-checked kernels;
- agent-hours.

Kernel-level comparisons with MPS, MLX and llama.cpp are diagnostics, not
gates. Results under a tile kernel's float envelope are checked for token
agreement on a fixed prompt corpus (xAI seat). If Exposé does not value
the guarantees, the right answer is to bind MLX and stop (Claude seat).

#### 5.7.6 Build plan

[inferred] **Implementer:** the orchestrating agent in session laser-d1
(Claude Opus 5.5). Implementation runs in codex lanes on Studio B, an M5
Ultra with Metal 4. **Start:** 2026-10-28. Studio A stays reserved for the
lexer's official timings, and official GPU timings are taken on a quiet
machine and recorded with the machine's load. The code is a new
zero-dependency workspace crate, `crates/laser-tile`. It emits MSL and a
small Objective-C host driver, compiles both with the system toolchain,
and runs them, the way `laser-native` emits C. Laser source syntax for
tiles comes after the IR works; until then kernels are written in the
IR's text form.

| Milestone | Items (each checkable) | Depends on |
|---|---|---|
| TC0 Pins and bar | (1) Metal and MSL inventory on this SDK and GPU: SIMD-group matrix operations, Metal Performance Primitives tensor operations, bf16; (2) model shapes fixed for a Llama-3.2-1B-class model with synthetic weights and one 4-bit block format; (3) MPS GEMM and a hand-written SIMD-group-matrix MSL GEMM timed at those shapes; (4) MLX and llama.cpp arms installed, pinned and timed | — |
| TC1 Tile IR | (1) data model and text form; (2) reference interpreter with f32, f16, bf16 and integer semantics; (3) structural validator: shapes, one program per output tile, edge-tile bounds; (4) tests | — |
| TC2 Emitter and driver | (1) MSL emitter for elementwise, reduction and matrix-product tiles with schedule parameters; (2) host driver: buffers, dispatch, device timing; (3) differential runs against the reference under a declared envelope; (4) a `laser tile` command | TC1 |
| TC3 Pattern checker | (1) the threadgroup-and-barrier IR as the emitter's last stage; (2) a race and barrier-uniformity checker; (3) run on every emitted kernel, with negative tests | TC2 |
| TC4 Inference kernels | (1) 4-bit matrix-vector product with fused dequantization; (2) fp16 GEMM through SIMD-group matrix operations; (3) decode attention with a split-KV combine, as a named primitive; (4) on-device schedule search | TC2, TC3 |
| TC5 Lean | (1) Lean semantics of the tile operations; (2) bit-exact dequantization proof; (3) output-tile disjointness theorem | TC1 |
| TC6 End to end | (1) one fused transformer layer for decode and prefill; (2) tokens per second for that layer against MLX and llama.cpp | TC4 |

[inferred] The program has 24 items, and progress is reported against
them. TC0, TC1 and TC5 start in parallel.

#### 5.7.7 Build status, 2026-10-28

[observed] All 24 items are on `main` as of 2026-10-28, in `crates/laser-tile`,
`validator-tile/` and `bench/tile/`. Each lane's report is a
`crates/laser-tile/REPORT-tc-*.md` file. Every timing below is **unofficial,
from Studio B under shared load**. Device medians come from counterbalanced
epochs under a shared GPU timing lock.

| Measurement | Compiler output | Comparison | Source |
|---|---|---|---|
| Prefill GEMM, gate/up and down | 95.8 and 101.8 TFLOP/s | Hand-written MPP is equal; MPS is 10–12% faster under matched warmup | `bench/tile/TILE-GEMM.md` |
| q4 GEMV, four decode shapes | 7–16% faster than hand-written | MLX is 14% faster on gate/up | `TILE-GEMV.md` |
| Split-KV decode attention, L=1024 | 22.75 µs | Hand-written: 31.08 µs | `TILE-ATTN.md` |
| Decode layer | 137.06 µs | Hand-fused 140.08, MLX 161.21, llama.cpp 198.69 µs | `TILE-LAYER.md` |
| Prefill layer, M=512 | 1,314 µs | MLX 2,308, llama.cpp 2,692 µs | `TILE-PREFILL.md` |

[observed] The derived 16-layer rates are 451 decode tokens/s (MLX 384,
llama.cpp 312) and 24.3k prompt tokens/s (MLX 13.9k, llama.cpp 11.9k). They
are stack estimates from one layer with synthetic weights, not model
throughput.

[observed] Guarantees delivered:
- Lean proofs of exact q4b32 dequantization and of output-tile disjointness
  (`validator-tile/`, no admissions).
- The TC3 structured pattern checker, run on every emitted kernel. It covers
  barrier and collective uniformity, threadgroup races, device-write
  disjointness and bounds, including MPP, `simd_sum`, attention and layer
  collectives.
- Checked host plans for both layers.
- Device output checked against a reference under declared envelopes.

Vendor arithmetic, the MSL compiler and the envelope assumptions remain
trusted.

[observed] Two-family blind reviews (codex Sol, Grok 4.7) covered every piece,
and each defect below was fixed with a regression test:
- the automatic envelope gave exact integer matmuls float tolerance;
- the decode layer's final check was implied by its local checks, so a
  within-allowance intermediate error could be amplified and accepted;
- tuner replay did not bind the journal's stable winner;
- the shared GPU lock could leak on interrupt.

[observed] Measurement findings that change earlier text:
- TC0's "MPP about 2.4× MPS" was an artifact of arm order and warmup; it is
  corrected in `BAR.md`.
- Kernels repeatedly switch between timing regimes roughly 2.4× apart on this
  machine. `laser tile tune` never selects a schedule whose epoch medians differ
  by more than 15%.
- The decode layer's input-derived end-to-end bound is about 1.0 against about
  3e-6 observed error (`issues/20261028-tile-decode-layer-end-to-end.md`).
  Until it is tightened, the per-stage checks carry the numerical guarantee.

[inferred] Still open against §5.7.5:
- Exposé's chosen model with trained weights and token agreement;
- sixteen distinct resident layers with an advancing cache;
- official quiet-machine timings with the GPU performance state controlled;
- an agent-hours tally.

## 6. Plan

[inferred] Each phase has evidence and a stop rule. No phase adds a
blocking check.

| Phase | Work | Evidence | Stop or revise when |
|---|---|---|---|
| 0. The bar (about a week) | Pick the snapback4 and Exposé hot paths from profiles; register §2's suite with best-crate and hand-tuned Rust arms built with LTO and PGO; mark each path in-fragment or not; run automated T1 on the lexer, UTF-8 and the chosen paths; name Exposé's local model and measure its prefill/decode split | Arms output-equal; recorded ratios; **fraction of hot checks removed unaided** | An arm cannot be made fair. Low automation: phase 1 builds the prover before emitting facts |
| 1. C speed path | Extend the C emitter with proved-bounds, no-alias and closed-world facts; PGO through clang | The floor: whole programs against Rust with LTO and PGO | Slower than that Rust after the agreed box: find which facts Rust has that we lack |
| 2. GPU bulk operations | Bulk operations as MSL with fusion and residency; disjointness before launch; the shared theorem; scan and reduction as proved compositions; a device-checked float envelope | The SVG pipeline end to end against the hand-fused Metal arm, plus agent-hours; secondary: against the shipping route | **Not at parity** with the hand-fused arm at product sizes, or not cheaper to build. A speedup is the target only where the incumbent has a measured host round trip (GPT and xAI seats, pass 2) |
| 3. Checker experiment | §4.3 rule 4: a fixed pair of interacting transformations, certified on the lexer and a kernel of different shape, composed. Started 2026-11-01; plan and record in [LLP 0010.001](0010.001-checker-experiment.plan.md) | Certification cost; expressiveness gap | Either number not small and falling: T2 stays optional, and both numbers are the published price |
| 4. T1 by default | Check-removing proofs on by default; residual checks reported | Checks deleted and speed gained, per program | Automation leaves most hot checks |
| 2b. Inference baseline and decode primitives (§5.7.3 steps 1–4) | Exposé's model through bound MLX or llama.cpp kernels; profile; pin the Metal matrix and tensor primitives; decode primitives as pattern-checked MSL templates with bit-exact dequantization; checked fusion plans | Decode and prefill tokens per second against MLX and llama.cpp; guarantees delivered; agent-hours | A primitive does not match its bound kernel on the profiled shapes: keep the binding for that kernel |
| 5. Tile compiler (§5.7.4, §5.7.6) | Started 2026-10-28 at ccheever's direction: a small tile IR of our own, schedules searched on the device, the pattern checker on the shipped code | §5.7.5's end-to-end bar | TC4's kernels not within the agreed distance of their bound kernels after their box: keep those kernels bound and report |

[inferred] Phases 0, 1, 2 and 2b can run in parallel. Phase 2b's
primitives start after phase 0 measures the prefill/decode split. Phase 5
runs now, beside them (§5.7.6). Phase 3 starts once a
second kernel of different shape is in the fragment. S6 (front-end trust)
continues unchanged. Without it, "proved" means "proved from the IR".

## 7. What this displaces

[inferred] As drafted, route (b)'s remaining proof layers for the lexer
stopped as lexer-specific campaigns, which all three seats supported in
both passes. Those layers are promotion, recipes and integration, about
64–128 hours, plus the proved layout layer. ccheever overrode that half of
decision 4 (§9). Route (b) continues, and phase 3 runs alongside it rather
than taking over its effort. Once promotion is proved, route (b)'s
promotion checker is a natural candidate for phase 3's second
transformation.

[inferred] NOT-DOING movement. Decision 5 has been applied for bulk
operations (§9). The tile-compiler line remains a proposal:

- **"GPU compiler"** has moved off the list (applied) for:
  - bulk operations and the composed primitive library, emitted as MSL
    (decision 5);
  - a tile compiler for Metal (§5.7), at ccheever's direction, overriding
    the tile panel's deferral.

  Other GPU targets stay on the list.
- **"A general-purpose compiler backend of our own"** stays on the list.
  The existing fragment lowering keeps its exception, and gains passes
  only under §4.3.
- **The improvement loop's rungs** (LLP 0008) share the fleet with phases
  0–2b rather than pause.

## 8. Alternatives

| Alternative | Why not first |
|---|---|
| Stay verification-first, proving each speed layer per program | The proved lexer moved from 2.8× to 2.5× while unproved images reached 0.95×. Per-program speed proofs do not carry to the next program. |
| Speed-first: clang parity plus trusted MSL as the shipping path, image proof as a side probe | Coherent, and the panel's suggested alternative to a mixed plan (xAI seat, pass 2). It competes where Laser is least differentiated (§3). |
| A general CPU backend of our own (the draft's recommendation) | All three seats rejected it. LLVM's optimizer does the work on non-fragment code, a new backend worsens goal 3, and controlling the optimizer does not by itself make certification affordable. |
| LLVM IR emission instead of C | Possible later inside the speed path |
| GPU kernels in a foreign language bound from Laser | LLP 0001.013 §5's first route. It stays supported for existing shaders, but Laser cannot check, fuse or prove across the boundary. |
| SIMT thread-level kernels as a surface | Hardest to check and easiest to race; tiles (§5.7) cover the same hardware |
| Bind MLX, llama.cpp or MPS kernels only | Phase 2b's starting point and its fallback per kernel. Used alone, it gives up checked fusion and bit-exact dequantization, the two levers Laser has here (§5.7.2). |
| Build the tile compiler now (the first version of §5.7) | All three tile seats: its gate scored prefill kernels where Laser is least differentiated, and the product evidence did not require it (§11.3) |
| A separate array language (Futhark, Halide) | A second language, adapters and tooling. Revisit if bulk operations inside Laser prove too complex. |

[inferred] Mojo (LLP 0003.013) is the nearest competitor to this
direction: a systems language for CPU and GPU, built on MLIR. Laser's
difference is the proofs.

## 9. Decisions for ccheever

| # | Decision | Panel, pass 2 | Recommendation |
|---|---|---|---|
| 1 | Goal order and headline | **Converged.** All three keep LLP 0000.000's order (GPT 0.84, Claude 0.80, xAI 0.74). The headline is the distance to hand-tuned code with proofs and agent-hours; speed on product paths is the floor. Claude notes that goal 2 (performance ceiling) already precedes goal 5 (verification), so the real choice is the headline. | As the panel |
| 2 | CPU backend | All three: no general backend of our own; C through clang for whole programs; the existing fragment lowering for certified kernels; compared on equal inputs (0.84–0.97) | §4.4 |
| 3 | First GPU target | All three: Metal, bulk operations only (0.88–0.96) | §5 |
| 4 | Budget | All three: stop route (b)'s lexer-only layers; fund one bounded checker experiment (0.71–0.90) | §4.3 rule 4, after phase 0 |
| 5 | Scope fence | All three: restricted MSL for bulk operations and the primitive library; a general backend and a tile compiler stay excluded (0.85–0.95) | §7, including a Metal tile compiler after decision 6 |
| 6 | Which GPU work do you expect to move? | Raised by Claude, pass 2 | **Answered** by ccheever, 2026-10-27: "i think we might need a tile compiler", with local inference in Exposé as the consumer. After the tile panel (§11.3), ccheever overrode its deferral: "let's build the tile compiler now". Phase 5 runs now (§5.7.6). |

[confirmed] ccheever, 2026-10-27, after reading the table: "go with the
panel recs for decisiosn 1-5". In effect:
1. LLP 0000.000's goal order stands. The headline is the distance to
   hand-tuned code, with the proof tier and the agent-hours; speed against
   Rust on product paths is the floor.
2. There is no general CPU backend of our own. Whole programs go through C
   and clang, and fragment kernels through the existing certified lowering,
   with both compared on equal inputs.
3. The first GPU target is Metal, with bulk operations first.
4. One bounded checker experiment is funded (§4.3 rule 4). The other half
   of the recommendation, stopping route (b)'s lexer-only layers, was
   overridden. [observed] LLP 0002.003.001 §7.8 records that ccheever told
   the orchestrating session on 2026-10-28 UTC, after the stop: "Don't stop
   route b". Route (b) resumed from its checkpoint, and its 58–108 h budget
   stands; the proved layout layer stays deferred. This session did not
   receive that instruction directly.
5. NOT-DOING moves for MSL bulk operations and their composed primitives
   only, which is applied in [NOT-DOING](../rules/NOT-DOING.md). The tile
   compiler is outside decision 5; §11.3 records its panel review.

## 10. Open questions

- Which snapback4 and Exposé paths, and are they in the fragment?
- Does JSON fit the fragment, or does it need allocation the fragment
  lacks? Phase 3 needs a second kernel of different shape.
- Can clang's output for fragment kernels be validated as cheaply as our
  own lowering's (§4.4)?
- Does the SVG pipeline's incumbent have a host round trip that residency
  would remove?
- Which model does Exposé run locally, at what quantization, and how is its
  latency split between prefill and decode (§5.7)?
- Can a hand-written MSL matrix multiplication using Apple's primitives
  reach MPS at the model's shapes (§5.7.4)?

## 11. Panel record

### 11.1 Pass 1

[observed] Three seats sat on the first draft, mutually blind: GPT
(gpt-6-astra, max), Claude (claude-fable-5-1, xhigh) and xAI (grok-4.7,
xhigh). Muse was probed the same day and refused access. Packet and
reviews: [input](reviews/0010-faster-than-rust-cpu-and-gpu.panel-input.md),
[GPT](reviews/0010-faster-than-rust-cpu-and-gpu.astra.md),
[Claude](reviews/0010-faster-than-rust-cpu-and-gpu.fable.md),
[xAI](reviews/0010-faster-than-rust-cpu-and-gpu.grok.md).

[inferred] Agreed by two or more seats, and adopted:
- No general CPU backend of our own (all three).
- The ratchet's economics were assumed (all three).
- "Parallel equals serial" covers only independent operations (Claude,
  GPT).
- The headline mean against idiomatic Rust was the wrong number (Claude,
  xAI).
- Phase 2 should be narrowed (Claude; GPT, a small operator set).
- Metal first, and stop the lexer-only layers (all three).

[inferred] Single-seat findings, checked and adopted:
- GPT: race and barrier conditions are mandatory launch conditions.
- GPT: Laser's shader lowerer is trusted.
- xAI: device flush-to-zero breaks a single serial meaning.
- xAI: the measured win came from unproved changes.
- xAI: snapback4 and Exposé were missing from the suite.
- Claude: three levers are available to Rust by build flags.
- Claude: the GPU win comes from fusion and residency.

Goal order split: GPT yes, Claude and xAI no.

### 11.2 Pass 2

[observed] The same three seats reviewed the revision, mutually blind:
[input](reviews/0010-faster-than-rust-cpu-and-gpu.pass2.panel-input.md),
[GPT](reviews/0010-faster-than-rust-cpu-and-gpu.pass2.astra.md),
[Claude](reviews/0010-faster-than-rust-cpu-and-gpu.pass2.fable.md),
[xAI](reviews/0010-faster-than-rust-cpu-and-gpu.pass2.grok.md). GPT
called the direction sound with one change. Claude called the mechanics
sound and the claims and stop rules misaligned. xAI called it not yet
sound.

[inferred] Agreed by two or more seats, and adopted:

- **The phase 2 gate asked GPU work to beat the ceiling it shares** (all
  three). The gate is now parity with the hand-fused arm plus guarantees
  and effort, and a speedup is required only where a host round trip is
  measured. See §6.
- **"Faster than the strongest Rust" has no structural path.** The thesis
  is now the hand-tuned ceiling with proofs, at lower cost (Claude
  explicitly; GPT's "competitive performance plus lower effort"). The
  title changed. See the Summary and §3.
- **Phase 3 could succeed while the ratchet failed** (xAI: the schedule
  language has no stop rule and the kernels are too alike; Claude: no
  expressiveness gap was measured). See §4.3 rules 2–4.
- **The plan must fund one reading of the goals** (xAI; Claude says the
  same about the headline). Every figure now states its proof tier. See
  §1.1 and §2.
- **Goal order:** all three now keep the order. See §9.

[inferred] Single-seat findings, checked:

- **xAI: GPU float results do not survive the vendor compiler.** Holds:
  §5.4 already trusted that compiler, so a float contract in the proved
  meaning could not be sound. Moved to the trusted base. See §5.3.
- **Claude: the phase 2 primitive library had nothing to prove.** Holds:
  bulk operations have no barriers, and the draft excluded threadgroup
  code. Primitives are now compositions of bulk operations. See §5.4.
- **Claude: T1 automation is the critical path and was scheduled last.**
  Holds: `laser prove` is opt-in today. Now measured in phase 0. See §4.2.
- **Claude: matrix-shaped GPU work is unanswered.** Holds as a question
  for ccheever. See decision 6.
- **Claude and GPT: the certified path may end as validation of clang.**
  Recorded in §4.4.

[inferred] This was the final pass, per the panel skill. Items below the
bar are left for implementation: the precise schedule-language surface, the
float envelope format, and the choice of decompressor or JSON as phase 3's
second kernel.

### 11.3 The tile compiler

[observed] ccheever asked for a panel on the tile section ("have the panel
review the tile section"). The same three seats reviewed the first version
of §5.7, which committed to a tile compiler, in one pass, mutually blind:
[input](reviews/0010-faster-than-rust-cpu-and-gpu.tile.panel-input.md),
[GPT](reviews/0010-faster-than-rust-cpu-and-gpu.tile.astra.md),
[Claude](reviews/0010-faster-than-rust-cpu-and-gpu.tile.fable.md),
[xAI](reviews/0010-faster-than-rust-cpu-and-gpu.tile.grok.md).

[inferred] **Direction:** all three would defer the full tile compiler.
They would start with bindings and decode, and gate the compiler on a
measured product need: GPT 0.89, xAI 0.81, Claude 0.70. If a compiler is
built, all three prefer a small tile IR of our own emitting MSL (Claude
0.75, xAI 0.68, GPT 0.65).

[inferred] Agreed by two or more seats, and adopted:
- Phase 5 was scored on prefill kernels, not on Exposé's bottleneck. The
  gate is now end to end (all three); see §5.7.5.
- One generic matrix multiplication through two compilers cannot choose
  the IR (all three); see §5.7.4.
- Use parameterized templates and searched schedules, not a heuristic
  optimizer (all three); see §5.7.4.
- The race checker must check the code that ships (xAI; GPT on functional
  preservation); see §5.7.3.
- Keep the tile compiler on NOT-DOING until its trigger fires (xAI, GPT);
  see §7.

[inferred] Split, and checked: whether decode fits bulk operations. xAI
said yes; Claude said no, and GPT doubted that multi-pass reductions give
an efficient path. Checked: a one-thread-per-row matrix-vector product
reads uncoalesced memory, and multi-pass reductions multiply the bandwidth
decode is bound by. Claude's position holds; see §5.7.1.

[inferred] Single-seat findings, adopted:
- Claude: checked fusion and bit-exact dequantization are Laser's levers
  in inference.
- Claude: Apple's matrix units are reachable only through vendor
  primitives. Not inspected; phase 0 pins it.
- Claude: prefill may dominate agentic workloads.
- xAI: fused attention, split-K and persistent programs fall outside the
  output-stationary model.
- GPT: keep the Lean interface separate from the optimizer.

[inferred] Not run: a second pass. The panel moved the direction away from
what ccheever proposed ("might need a tile compiler"), so the
disagreement went to ccheever rather than to another round. [confirmed]
ccheever, 2026-10-27: "let's build the tile compiler now". The deferral is
overridden, and the panel's other findings stand (§5.7).

## 12. Direction panel — 2026-11-09

[confirmed] ccheever, 2026-11-09: "Should we re-ask the question again: What
should we do from here that might be compelling if we care about (a) fast
executing code (b) verfificable code (c) fast building code (d) leveraging
GPUs ?" Then: "If there end up being 2 or 3 directions worth exploring in
parallel we can do that, if we think they are plausibly high ROI".

[observed] Three seats answered, mutually blind, in one pass, on a packet
of the project's state at `fc016771`:
[input](reviews/0010-faster-than-rust-cpu-and-gpu.direction.panel-input.md),
[GPT](reviews/0010-faster-than-rust-cpu-and-gpu.direction.astra.md),
[Claude](reviews/0010-faster-than-rust-cpu-and-gpu.direction.fable.md),
[xAI](reviews/0010-faster-than-rust-cpu-and-gpu.direction.grok.md). Muse
refused: its model was not found. The packet was written by the
orchestrating session of [LLP 0006.043.000](0006.043.000-derivation-program.plan.md)
(Claude Fable 5.2), not by this document's author session. It listed
candidate directions without ranking them.

[observed] **Direction: converged, three of three.** Fund first a proved
decoder at the hand-tuned ceiling on a path a product runs. All three
named DEFLATE for exact2 (PNG and the Excord gateway): strict, proved
against a short declarative specification, behind a C ABI. Confidence:
GPT 76, Claude 62, xAI 62.

[observed] Agreed by all three seats:

- **Prototype before proof.** Unproved words for the hot loop, timed
  against a C decoder named in advance. Stop if they are worse than 1.10×,
  if they need instruction forms the model lacks, or if no product
  boundary qualifies. Box: 15–24 lane-hours.
- **GPU inference second, and boxed.** Real weights, token agreement,
  sixteen layers, quiet-machine timings. If the lead over MLX does not
  survive, bind MLX and stop, as §5.7.5 says. xAI: retime the existing
  layer on a quiet machine first. GPT: add no GPU compiler features until
  that result exists.
- **Cheap checking, narrowed.** Port the demonstrated levers for proofs
  of LZ4's size. The 60-second bar for lexer images is not the campaign.
- **The Rust floor stays at measurement.** Finish the profiles of phase
  0; defer phase 1.
- **Bulk derivations (LLP 0006.043):** one bounded certificate
  experiment, and no framework or language change now.
- **Stop:** further lexer images, and any certified-optimizer search.
- **The frame.** Holding all four properties as one target is wrong for
  the next result. xAI keeps this document's accepted headline (distance
  to hand-tuned code, the proof tier, the lane-hours) on a path a product
  runs. Claude: "where must the incumbent choose between safe and fast,
  and can Laser refuse that choice?" GPT: "What useful computation can
  agents deliver near the hardware ceiling, with an explicit correctness
  guarantee, at a reproducible cost to produce and revise?"

[observed] Two seats added the consequence: these are proved-kernel
results, not language results. The words sit beside Laser, and
source-level assurance of ordinary Laser code remains open.

[inferred] Single-seat points. Claude asks that the result include a
fresh replay within 10 minutes and 32 GB, "so a stranger can rerun it",
and would accept the cached replay as the per-merge record
(LLP 0010.002 §6, option (ii)). Claude also says it knows of no
functionally verified DEFLATE at that speed, unchecked; the first lane
checks that before anything is claimed. On validating clang's output
(§4.4), xAI and Claude would not start and GPT would allow one bounded
probe later.

[inferred] This is the panel's advice and the orchestrating agent's
reading of it, not a decision. ccheever's allowance for two or three
parallel directions covers the exploratory first steps. They are tracked
in LLP 0006.043.000 §6. Shipping into exact2, the per-merge record and
the merge-check pipeline remain ccheever's to decide.

[confirmed] ccheever, 2026-11-09, asked "Which model should track B use
for real weights?" with a recommendation of Llama 3.2 1B at 4-bit: "rec
of llama is ok". [inferred] This names the model for §5.7.5's real-weights
run, the class §5.7.6 fixed the tile shapes for. It was asked and answered
as the benchmark model for that bar, not as a decision about which model
Exposé ships.
