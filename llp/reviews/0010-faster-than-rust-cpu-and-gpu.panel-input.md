# LLP 0010 — panel input (frozen packet)

**Document:** [LLP 0010](../0010-faster-than-rust-cpu-and-gpu.rfc.md), the draft of 2026-10-27 before review
**Date:** 2026-10-27 (Pacific)
**Seats asked:** GPT (codex exec, gpt-6-astra, max, read-only), Claude (claude -p, claude-fable-5-1, xhigh, tools disallowed), xAI (grok, grok-4.7, xhigh, read-only sandbox). Muse was probed the same day and refused ("model `muse-wonder-full` does not exist or you lack access"), so the panel sat three.
**Method:** `panel` skill; all seats mutually blind; one pass on this exact text; repository at 9f253a7ff94f27ed394928df701f6ae00cba17d4 plus the uncommitted draft
**Packet SHA-256:** `cb663d9d45bdfdf3a3a00c6b8f4a2651436c5a5da00ac1c6b1d1230cd17ce282`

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

The document under review follows, as drafted before review.

---

<a id="llp-0010-faster-than-rust-on-cpus-and-gpus-with-proof-as-a-ratchet"></a>

# LLP 0010: Faster than Rust on CPUs and GPUs, with proof as a ratchet

**Type:** RFC
**Status:** Draft
**Systems:** Language, Compiler, Pilot, Interop
**Author:** Claude (Opus 5.5), requested by ccheever
**Date:** 2026-10-27
**Related:** LLP 0000.000 (the five goals), LLP 0001.013 (GPU computation, the covering design for device contracts), LLP 0001.001 (variants), LLP 0002.000 (verification), LLP 0002.003 and LLP 0002.003.001 (the validated backend and its measurements), LLP 0003.013 (Mojo), LLP 0003.015 (LLVM and MLIR), LLP 0003.048 (Bend), LLP 0006.033 (device memory), LLP 0009 (the verified core), [NOT-DOING](../rules/NOT-DOING.md)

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

[inferred] The proposal has three parts.

1. **Make "faster than Rust" a measured claim on a fixed suite,** CPU and
   GPU, against three Rust arms per program: idiomatic, best crate, and
   hand-tuned. Pursue it through our own backend and per-kernel agent
   search, not through LLVM.
2. **Make proof a ratchet, not a gate.** Optimizations ship when
   differential testing passes. Each is designed to emit a certificate that
   one small checker can validate, so certification can become the default
   later without redoing the optimizer. Source-level safety proofs are the
   default from the start, because they make code faster: a proved bound
   deletes a check, and an unproved one keeps its check and is reported, not
   rejected.
3. **Make GPUs first class through the same fragment.** GPU kernels are the
   most fragment-shaped code there is: no heap, no recursion, fixed layouts,
   bounded loops. Kernels are written in Laser as bulk operations, with a
   tile-level layer below them. They carry source-level proofs of bounds,
   race freedom and barrier uniformity, and a generic "parallel equals
   serial" theorem proved once. They are emitted as vendor shader source.
   GPU proofs stop at the vendor compiler, which stays trusted.

[inferred] The honest answer to "does Laser support GPUs first class
today": **no.** LLP 0001.013 designs the device contracts and its
experiments ran on real hardware, but through C++, Swift and Rust over
Metal. No Laser program has run on a GPU, and NOT-DOING excludes a GPU
compiler. The answer to "can it": **yes, and more naturally than Rust**,
because the restrictions that made the lexer cheap to verify are the ones
GPU kernels impose anyway.

## 1. Where we are

### 1.1 CPU speed

[observed] On the exact2 lexer (LLP 0002.003 §S0, Studio A), time
relative to hand-written NEON (arm (b)): idiomatic Rust 1.85×, Laser's C
output through `clang -O3` (arm (c)) 1.89×, on `dev-accepted.cat`. Arm (c)
is therefore a fair stand-in for idiomatic Rust on this program. Rust is
slightly ahead on the per-file geometric mean (2.02× against 2.29×).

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

