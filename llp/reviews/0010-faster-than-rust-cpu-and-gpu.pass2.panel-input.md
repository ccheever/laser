# LLP 0010 — panel input, pass 2 (frozen packet)

**Document:** [LLP 0010](../0010-faster-than-rust-cpu-and-gpu.rfc.md), revised 2026-10-27 after [pass 1](0010-faster-than-rust-cpu-and-gpu.panel-input.md)
**Date:** 2026-10-27 (Pacific)
**Seats asked:** GPT (codex exec, gpt-6-astra, max, read-only), Claude (claude -p, claude-fable-5-1, xhigh, tools disallowed), xAI (grok, grok-4.7, xhigh, read-only sandbox). Muse refused access the same day, so the panel sat three.
**Method:** `panel` skill, second and final pass because pass 1 changed the direction; all seats mutually blind; repository at 9f253a7ff94f27ed394928df701f6ae00cba17d4 plus the uncommitted revision
**Packet SHA-256:** `355a926c3e09d60aff822f5b9581ca10f000bab5edecb04728f14a7bf7baba70`

[observed] The text every seat received, unabridged:

---

IMPORTANT: you have no tools in this session; every tool call will be denied. Review from the text below only.

You are one reviewer on a panel. Do not spawn agents, clone anything, run remote
commands, or edit files. Read only.

Context. Laser is a new programming language being designed and built almost entirely
by AI agents under ccheever's direction, in a repository of "LLP" design documents.
Its five goals: extremely agent-native; a very high performance ceiling; fast
development and compilation; replacing Rust and TypeScript in three products (exact2,
snapback4, and the Exposé operating system), which run mostly on Apple Silicon / Arm64;
and being as cheap as possible to verify formally. Laser v0 exists: a Rust toolchain
(checker, reference interpreter Pilot, a native path lowering to C or Rust), a Lean 4
semantics of a core, and a validated backend (LLP 0002.003) that has proved the exact2
lexer and a UTF-8 validator from a frozen IR down to Arm64 instruction words with zero
admissions. "Arm (c)" below is Laser's own C output compiled with clang -O3. Today
ccheever asked whether being faster than Rust could be the most important goal, whether
"provable by default" could follow from "provable when you need it", and whether Laser
can support GPUs first class, since they expect much more work to move to GPUs.

This is the panel's second and final pass. The first pass (three seats, mutually
blind) changed the direction; the document below is the revision, and its §11
records how the first pass's findings were handled. Judge whether the revised
direction is sound.

The document under review follows, as revised after pass 1.

---

<a id="llp-0010-faster-than-rust-on-cpus-and-gpus-with-proof-as-a-ratchet"></a>

# LLP 0010: Faster than Rust on CPUs and GPUs, with proof as a ratchet

**Type:** RFC
**Status:** Draft
**Systems:** Language, Compiler, Pilot, Interop
**Author:** Claude (Opus 5.5), requested by ccheever
**Date:** 2026-10-27
**Revision:** Claude (Opus 5.5), 2026-10-27, after panel pass 1 (GPT, Claude, xAI; §11): no general CPU backend of our own, but C/LLVM for speed beside the existing certified fragment backend; the headline measured on product hot paths against best-crate and hand-tuned Rust arms built with LTO and PGO, not as a mean against idiomatic Rust; the ratchet rebuilt as search over schedules of certified passes, gated by a two-kernel checker experiment, with image certification optional until that experiment prices it; T1 split into check-removing proofs and mandatory GPU launch conditions; the GPU phase narrowed to bulk operations emitted as MSL, with numeric contracts part of meaning, a verified-once primitive library for scan, sort and reductions, and Laser's lowerer named as trusted; goal order left to ccheever as the panel's split.
**Related:** LLP 0000.000 (the five goals), LLP 0001.013 (GPU computation, the covering design for device contracts), LLP 0001.001 (variants), LLP 0002.000 (verification), LLP 0002.003 and LLP 0002.003.001 (the validated backend and its measurements), LLP 0003.013 (Mojo), LLP 0003.015 (LLVM and MLIR), LLP 0003.048 (Bend), LLP 0006.033 (device memory), LLP 0009 (the verified core), [NOT-DOING](../rules/NOT-DOING.md). Reviews: [panel input](reviews/0010-faster-than-rust-cpu-and-gpu.panel-input.md), [GPT](reviews/0010-faster-than-rust-cpu-and-gpu.astra.md), [Claude](reviews/0010-faster-than-rust-cpu-and-gpu.fable.md), [xAI](reviews/0010-faster-than-rust-cpu-and-gpu.grok.md).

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

