<a id="what-fire-does-not-do"></a>

# What Laser Does Not Do

## The current bar

Keep one coherent language and toolchain, preserve its rationale, and verify
the structure of the repository in under 60 seconds. Since 2026-12-29 that
language is the one in `r/` ([LLP 0068](../llp/0068-laser-s.rfc.md)). What is added to it goes by
[LLP 0068.013 §3](../llp/0068.013-getting-better.rfc.md#3-rules-for-adding-something).
The sections below are older than that and tell how the scope moved. Where
they speak of v0, v2 or K, they are history.

## Not building in this adoption

- A general-purpose compiler backend of our own. v0 (LLP 0007) implements a
  checker, the Pilot interpreter, and a first native path that hands C or Rust
  to an existing compiler; JavaScript and Wasm targets remain unallocated. The
  one exception is the verified lowering of LLP 0002.003's designed fragment
  to Arm64 (scope change below); it lowers only that fragment, emits only
  images its theorem covers, and does not replace the C and Rust paths.
- A separate Laser scripting dialect or a permanent TypeScript-only application
  tier. One Laser source language is the goal; JavaScript/TypeScript is an
  interop surface while adoption proceeds.
- A replacement package registry. npm stores packages; Chandler is a proposed layer over it.
- A custom package publishing service or npm scope registration.
- A choice of implementation language or compiler framework by implication from these tools.
- A full native/LLVM backend, remote Sunfish cache, GPU compiler, or SMT solver integration.
  LLP 0010's bulk-operation path and tile compiler for Metal are the GPU exceptions (scope movements below).
- A web UI for Chandler or Pilot, or a hosted deployment.
- Claims that syntax outside the v0 subset is accepted, that contracts are proved, or that product performance targets are met. v0's measured budgets are recorded in LLP 0007.

The larger compiler, cache, verification, and interop ideas remain in LLP 0001
as proposals. Mentioning them there does not allocate an implementation project.

## Process not doing

- No document-before-code gate or requirement to implement every item in an RFC.
- No speculative subsystem LLPs without an authorized research/design task.
  The current corpus and its revision are requested language planning.
- No required panel or multi-model review for routine edits.
- No duplicate live issue tracker, boards, sprints, assignment system, or scoring registry.
- No lane manifests, authority maps, debt ledgers, or per-PR process metadata.
- No additional dependency manager or application framework just for repository checks.
- No global skill installation, automatic upstream updates, or overwriting locally edited skills.
- No gates slower than 60 seconds; slower verification must run asynchronously.
- No copying the entire upstream LLP corpus into Laser's working set.

## Deliberately worse

The initial implementation scope is small and the language is unstable. Legacy
Laser-version compatibility is deferred before 1.0; adapters to incumbent
languages and preservation of application wire/storage data are adoption needs. The first product budget is provisional
until a runnable Pilot workload can be measured. Foundation stays empty while
the root is Draft, rather than presenting generated rationale as ratified truth.

## Moving something off this list

Name what it unblocks and what work or apparatus it displaces in the same change.
Update the relevant LLP when the actual design changes.

## Scope clarification — 2026-10-20

ccheever requested a review and revision toward replacing Rust and TypeScript
across our software, then proposed exact2 and snapback4 as the concrete goal.
This authorizes the planning update and displaces the permanent TypeScript
light-tier assumption. It unblocks application-language, host-runtime, and
migration design focused on those products. A compiler, consumer repo rewrites,
new checks, a new registry, GPU/hardware backends, and remote cache
infrastructure remain unallocated. Features beyond the target products' needs
remain later opportunities.

## Scope extension — Exposé, 2026-10-20

ccheever added Exposé, the operating system, to the target set during the
250-idea research task. This displaces the two-product-only scope and unblocks
planning for native OS services, IPC, authority, lifecycle, and hardware-facing
components. A first-party Exposé inventory is still needed. Linux/vendor
replacement, device operations, and an OS port remain unassigned; compiler
implementation and the existing deferred infrastructure remain deferred.
High implementation cost alone is not a reason to discard a research idea
with an interesting property or large potential benefit.

## Scope movement — v0 implementation, 2026-10-21

ccheever asked for the first working version of Laser to be built from the
LLPs, delegating decisions to the orchestrating agent. [LLP 0007](../llp/0007-v0-implementation.plan.md)
assigns that implementation: a `laser` executable that checks, formats,
runs, and tests the subscription slice of LLP 0001 §8.2 under Pilot. This
moves "a compiler, runtime, or backend" and "claims that sample syntax is
accepted" off the list for the v0 subset only, and displaces the link to
LLP 0006.039 in the working set. It unblocks M1 evidence and the M0 oracle.
A compiler build/test gate joins `caps` only inside the 60-second budget.
C lowering, Wasm, JavaScript emit, caching, the registry, and verification
stay deferred.

## Scope movement — first native path, 2026-10-22

ccheever asked for a bounded Pilot profiling pass followed by native
compilation ("keep going, then start the native path"), on a proposal that
made native execution the next milestone. [LLP 0007](../llp/0007-v0-implementation.plan.md)
records the work: decision 37's two emitters (C lowering and Rust emit) of
one native IR, for the key encoder's subset, compiled by the system `cc` or
`rustc`, with `laser build`/`laser test --target native`. This moves C
lowering off the list for that subset only and pulls step 14 of LLP
0001.018 §8 ahead of step 13 (lockstep projections). It unblocks native
throughput, memory, and build-time evidence. It displaces further Pilot
speed work beyond the profiling pass (no bytecode VM or JIT). The full
native lowering of step 15, objects, the cycle collector, JavaScript emit,
Wasm, caching, the registry, and verification stay deferred.
On 2026-10-23 ccheever extended it ("keep going onto records, etc."): the
same path now lowers `value` records and non-generic methods, and compares
every lowerable conformance fixture against Pilot. Objects followed the same
day as reference-counted cells with Pilot's access reservations; the
object-domain cycle collector stays deferred (LLP 0007 P41).

## Scope movement — the improvement loop, 2026-10-23

ccheever asked for a plan, as an RFC, for an open-ended loop that keeps
making Laser better for exact2, snapback4, a SQLite-replacement database, a
game engine, TigerBeetle, and an AOT TypeScript compiler, then exempted it
from the design-document freeze and asked it to start.
[LLP 0008](../llp/0008-improvement-loop.rfc.md) records the process and its
panel reviews. This moves "scoring registry" off the process list for one
artifact only: a ledger of observed measurements (`ladder/*/measures.jsonl`
and the summarizing `scripts/ladder.mjs`, not a blocking check), which
displaces the ad hoc scratch-package measurements LLP 0007 used. It also
adds `ladder/` directories holding the measured programs and their diaries.
Builds the loop runs stay inside the planned sequence of LLP 0001.018 §8;
anything beyond it remains a directional change under LLP 0008 §3.6. The
deferred infrastructure, the registry, verification, and the OS port stay
deferred.

## Scope movement — verification stage 0, 2026-10-23

ccheever requested the key encoder's executable Lean semantics, checked
extraction (`laser lean`), differential comparison (`laser verify`), and an
async corpus script through LLP 0008. [LLP 0002.001](../llp/0002.001-semantics-stage-0.plan.md)
records the bounded assignment. This unblocks a second oracle for that test
slice and displaces verification's wholly deferred status for it. It adds no
blocking check. Whole-language semantics, checker soundness, compiler
refinement, host effects, and user-program proof automation remain later stages.

## Scope movement — verification stage 1a experiment, 2026-10-23

[inferred] The Build 5 assignment authorizes a shallow translation of the
stage-0 checked value slice, construct/corpus validation, and opt-in
`laser prove` obligations with a cheap-first Lean ladder and explicit open
assumptions. This unblocks the key-encoder proof-cost walkthrough and displaces
user-program proof automation's wholly deferred status for this experiment.
It adds no gate and changes no Pilot/checker behavior. General adequacy,
contracts/old snapshots, inferred loop invariants, schema/footprint proofs,
termination, the agent/corpus prover, whole-language semantics and compiler
refinement remain deferred; LLP 0002.001 records the delivered boundary.

## Scope change — the verified fragment lowering, 2026-10-24

[confirmed] ccheever approved this change on 2026-10-24 ("yes S3 can
start"). [inferred] Drafted by the orchestrating agent, as LLP 0002.003 §4
requires before S3 starts. It moves "a compiler backend of
our own" to "a general-purpose compiler backend of our own". **It unblocks**
S3 of LLP 0002.003: a near-identity lowering of the designed fragment
(`showcase/FRAGMENT.md`) to Arm64 words, a register-allocation checker, the
encoder, a Mach-O image writer and the whole-function theorem, then the
showcases that reuse them (UTF-8 validation, JSON, a decompressor). It
adds `validator/` lowering code and an asynchronous lane; no gate. **It
displaces** the lanes S3 occupies, about four to six weeks of agent time
by the LLP's estimate (likely less at S1's measured pace), which would
otherwise run LLP 0008's improvement-loop rungs; those rungs pause while S3
runs rather than sharing the fleet. **It does not allocate** a general
optimizer, other targets (x86-64, Wasm, JavaScript), replacing the C or
Rust emitters, or lowering anything outside the pinned fragment; those
stay on this list.

## Scope movement — GPU bulk operations, 2026-10-27

[confirmed] ccheever accepted the panel's recommendations for LLP 0010 §9
decisions 1–5 ("go with the panel recs for decisiosn 1-5"). Decision 5 moves
"GPU compiler" off the list for one path only: Laser bulk operations (map,
stencil, gather, checked scatter) and the primitives composed from them,
emitted as Metal Shading Language under LLP 0001.013's host contracts. **It
unblocks** LLP 0010 phase 2, which measures Exact's SVG filter pipeline
against its hand-fused Metal arm. **It displaces** fleet capacity. Route (b)
of LLP 0002.003.001 continues, because ccheever overrode decision 4's stop
(§7.8 there), and it shares the fleet with phase 2. So does the
improvement loop, which does not pause. **It does not allocate** a general-purpose compiler
backend of our own, which stays on this list while whole-program speed goes
through the C path and clang. Nor does it allocate other GPU targets, SIMT
kernels, or a tile compiler. The tile compiler moved separately (next
section). No blocking check is added.

## Scope movement — the Metal tile compiler, 2026-10-27

[confirmed] ccheever, 2026-10-27, after the tile panel advised deferring it:
"let's build the tile compiler now". This moves "GPU compiler" off the list
for one more path: LLP 0010 §5.7's tile compiler for Metal. That is a small
tile IR in `crates/laser-tile`, schedules searched on the device, MSL plus a
host driver built by the system toolchain, and a race and barrier checker
on the emitted code. **It unblocks** LLP 0010 §5.7.6, which builds and
measures inference kernels for local models in Exposé against MLX and
llama.cpp. **It displaces** Studio B lane capacity, which it shares with
route (b), S6 and phase 2, and it puts phase 2's bulk path behind the tile
host driver it reuses. **It does not allocate** other GPU targets, SIMT
kernels, a heuristic GPU optimizer, MLIR, or a general CPU backend. No
blocking check is added. Tests outside the 60-second gate run
asynchronously.

## Scope reset — Laser v2 clean-slate restart, 2026-12-11

[confirmed] ccheever, 2026-12-11: archived Laser v0 (`archive/v0-2026-12-11`,
working tree cleared) and restarted Laser around lessons from `ibex3` and
`.ibx.ts` ([LLP 0011](../llp/0011-laser-v2-ibex3-systems-partner.rfc.md)).
Laser v2 pairs with `ibex3` (replacing Rust as the native lower half of our
stack rather than replacing TypeScript). Permanent v2 non-goals until measured
evidence forces them: general tracing GC or cycle collector, Rust-style `'a`
lifetime parameter graphs, proc-macros / arbitrary `build.rs` execution, dynamic
mid-program algebraic effect handlers / multi-shot continuations, wildcard
imports, and a general custom CPU backend (only considered if cached Clang `-O0`
+ `lld` misses the `< 150 ms` dev incremental budget on Target B). No blocking
check is added.

## Scope movement — freestanding Tier-1 C11→`wasm32` spike, 2026-12-11

[confirmed] ccheever, 2026-12-11 ("yes and yes, let's go"): authorizes Step 5.3
of [LLP 0019.000](../llp/0019.000-phase-5-big-step-soundness-real-consumer-and-edge3.rfc.md)
— a bounded freestanding Tier-1 `--target=wasm32` spike routing Laser's existing
ISO C11 output through system Clang (`clang --target=wasm32 -nostdlib -ffreestanding -DLASER_FREESTANDING`)
into `.wasm` modules tested under Node.js `WebAssembly.instantiate` (`Native -O3 == ASan -O0 == Pilot == Wasm32`).
**It unblocks** empirical validation of browser/WebAssembly portability and `.wasm`
code-size budgets for verified Tier-1 kernels (`examples/slab_scan.lsr`, `std/sha256.lsr`).
**It displaces** no Phase 5 priority (executed only after Steps 5.0–5.2 close).
**It does not allocate** a custom Wasm compiler backend, WASI/Tier-2 allocator runtime,
JavaScript emit, or Component Model bindings. No blocking check is added.

## Scope movement — generic freestanding Wasm CLI flags & `target_c_exact_drawer`, 2026-12-11

[confirmed] ccheever, 2026-12-11 ("2. authorized"): authorizes Step 6.3 of
[LLP 0020.000](../llp/0020.000-phase-6-consumers-lean-repair-and-4arm-fuzz.rfc.md) —
minimal generic freestanding `--target=wasm32` CLI options (`--wasm-export`, `--wasm-ld-arg`,
`--wasm-opt-size`, `--wasm-shim`, `--wasm-custom-section`, and dropping `-Wl,--allow-undefined`)
plus a dual-target Native + Wasm32 benchmark drawer in `targets/target_c_exact_drawer` gated by
the Stage 6.3a Brotli `<= 2,048 B` feasibility spike.
**It unblocks** a second real consumer proof point (browser-safe zero-import Wasm + native parity
against `exact3`'s Caltrain rectangle drawer ABI).
**It displaces** no Phase 6 soundness or `ibex3` deliverable (executed after Steps 6.0a–6.2 close).
**It does not allocate** a custom Wasm backend, any `exact3`-specific mode inside `laserc`,
WASI/Tier-2 heap runtime, or JavaScript emit. No blocking check is added.

## Scope movement — Wasm storage for Exact3, 2026-12-15

[observed] Charlie Cheever requested removal of compiler limitations
blocking the Exact3 port on 2026-12-15. [Request 09](https://github.com/ccheever/laser/blob/ff3c572c6e5741613aaaebf9c3cf221f6aa1b16e/examples/exact3/feedback/COMPILER-REQUESTS.md)
identifies freestanding growable storage as a blocker across 17 lanes.

[inferred] The [bounded trial](../llp/0041.006-wasm-container-storage.rfc.md)
extends the existing Clang path to internal Arena and Pool storage in
unshared Wasm memory. It unblocks common container source across native
and Wasm. Defer persistent host ownership, shared memory, a public
allocator, WASI and a new backend. No production switch or new gate.

## Scope movement — independent language experiment, 2026-12-17

[confirmed] Charlie Cheever requested the [parallel clean-slate
experiment](../llp/0049-clean-slate.research.md). [inferred] This
unblocks a stand-alone language and bounded Arm64 compiler experiment
in `examples/alternate/`, including executable tests of linked code.
It displaces the completed window checker trial from the working set.
Keep the main language, application ports, build and distribution
unchanged. A general production backend and new gates stay deferred.

## Scope movement — five language experiments, 2026-12-17

[confirmed] Charlie Cheever requested [five parallel clean starts](../llp/0049.000-five-starts.research.md).
[inferred] This extends the independent experiment to five isolated
native prototypes, their comparison and a second iteration inside
`examples/starts/`. The current link points to the five-way follow-up.
It also links the completed Tide study. The window checker leaves
the working set and the structured transfers trial was already archived. General production backends, new gates,
distribution and application switches stay deferred.

[observed] The [comparison on new programs](../llp/0049.000-five-starts.research.md#six-languages-on-new-programs)
adds the follow-up experiments in `examples/crossing/`. The only
compiler change corrects a false rejection in the existing experimental
K region checker. Production selection stays unchanged.

## Scope movement — authored public entries, 2026-12-18

[observed] Charlie Cheever asked to give K authors maximum
control and test it against independent assembly with the
compiler frozen. The [line reproduction](../llp/0049.019-frozen-line.research.md#decision)
could not select an authored graph as the public procedure.

[inferred] Extend the experimental Arm64 build with
[explicit public entry selection](../llp/0049.019.001-public-machine-entry.rfc.md).
Keep default compilation, existing private graphs, port adoption
and production Rust unchanged. The paired views trial leaves
the current reading list. No backend replacement or new gate.

## Scope movement — inspect whole authored entries, 2026-12-18

[observed] The [frozen reproduction](../llp/0049.019-frozen-line.research.md#decision)
could not express both complete public routines. [inferred]
[Inspect bounded Arm64 procedures](../llp/0049.019.003-whole-procedures.rfc.md)
using the installed assembler and the existing linked interval
reader. This unblocks the disclosed control experiment. Keep
native selection, general backend work and application adoption
unchanged. The open-callers experiment leaves the current list.
No new blocking check.

## Scope movement — Laser R, 2026-12-22

[confirmed] Charlie Cheever, 2026-12-22, asked to build Laser R and
to build our SQL database in it, "to try to learn". This moves "SMT
solver integration" off the list for `r/` only, where the prover that
Kani brings is asked on demand and never decides what runs. It
unblocks the trial and the rules that
[LLP 0065](../llp/0065-one-question.rfc.md#what-i-would-do-next) set for
it. It displaces the author trials of Laser Q, which are shelved. Laser
P stays the language of the product, and no blocking check is added.

[confirmed] On the same day Charlie Cheever asked for maximum control in
R, and for agents to be able to "drop down to the lowest levels". So
[LLP 0065.002](../llp/0065.002-maximum-control.rfc.md) could try a second,
fast version of a single function, written by hand. [observed] It was
tried, failed the rules that had been set for it, and is
[out again](../llp/0065.002.008-fast-beside-plain.rfc.md#why-it-is-withdrawn).
So this stays closed: a function in C or assembly behind an `extern fn`
has only the checks of its author. New features for the database in R
wait for Charlie Cheever's word on the next trial. No blocking check is
added.

## Scope movement — Laser S arithmetic leaves, 2026-12-29

[confirmed] Charlie Cheever requested the [nine experiments](../llp/0068.031-control-and-proof.research.md)
including direct emission. [inferred] One standalone ARM64 arithmetic
experiment unblocks a comparison of handwritten, Clang and directly
emitted words with the same reader. This replaces work on a general
backend in this cycle. Production backend replacement, machine-wide
verification, consumer adoption and new blocking checks stay deferred.

## Scope movement — Laser S becomes main, 2026-12-29

[confirmed] Charlie Cheever, 2026-12-29: "Let's promote S to be what the main branch of the laser repo is about."
[inferred] It unblocks one language for all work: the port of Ibex 6S
([LLP 0068.026](../llp/0068.026-ibex-6s-pure-laser.rfc.md)), the improvements
that its authors ask for, and later Exact3, Exposé and Snapback. It
displaces Laser K, its compiler, its Lean files and its ports, which leave
the tree and stay at the tag `archive/k-2026-12-29`. New work on K, O, Q
and R is off the list. Laser P stays what our SQL database uses and lives
on its own branches. No blocking check is added.