[inferred] Unproved, our own lowering already beats idiomatic Rust on one
program by about 5%. Proved, it is 2.5× behind. The gap is the cost of
certification, paid one optimization layer at a time: route (b)'s
remaining layers are priced at 86–150 lane-hours to reach about 1.36×
(§7.6), with a proved layout layer at 12–38 more. Estimates are noisy in
both directions: layer 1's last 12-hour estimate closed in 58 minutes
(§7.7), while earlier estimates ran up to 4× over.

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

[inferred] A claim about one lexer is not a claim about a language. The
claim is a number on a fixed suite:

| Program | Why | CPU or GPU |
|---|---|---|
| exact2 lexer | Existing arms, proofs, records | CPU |
| UTF-8 validation | Existing proved kernel at simdutf parity | CPU |
| JSON parse | The planned second program; simdjson and serde_json arms | CPU |
| Hash-table workload (count, join) | Pointer-free but irregular memory | CPU |
| Sort and scan/compaction primitives | The bulk operations GPUs need | both |
| Exact's SVG filter pipeline | A real consumer with existing Metal, Rust and Core Image arms (LLP 0001.013 §7.1) | GPU |
| A decompressor | Serial dependency chains, branchy | CPU |

[inferred] Each program gets three Rust arms where they exist: idiomatic
safe Rust, the best published crate, and a hand-tuned arm (SIMD
intrinsics, or for GPU programs a hand-written shader). The headline is the
geometric mean against idiomatic Rust; the honest secondary number is the
ratio to the best crate. Matching hand-tuned code is the ceiling, since no
compiler beats hand-written machine code in principle; the claim there is
reaching it more cheaply.

[inferred] For GPU programs the comparison is end to end: input on the
host, output observed by the host or retained for the next stage, as LLP
0001.013 §3 requires. Rust's own GPU route mostly means writing kernels in
another language (WGSL, MSL or CUDA C++) behind `wgpu` or vendor bindings.
That is the arm, and it is where a first-class kernel path can beat Rust on
programs with parallel portions, not by out-compiling rustc on the CPU.
This characterization of Rust's GPU ecosystem is the author's knowledge as
of mid-2026, not inspected for this document.

## 3. Why a narrow language can beat Rust

[inferred] The narrowness that makes verification cheap also makes
optimization easy. Five levers, each with a measured or cited basis:

1. **Checks that proofs delete.** At `-O3`, clang kept 230 outlined trap
   stubs in the lexer's lexing function that proved bounds would delete
   (LLP 0002.003 §S0 reviews). Rust keeps bounds and overflow checks or
   needs `unsafe`.
2. **No aliasing and a closed world.** The compiler may specialize every
   call, keep state in registers across helpers, and choose layouts, with
   no ABI boundary inside a program. The register-state images ran fewer
   instructions than clang (52.6 M against 64.0 M, §7.3).
3. **Profile-guided layout by default.** Block layout alone took the
   best image from 1.20× to 0.95× (§7.4). Most Rust builds never use PGO.
4. **Per-kernel agent search with a checkable reference.** The S4 search
   reshaped the lexer and kept only variants that agreed with the frozen
   IR. No compiler spends tens of agent-hours on one hot loop; we can,
   because each candidate is checked against the specification.
5. **First-class data parallelism.** Ownership-checked bulk operations
   have serial meaning and are eligible for SIMD, threads or a GPU without
   a separate kernel language (§5).

## 4. Proof as a ratchet

### 4.1 Two kinds of proof, two different costs

[inferred] *Source proofs* show the program meets properties of its own:
no traps, bounds hold, writes are disjoint, outputs are correct. *Image
proofs* show the machine code refines the program. Source proofs barely
conflict with speed and often fund it, since a proved fact is permission to
drop a check. Nearly all the tension is in image proofs: every optimization
changes the code and must be justified, which is why the proved lexer is
2.5× behind the unproved one.

### 4.2 Four tiers