[inferred] The proposal, as revised after the panel:

1. **Measure speed where it matters, against the strongest Rust.** The bar
   is one hot path from each of exact2, snapback4 and Exposé, plus fragment
   kernels and the SVG filter pipeline. Each is scored against the
   best-crate and hand-tuned Rust arms, with every Rust arm built with LTO
   and PGO. Each path is marked in or out of the fragment.
2. **No general CPU backend of our own.** The speed path for whole programs
   is the existing C emitter, extended to pass on facts Rust cannot state,
   through clang/LLVM. The existing certified fragment backend stays, and
   it grows as the fragment grows. The two are compared on equal
   optimization inputs.
3. **Proof as a ratchet, priced before it is promised.** Source safety
   proofs (T1) are the default from the start, because a proved bound
   deletes a check. Image certification (T2) stays optional, with its speed
   gap published, until an experiment certifies two interacting
   optimizations on two different kernels. Optimization is organized as
   agents searching *schedules* of certified passes, not machine code, so
   that the gap can close by construction.
4. **GPUs first class, starting narrow.** Bulk operations in Laser,
   emitted as Metal Shading Language templates with fusion and residency
   across stages. Numeric contracts are part of a kernel's meaning. Race
   freedom and barrier conditions must hold before launch, or the operation
   runs on the CPU or is rejected. Scan, sort and reductions are a primitive
   library proved once. Laser's shader lowerer and the vendor compiler are
   both trusted.

[inferred] The answer to "does Laser support GPUs first class today":
**no.** LLP 0001.013 designs the device contracts and its experiments ran on
real hardware, but through C++, Swift and Rust over Metal. No Laser program
has run on a GPU, and NOT-DOING excludes a GPU compiler. The answer to "can
it": **yes, and more naturally than Rust**, because the restrictions that
made the lexer cheap to verify are the ones GPU kernels impose anyway. The
win against Rust on a GPU comes from fusion and residency across stages,
which Rust leaves to hand-written host code. It does not come from a single
kernel, since one kernel through the same vendor compiler can at best match
a hand-written shader.

[inferred] **The panel split on goal order** (§9, decision 1). One seat
would let measured performance on product workloads lead. Two would keep
LLP 0000.000's order and make the headline the distance to hand-tuned code
on fragment kernels, with proofs attached. The proposal above works under
either answer; the choice is ccheever's.

## 1. Where we are

### 1.1 CPU speed

[observed] On the exact2 lexer (LLP 0002.003 §S0, Studio A), time
relative to hand-written NEON (arm (b)): idiomatic Rust 1.85×, Laser's C
output through `clang -O3` (arm (c)) 1.89×, on `dev-accepted.cat`. On the
per-file geometric mean, Rust is ahead: 2.02× against 2.29×. The Rust arm
was not built with PGO.

[observed] Relative to arm (c) (LLP 0002.003.001):

| Image | × arm (c), dev | Proved |
|---|---:|---|
| proved V2 (§4) | 2.80–2.81 | yes |
| proved inline, route (b) layer 1 (§7.7) | 2.50–2.51 | yes |
| unproved promotion preview (§7.7) | 1.80 | no |
| unproved `parity-ranges` + profile-guided layout (§7.5) | 1.14 | no |
| unproved register state + layout, `tables-scavenge` (§7.4) | **0.95** | no |

[observed] The proved UTF-8 validator's words run at 0.992–1.003×
simdutf; Rust's `std::str::from_utf8` runs at 3.94–5.27× simdutf
(LLP 0002.003, UTF-8 table).

[inferred] What this shows is narrower than "Laser beats Rust". The 0.95×
image is one program on one concatenated input, after an S4 search that
spent tens of agent-hours on it. Projected onto the per-file mean, it would
sit near 2.18× NEON against Rust's 2.02× (Claude seat). Its speed came from
unproved image changes, layout and register state, not from deleted checks.
The proved images are 2.5–2.8× behind arm (c). The UTF-8 result is the
clean one: a proved kernel at the hand-tuned ceiling.

### 1.2 GPUs

[observed] LLP 0001.013 (Draft) designs checked parallel computation
regions: bulk operations with compiler-visible meaning, eligibility derived
through callees, shared reads and disjoint writes, placement and
completion-owned leases, three numerical contracts (ordered, specified
reduction tree, explicit variation), failure at the computation boundary,
and strategies separate from algorithms. Its §7 experiments ran a C++/Metal
demonstrator and Exact's production SVG filter shader on the M5 and Studio
B. Fused resident GPU execution tied the best CPU control on the M5 and was
about 1.5× faster at 1080p on Studio B; small images favored the CPU.
Keeping intermediates on the device cut host-to-host time 1.6–2.2×. Both
GPUs flushed a subnormal sum to zero despite safe math settings.

[observed] Bend (LLP 0003.048 §5) runs uniform work 52–67× faster on the
GPU than one CPU thread, and loses divergent work to 16 CPU threads.

[observed] No Laser source has been lowered to a GPU. NOT-DOING lists "GPU
compiler" and "a general-purpose compiler backend of our own" as not
being built. The validated backend (LLP 0002.003) targets Arm64 CPU words
only.

## 2. What "faster than Rust" should mean

[inferred] Three rules, from the panel:

- **Score against the strongest Rust.** A mean against idiomatic Rust is
  hollow: `std::str::from_utf8` is 4–5× behind simdutf (xAI seat). Three of
  the levers in §3 are available to Rust through build flags: no-alias
  through `&mut`, a closed world through LTO with one codegen unit, and PGO
  (Claude seat). Every Rust arm is built with all three.
- **Measure product hot paths.** One path each from exact2, snapback4 and
  Exposé, plus the SVG filter pipeline and the existing fragment kernels.
  Each path is marked in-fragment or not.
- **Keep two numbers apart.**
  - *The thesis number:* on in-fragment kernels, the distance to the
    hand-tuned arm with T1 proofs attached, and the agent-hours it took to
    get there. UTF-8 already scores about 1.0.
  - *The floor:* whole programs through the C path must not be slower than
    Rust with LTO and PGO. Paths outside the fragment count toward the floor
    only. They do not enter the thesis number, and they do not expand the
    fragment for free.

| Program | Source of the arms | CPU or GPU | Fragment |
|---|---|---|---|
| exact2 lexer | Existing arms (a), (b), (c) | CPU | in |
| UTF-8 validation | std, simdutf | CPU | in |
| JSON parse (the planned second program) | serde_json, simdjson | CPU | to be determined |
| A snapback4 hot path | To be chosen from a profile | CPU | to be determined |
| An Exposé hot path | To be chosen from a profile | CPU | to be determined |
| Exact's SVG filter pipeline | Existing Metal, Rust and Core Image arms (LLP 0001.013 §7.1) | GPU | in |

[inferred] For GPU programs the comparison is end to end, as LLP 0001.013
§3 requires: input on the host, output observed by the host or retained
for the next stage. Rust's own GPU route mostly means kernels written in
another language (WGSL, MSL or CUDA C++) behind `wgpu` or vendor bindings,
glued with host code. That characterization is the author's knowledge as of
mid-2026, not inspected for this document.

## 3. Where a narrow language can beat Rust

[inferred] The narrowness that makes verification cheap also makes
optimization easier. Only some of the levers are Laser's alone:

| Lever | Laser's alone? | Basis |
|---|---|---|
| Checks deleted by proof | Yes | At `-O3`, clang kept 230 outlined trap stubs in the lexer that proved bounds would delete (LLP 0002.003 §S0 reviews) |
| Search against a checkable reference | Partly: agents can tune Rust too, as arm (b) shows | The S4 search; what is Laser's is that the result arrives proved |
| First-class fused data parallelism | Yes, against Rust's separate shader languages | LLP 0001.013 §7: residency 1.6–2.2× |
| No aliasing, closed world | No: `&mut` and LTO | Register-state images ran fewer instructions than clang (§7.3) |
| Profile-guided layout | No: PGO | Layout took the best image from 1.20× to 0.95× (§7.4) |

[inferred] The differentiated claim is therefore **"fast code that arrives
with a proof"**, on fragment kernels and fused GPU pipelines, not "faster
than Rust everywhere". Without the proofs Laser is a smaller Mojo (Claude
seat).

## 4. Proof as a ratchet

### 4.1 Two kinds of proof, two different costs

[inferred] *Source proofs* show the program meets properties of its own:
no traps, bounds hold, writes are disjoint, outputs are correct. *Image
proofs* show the machine code refines the program. Source proofs rarely
conflict with speed and often fund it. Nearly all the tension is in image
proofs: every optimization changes the code and must be justified.