| Tier | Meaning | Default? |
|---|---|---|
| T0 Checked | The checker accepts it; tests and differential checks pass | Always |
| T1 Safe by theorem | Bounds, arithmetic, disjointness and barrier facts proved where automation succeeds; each unproved site keeps its runtime check and is reported | Default from the start |
| T2 Image certified | The shipped CPU image carries a checked certificate that it refines the program | Default once it costs minutes, not hours |
| T3 Functional | The program meets a stated specification | Opt in |

[inferred] T1's rule is the reconciliation: **failure to prove costs a
check, not a build.** The report lists every residual check, so agents and
reviewers can spend proof effort where a profile says checks are hot.

### 4.3 Certificates instead of proved passes

[inferred] Proving each optimization pass once (CompCert's route) is
expensive and historically lags optimizing compilers: CompCert runs at
roughly `gcc -O1`. Translation validation per build scales better. Each
optimization emits a witness, such as a block permutation, a register map,
a simulation relation or an inlining map, and one small trusted checker
validates it against the Arm64 semantics. That checker is "checker C",
deferred since S4 (§4); the layout pilot's block-permutation checker (§7.6)
is its first piece. Proof cost then scales with the number of certificate
kinds, not with optimizations times programs.

[inferred] The ratchet: every new optimization ships with a proof, a
certificate format, or an "uncertified" label and a date. The reported
metric is the fraction of shipped instructions covered by a certificate.
Provable by default arrives as that fraction reaches 100%; it is not a
rewrite at the end.

### 4.4 Our own backend, not LLVM

[inferred] Emitting LLVM IR with facts Rust cannot state (proved bounds,
no aliasing, whole-program visibility), then applying PGO and BOLT, is
probably the fastest route to beating rustc on the CPU, since rustc uses the
same backend with less information. It also closes T2 off, since LLVM
cannot be validated end to end in practice. **This RFC recommends our own
CPU backend:** it already beat clang by 5% unproved, and every pass can be
designed to emit a certificate. LLVM stays useful as a comparator arm. The
cost is slower progress at first.

### 4.5 Where tension does not go away

[inferred]

- **One-off agent tricks** need one-off proofs unless they are expressed
  through certified passes or the 128-bit lane surface (LLP 0002.003).
- **New features** (general pointers, concurrency, a memory model, foreign
  calls) each cost semantics work. Until it is paid they sit behind a
  labeled boundary, like Rust's `unsafe`.
- **Certification cost.** Kernel replays took 1.5–2.6 hours and about 67 GB
  (LLP 0002.003.001 §4). T2 as a default needs 10–100× cheaper checking,
  incremental replay, or both, run asynchronously per the 60-second rule.
- **Expected residual.** Certified code will probably trail uncertified
  code by 5–20% on the most heavily tuned kernels.

## 5. GPUs first class

### 5.1 Why the fragment fits

[inferred] A GPU kernel has no heap allocation, no recursion, no dynamic
dispatch, fixed data layouts and bounded loops. Those are LLP 0002.003's
fragment restrictions, accepted there for verification cost. On a GPU they
are not a Laser choice but the hardware's. Expanding the language toward
general pointers costs proof machinery on the CPU (the tension in §4.5);
expanding it toward GPU kernels mostly does not.

### 5.2 The programming model

[inferred] Three levels, each lowering to the one below:

1. **Bulk operations** (LLP 0001.013 §2.1): map, reduce with a declared
   tree, scan, compaction, sort, gather, and scatter with checked disjoint
   destinations or a declared combine. This is where most code should live.
2. **Tile kernels:** a function over one tile of the iteration space,
   using whole-tile loads, stores, elementwise ops, reductions and matrix
   products. This is the level Triton and similar tile models converged on.
   It hides individual threads, which removes most races and lets the
   lowering target matrix hardware.
3. **Explicit thread-level code** (workgroup memory, barriers, atomics):
   admitted later, only behind the uniformity and race checks of §5.4.

[inferred] SIMT thread programming in the style of CUDA C++ is not the
default surface. It is the hardest model to check and the easiest to get
wrong.

[inferred] An illustrative shape, not proposed syntax:

```text
fn blur_row(src: Grid<f32>, dst: GridMut<f32>, k: Kernel5)
  parallel over (y, x) in dst.extent      // bulk operation, serial meaning
  writes dst[y, x]                        // injective index map: disjoint
  reads  src[y, x-2 .. x+2] clamped       // bounds proved from the clamp
= k.apply(src.window(y, x))
```

### 5.3 One meaning, three executors

[inferred] Every kernel has a serial meaning: the result of running its
iterations in order. Pilot runs that meaning on the CPU for the edit loop
(LLP 0001.013 §2.7). The native path lowers the same operation to scalar or
SIMD CPU code, to threads, or to a GPU. Where it runs is a strategy chosen
by configuration or by measured size thresholds (LLP 0001.013 §2.6), never
a change in meaning. On Apple's unified memory the CPU/GPU boundary costs
less but remains a synchronization point.

### 5.4 What is proved on the GPU, and what is trusted

[inferred] Proved at source, as T1 obligations:

- **Bounds** for every index, by the CPU machinery.
- **Disjoint writes:** the write index map is injective over the iteration
  space. For affine maps this is linear arithmetic, which Lean's `omega`
  decides.
- **Barrier uniformity:** every barrier is reached under uniform control
  flow, by a uniformity analysis like WGSL's.
- **Deterministic reductions:** the declared tree is evaluated identically
  on every executor.
- **Parallel equals serial:** one generic theorem, proved once, states
  that a race-free kernel whose iterations do not read each other's writes
  produces the serial meaning under any interleaving. Each kernel then pays
  only its disjointness and independence obligations. This is the "prove a
  layer once" economics of LLP 0009 applied to parallelism. Prior art
  exists for the per-kernel checks (GPUVerify, Faial); the shared theorem
  is the novel part.

[inferred] Trusted, permanently or for a long time:

- **The vendor shader compiler and driver.** Apple's GPU ISA and NVIDIA's
  SASS are undocumented. PTX and SPIR-V are documented, and PTX has a
  published formal memory model, but `ptxas` and the Metal compiler are
  closed optimizers. **T2 does not exist on the GPU.** The trusted base
  report names the vendor toolchain and version.
- **Device arithmetic.** LLP 0001.013 §7 observed subnormal flushing under
  safe math. Kernels that need strict IEEE behavior either use an emulated
  or integer contract, or are rejected for that device. Under the explicit
  variation contract, approximation must be declared.

### 5.5 Targets

[inferred] Emit vendor shader source first, the way the native path emits
C: Metal Shading Language first, because the fleet and the products'
primary hardware are Apple Silicon and LLP 0001.013's consumer evidence is
on Metal. Then WGSL or SPIR-V for portability and the browser, and PTX for
NVIDIA servers. MLIR's GPU dialect remains a possible implementation
substrate (LLP 0001.013 §2.7, LLP 0003.015). It is not chosen here because
it adds a large trusted dependency for a lowering whose trusted end is the
vendor compiler anyway.

### 5.6 Host side

[inferred] Unchanged from LLP 0001.013 §§2.3–2.6 and LLP 0006.033:
placement, resident pipelines, completion-owned leases, bounded admission,
failure at the boundary, and inspectable plans. This RFC adds no new host
contract; it adds the kernel path those contracts were waiting for.

### 5.7 Agent search on GPUs

[inferred] Tile sizes, layouts, fusion, and occupancy are a search space
where autotuning already beats hand choice. Agents propose strategies; the
serial meaning on Pilot is the reference; T1 proofs travel with the source.
Strategy changes do not change the kernel's meaning, so they need no new
proof, only re-checking of disjointness when tiling changes the index maps.

## 6. Plan

[inferred] Each phase has evidence and a stop rule. No phase adds a
blocking check.

| Phase | Work | Evidence | Stop or revise when |
|---|---|---|---|
| 0. The bar (about a week) | Register the §2 suite and its Rust arms on Studio A | Every arm span-equal or output-equal; recorded ratios | An arm cannot be made fair |
| 1. CPU speed | Turn the unproved lexer passes (register state, promotion, inlining, layout) into general passes over the fragment, each with a certificate format designed but not yet checked | Suite geometric mean against idiomatic Rust | Above 1.2× after the agreed box: reopen §4.4 (LLVM) |
| 2. GPU kernel path | Bulk operations and tile kernels in the fragment; MSL emission; Pilot serial meaning; disjointness and uniformity checks; the generic parallel-equals-serial theorem | Exact's filter pipeline and the scan/sort primitives against their Rust and Metal arms, end to end | Not faster than the Rust + hand-shader arm at product sizes: keep bulk operations, drop tile kernels |
| 3. Checker C | Certificate checker for the phase 1 passes, starting from the layout pilot | Certified-instruction fraction; replay time per program | Checking cost not falling toward minutes |
| 4. T1 by default | Source safety proofs on by default; residual checks reported | Speed gained by deleted checks, per program | Proof automation leaves most hot checks |

[inferred] Phases 0, 1 and 2 can run in parallel. S6 (front-end trust)
continues unchanged; without it "proved" means "proved from the IR".

## 7. What this displaces

[inferred] Route (b)'s remaining proof layers for the lexer (promotion,
recipes, integration: about 64–128 hours) and the proved layout layer stop
as lexer-specific campaigns. Their effort moves to phase 1's general passes
and phase 3's checker, which certify the same transformations for every
program. Layer 1 is already proved and stays.

[inferred] Proposed NOT-DOING movement, for ccheever's decision and not
applied by this RFC: "a general-purpose compiler backend of our own" and
"GPU compiler" move off the list for the fragment and its kernel
extension, with C and Rust emitters kept as references. The improvement
loop's rungs (LLP 0008) would share the fleet with phases 0–2 rather than
pause.

## 8. Alternatives

| Alternative | Why not first |
|---|---|
| Stay verification-first (status quo) | Each speed layer is proved per program before it ships. The proved lexer has moved from 2.8× to 2.5× while unproved images reached 0.95×. |
| LLVM for CPU speed | Fastest to "beats rustc", but forecloses T2 (§4.4). Kept as a comparator. |
| GPU kernels in a foreign language (MSL, WGSL, Slang) bound from Laser | LLP 0001.013 §5's first route; stays supported for existing shaders. Laser cannot check, fuse or prove across the boundary. |
| CUDA-style SIMT as the surface | Hardest to check, easiest to race; tile models carry the performance trend. |
| A separate array language (Futhark, Halide) | A second language, adapters and tooling. Revisit if one kernel model inside Laser proves too complex. |
| MLIR as the GPU substrate | Plausible later; a large trusted dependency now, for a lowering that ends at a trusted vendor compiler. |

[inferred] Mojo (LLP 0003.013) is the nearest competitor to this
direction: a systems language for CPU and GPU, built on MLIR. Laser's
difference would be the proofs: T1 by default and T2 on the CPU.

## 9. Decisions for ccheever

1. **Goal order.** Is "faster than Rust on the §2 suite" the leading
   measurable goal, with verification as the ratchet of §4? This reorders
   LLP 0000.000's goals 2 and 5 in practice without deleting either.
2. **Backend.** Own CPU backend with certificates (recommended), or LLVM.
3. **First GPU target.** Metal (recommended), WebGPU, or CUDA.
4. **Budget.** Stop route (b)'s lexer-specific proof layers in favor of
   phases 1 and 3.
5. **Scope fence.** The NOT-DOING movement in §7.

## 10. Panel record

[observed] Pending. The panel reviews this draft as written.

---

Report only fundamental issues: wrong problem, wrong approach, a load-bearing
assumption that does not hold, a materially simpler design, a constraint that
breaks it. At most five, most serious first. For each: the issue, why it is
fundamental, and what you would do instead.

Do not report nitpicks, naming, edge cases, or details that implementation will
surface. If you have no fundamental concerns, say so — that is a useful answer.
For the decisions in §9: state which option you would choose for each and your
confidence as a number.