### 4.2 Four tiers

| Tier | Meaning | Default? |
|---|---|---|
| T0 Checked | The checker accepts it; tests and differential checks pass | Always |
| T1 Safe by theorem | Two kinds of obligation; see below | Default from the start |
| T2 Image certified | A certified fragment kernel: its shipped words carry a checked refinement certificate | Optional, with its speed gap published, until §4.3's experiment prices it |
| T3 Functional | The program meets a stated specification | Opt in |

[inferred] T1 has two kinds of obligation (GPT seat):

- **Check-removing proofs:** bounds and arithmetic. Failure to prove
  costs a check, not a build. Each residual check is reported, so proof
  effort can follow the profile.
- **Mandatory conditions:** race freedom and barrier participation on the
  GPU. These have no sound runtime check: a race cannot be undone after
  execution, and trapping one lane can strand a barrier. They must be
  established before launch, structurally or by a pre-launch check. If they
  cannot be, the operation runs on a CPU strategy or is rejected.

### 4.3 Certificates and schedules

[inferred] Proving each optimization pass once (CompCert's route) is
expensive and historically lags optimizing compilers: CompCert runs at
roughly `gcc -O1`. Translation validation per build scales better, but the
panel's three seats all doubted the draft's economics. A certificate can
hold as much program-specific proof work as the proof it replaces, and
certified regions must compose (GPT seat).

[inferred] The revised design has three rules:

1. **Search schedules, not code.** Following Halide, optimizations become
   certified passes with parameters: inlining decisions, register-state
   promotion, unrolling, tiling, block layout. Agents search the
   parameters. The frozen IR and Pilot stay the reference. Uncertified
   residue is only what the schedule language cannot express, and closing
   it means extending the schedule language (Claude seat). Route (b)'s
   layers and the 128-bit lane surface were already converging on this.
2. **Promote a transformation only after it wins on two programs.**
   Campaign wins on one program, such as the 0.95× image, stay labeled,
   uncertified specializations outside the language claim (xAI seat).
3. **Price before promising.** The first T2 work is an experiment:
   certify two interacting transformations (block layout, whose
   permutation checker exists from the layout pilot, and one of inlining or
   promotion) on two substantially different kernels (the lexer and UTF-8
   or JSON). Compose their guarantees, and measure certificate construction
   and checking time. T2 becomes a default only if that cost is small and
   falling.

[inferred] The ratchet's metric is **whole certified fragment kernels**,
with their trust boundaries listed. It is not a fraction of instructions,
which says nothing about end-to-end refinement (GPT seat). The fragment
grows over time, and code moving from the C path into the certified path is
what gets measured (Claude seat).

### 4.4 Two CPU paths, not a new backend

[inferred] The draft recommended a general CPU backend of our own. All
three seats rejected that. The revised position:

- **Speed path:** the existing C emitter, extended to pass on proved
  bounds, no-alias and closed-world facts, through clang/LLVM. Whole
  programs, including code outside the fragment, take this path. LLVM's
  vectorizer, scheduler and inliner do the work for JSON, hash tables and
  decompressors (xAI seat).
- **Certified path:** the existing Arm64 lowering of LLP 0002.003, for
  fragment kernels. It grows with the fragment and gains certified passes
  under §4.3.
- **Comparison:** both paths are measured on equal optimization inputs,
  with the same specialization, check removal and profile. The existing
  0.95× result does not separate backend quality from those inputs (GPT
  seat).
- **Trust:** T2 needs the emitted image validated, not the compiler
  proved. Validating selected LLVM outputs for the fragment is not ruled
  out (GPT seat). §4.3's experiment can test it beside our own lowering.

### 4.5 Where the tension stays

[inferred]

- **The certification tax may cancel the win.** If certified code trails
  uncertified code by 5–20% on tuned kernels, a certified image lands near
  1.0–1.2× idiomatic Rust on today's evidence (xAI seat). Hence T2 stays
  optional and its gap is published.
- **New features** (general pointers, concurrency, a memory model, foreign
  calls) each cost semantics work. Until it is paid they stay on the C path
  behind a labeled boundary, like Rust's `unsafe`.
- **Certification cost.** Kernel replays took 1.5–2.6 hours and about 67 GB
  (LLP 0002.003.001 §4). T2 as a default needs 10–100× cheaper checking,
  incremental replay, or both, run asynchronously per the 60-second rule.

## 5. GPUs first class

### 5.1 Why the fragment fits

[inferred] A GPU kernel has no heap allocation, no recursion, no dynamic
dispatch, fixed data layouts and bounded loops. Those are LLP 0002.003's
fragment restrictions, accepted there for verification cost. On a GPU they
are not a Laser choice but the hardware's. Growing the language toward
general pointers costs proof machinery; growing it toward GPU kernels
mostly does not.

### 5.2 The programming model: bulk operations first

[inferred] Phase 2 builds only **bulk operations** (LLP 0001.013 §2.1):
map, stencil, gather, scatter with checked disjoint destinations or a
declared combine, and the library primitives below. They lower to
parameterized MSL templates, with fusion between adjacent operations and
residency across stages under LLP 0001.013's host contracts. That covers
the one known product consumer: the SVG filter pipeline is stencils,
elementwise maps and reductions (Claude seat).

[inferred] An illustrative shape, not proposed syntax:

```text
fn blur_row(src: Grid<f32>, dst: GridMut<f32>, k: Kernel5)
  parallel over (y, x) in dst.extent      // bulk operation, serial meaning
  writes dst[y, x]                        // injective index map: disjoint
  reads  src[y, x-2 .. x+2] clamped       // bounds proved from the clamp
  numeric device_f32                      // the contract both executors run
= k.apply(src.window(y, x))
```

[inferred] **Tile kernels** (a Triton-like middle end: threadgroup memory,
software pipelining, layout selection, matrix units) are a GPU compiler.
They enter only when a product kernel needs matrix hardware, and the choice
between MLIR and a tile IR of our own is made then. **SIMT thread-level
code** in the style of CUDA C++ is not a planned surface.

### 5.3 One meaning per numeric contract

[inferred] The draft said every kernel has one serial meaning and that
where it runs never changes it. That is false for ordinary float
arithmetic: LLP 0001.013 §7 observed both GPUs flushing a subnormal sum to
zero, and Pilot does not (xAI seat). Revised:

- **The numeric contract is part of the meaning.** Each kernel names one
  (strict, device float with flush-to-zero, declared tree, explicit
  approximation).
- **Pilot implements every contract,** including device flush-to-zero, so
  the edit loop and differential tests run the same arithmetic the GPU runs.
- **"Where it runs does not change meaning" holds within one contract.**
  A CPU fallback runs the kernel's contract, not strict IEEE by default.
- GPU-eligible code defaults to the contract both executors actually
  implement.

### 5.4 What is proved on the GPU, and what is trusted

[inferred] Proved at source:

- **Bounds** for every index, by the CPU machinery.
- **Disjoint writes:** the write index map is injective over the iteration
  space. For affine maps this is linear arithmetic, which Lean's `omega`
  decides. This is a mandatory launch condition (§4.2).
- **Parallel equals serial, for independent operations.** One generic
  theorem, proved once: a race-free kernel whose iterations do not read
  each other's writes produces the serial meaning under any interleaving,
  within its numeric contract. It covers map, stencil, gather and disjoint
  scatter. Per-kernel checks of this kind have prior art (GPUVerify,
  Faial); the shared theorem is the reusable part.
- **A primitive library proved once.** Scan, sort, compaction and
  reductions are not interleavings of a serial loop. They depend on
  associativity, a particular tree and synchronization between stages
  (Claude and GPT seats). Each is proved against its numeric contract once
  and reused, the "prove a layer once" economics of LLP 0009.
- **Schedule legality.** Fusion and tiling change dependencies between
  stages. Until a transformation's legality is checked, it is not applied,
  or it is listed as trusted.

[inferred] Trusted:

- **Laser's shader lowerer** (GPT seat), until it is validated.
- **The vendor shader compiler and driver.** Apple's GPU ISA and NVIDIA's
  SASS are undocumented; `ptxas` and the Metal compiler are closed
  optimizers. **T2 does not exist on the GPU.** The trusted base report
  names the lowerer, the vendor toolchain and their versions.

### 5.5 Targets

[inferred] Metal first, which all three seats chose: the fleet and the
products' primary hardware are Apple Silicon, and LLP 0001.013's consumer
evidence is on Metal. WGSL or SPIR-V for portability and the browser, and
PTX for NVIDIA servers, come later and need no decision now.

### 5.6 Host side

[inferred] Unchanged from LLP 0001.013 §§2.3–2.6 and LLP 0006.033:
placement, resident pipelines, completion-owned leases, bounded admission,
failure at the boundary, and inspectable plans. This RFC adds the kernel
path those contracts were waiting for.

### 5.7 Agent search on GPUs

[inferred] Tile sizes, fusion choices and occupancy are schedule
parameters, as in §4.3. Agents search them against Pilot running the same
numeric contract. A schedule change that alters index maps or stage
dependencies re-runs the disjointness and legality checks. It needs no new
proof only when those checks pass.

## 6. Plan

[inferred] Each phase has evidence and a stop rule. No phase adds a
blocking check.

| Phase | Work | Evidence | Stop or revise when |
|---|---|---|---|
| 0. The bar (about a week) | Pick the snapback4 and Exposé hot paths from profiles; register the §2 suite with best-crate and hand-tuned Rust arms built with LTO and PGO; mark each path in-fragment or not | Every arm output-equal; recorded ratios | An arm cannot be made fair |
| 1. C speed path | Extend the C emitter with proved-bounds, no-alias and closed-world facts; PGO through clang | The floor: whole programs against Rust with LTO and PGO | Slower than that Rust after the agreed box: find out which facts Rust has that we lack |
| 2. GPU bulk operations | Bulk operations as MSL templates with fusion and residency; Pilot running each numeric contract; disjointness checks before launch; the parallel-equals-serial theorem; scan and reduction as the first proved primitives | The SVG filter pipeline end to end against its Rust and Metal arms | Not faster than Rust plus a hand-written shader at product sizes: report why, and keep only what wins |
| 3. Checker experiment | §4.3 rule 3: two interacting certified transformations on two different kernels, composed | Certificate construction and checking hours, replay time and memory | Cost not small and falling: T2 stays optional, and its gap is the published price |
| 4. T1 by default | Check-removing proofs on by default; residual checks reported | Speed gained by deleted checks, per program | Automation leaves most hot checks |

[inferred] Phases 0, 1 and 2 can run in parallel; phase 3 can start once
the second kernel is in the fragment. S6 (front-end trust) continues
unchanged; without it "proved" means "proved from the IR".

## 7. What this displaces

[inferred] Route (b)'s remaining proof layers for the lexer (promotion,
recipes, integration: about 64–128 hours) and the proved layout layer stop
as lexer-specific campaigns, which all three seats supported. Their effort
goes to phase 3's experiment, which certifies the same kinds of
transformations across two kernels. Layer 1 is already proved and stays.

[inferred] Proposed NOT-DOING movement, for ccheever's decision and not
applied by this RFC. It follows the seats' scope answers, which agreed on
the first two points:

- "GPU compiler" moves off the list for bulk operations and the proved
  primitive library, emitted as MSL. Tile kernels stay on the list.
- "A general-purpose compiler backend of our own" stays on the list. The
  existing fragment lowering keeps its exception and may gain certified
  passes.
- The improvement loop's rungs (LLP 0008) share the fleet with phases 0–2
  rather than pause.

## 8. Alternatives

| Alternative | Why not first |
|---|---|
| Stay verification-first, proving each speed layer per program | The proved lexer moved from 2.8× to 2.5× while unproved images reached 0.95×. Per-program speed proofs do not carry to the next program. |
| A general CPU backend of our own (the draft's recommendation) | All three seats rejected it: LLVM's optimizer is the product on non-fragment code, it worsens goal 3, and controlling the optimizer does not by itself make certification affordable |
| LLVM IR emission instead of C | Possible later inside the speed path; C through clang already carries the facts that matter first |
| GPU kernels in a foreign language (MSL, WGSL, Slang) bound from Laser | LLP 0001.013 §5's first route; stays supported for existing shaders. Laser cannot check, fuse or prove across the boundary. |
| Tile kernels or SIMT in phase 2 | A GPU compiler; no product kernel yet needs matrix hardware |
| A separate array language (Futhark, Halide) | A second language, adapters and tooling. Revisit if bulk operations inside Laser prove too complex. |
| MLIR as the GPU substrate | Decided when tile kernels are needed |

[inferred] Mojo (LLP 0003.013) is the nearest competitor to this
direction: a systems language for CPU and GPU, built on MLIR. Laser's
difference is the proofs.

## 9. Decisions for ccheever

| # | Decision | Panel | Recommendation |
|---|---|---|---|
| 1 | Goal order: does measured performance lead, ahead of verification? | **Split.** GPT: yes, provisionally, on product workloads (0.75). Claude: no; keep the order and headline the distance to hand-tuned code on fragment kernels with proofs (0.75). xAI: no; lead with T1-proved speed on product hot paths against the best Rust arm (0.74). | Keep the order. Adopt §2's two numbers, which serve either reading. |
| 2 | CPU backend | All three: no general backend of our own. GPT and xAI: C/LLVM for speed; Claude: fragment backend plus C for the rest. | §4.4: both paths, compared on equal inputs |
| 3 | First GPU target | All three: Metal (0.84–0.98) | Metal, bulk operations only |
| 4 | Budget | All three: stop route (b)'s lexer-only layers. GPT: fund the checker experiment first; Claude: only if passes become schedule-parametrized and certified; xAI: no checker until a pass exists on two programs | Stop them; fund phase 3 as §4.3 rule 3 defines it |
| 5 | Scope fence | All three: allow restricted MSL emission; none supports a general backend of our own | §7 |

[inferred] On decision 1, the strongest argument for leading with speed
(GPT seat) is that product workloads are the goal and speed on them is
measurable now. The strongest argument against (Claude seat) is that speed
alone is where Laser is least differentiated: agents can tune Rust too, and
the claim nobody else can make is fast code that arrives proved.

## 10. Open questions

- Which snapback4 and Exposé paths, and are they in the fragment?
- Does JSON fit the fragment, or does it need allocation the fragment
  lacks?
- Can selected LLVM outputs for fragment kernels be validated as cheaply
  as our own lowering's (§4.4)?
- Which numeric contract does the SVG pipeline's incumbent actually meet
  on Metal?

## 11. Panel record

### 11.1 Pass 1

[observed] Three seats sat on the draft as written, mutually blind: GPT
(gpt-6-astra, max), Claude (claude-fable-5-1, xhigh) and xAI (grok-4.7,
xhigh). Muse was probed the same day and refused access. Packet and
reviews: [input](reviews/0010-faster-than-rust-cpu-and-gpu.panel-input.md),
[GPT](reviews/0010-faster-than-rust-cpu-and-gpu.astra.md),
[Claude](reviews/0010-faster-than-rust-cpu-and-gpu.fable.md),
[xAI](reviews/0010-faster-than-rust-cpu-and-gpu.grok.md).

[inferred] Agreed by two or more seats, and adopted:

- **No general CPU backend of our own** (all three) → §4.4.
- **The ratchet's economics were assumed:** certificates may hold as much
  work as proofs, coverage does not compose, and one-off search wins never
  certify (all three) → §4.3.
- **"Parallel equals serial" covers only independent operations;** scan,
  sort and reductions need their own proofs (Claude, GPT) → §5.4.
- **The headline mean against idiomatic Rust is the wrong number;**
  measure product paths against the strongest Rust (Claude, xAI; GPT's
  goal answer also names product workloads) → §2.
- **Narrow phase 2** (Claude explicitly; GPT: a small operator set) →
  §5.2.
- **Metal first; stop the lexer-only layers** (all three) → §5.5, §7.

[inferred] Raised by one seat, checked and adopted:

- GPT: race and barrier conditions have no runtime check, so "failure
  costs a check" cannot govern them. Holds → §4.2.
- GPT: Laser's shader lowerer is itself trusted. Holds → §5.4.
- xAI: device flush-to-zero breaks one serial meaning. Holds against LLP
  0001.013 §7's own observation → §5.3.
- xAI: the measured win came from unproved image changes, and the
  certification tax may cancel it. Holds against §1.1's table → §1.1, §4.5.
- xAI: the suite omitted snapback4 and Exposé. Holds → §2.
- Claude: three of the levers are available to Rust by flags. Holds
  (`&mut` no-alias, LTO, PGO) → §2, §3.
- Claude: the GPU win mechanism is fusion and residency, not one kernel.
  Holds → Summary.

[inferred] Split: goal order (§9). Pass 2 reviews this revision.
---

Report only fundamental issues: wrong problem, wrong approach, a load-bearing
assumption that does not hold, a materially simpler design, a constraint that
breaks it. At most five, most serious first. For each: the issue, why it is
fundamental, and what you would do instead.

Do not report nitpicks, naming, edge cases, or details that implementation will
surface. If you have no fundamental concerns, say so — that is a useful answer.
For the decisions in §9: state which option you would choose for each and your
confidence as a number.
