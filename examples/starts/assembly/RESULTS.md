# Frozen experiment: 2026-12-17, local Darwin Arm64

Implemented in approximately 13 minutes, using only local Python, clang, otool
and the installed rustc. No external packages, network, agents or git. All four
public programs are source definitions compiled by the same general compiler;
there are no entry-name or workload recognizers. No adoption or parity claim.

## Foundation and derivation

The core is a small typed assembly discipline: u64 values, opaque bounded memory
capabilities, permission-checked loads/stores, unsigned arithmetic instructions,
flags snapshots, local labels and ABI calls. Structured source lowers those
operations directly. Views derive from checked capability subdivision; reusable
functions derive from checked argument loans. Neither higher-level mechanism can
manufacture a pointer or bypass a memory check. This is a small executable design,
not a formal proof or a complete systems language.

`carry` uses independent lane streams. `solve` visits rows backwards and lanes
forwards. Its source computes each lane completely before changing that lane;
all dependencies read the same lane, so even self edges observe the prior row
value for the needed lane. The independent C oracle snapshots all four words
before writing the row, specifically exercising this equivalence. Edge filtering
is applied to each edge input after the ordinary-successor/defs computation.
Dirty initial outputs are rejected by solve before any write. Carry accepts them.

## Executed checks

`python3 -B test.py` passed on the frozen compiler:

* 1,500 deterministic randomized cases each for carry, unfold and compose,
  compared to C reference algorithms, including invalid lengths, dirty outputs,
  zero inputs, empty inputs and retained prefixes.
* 2,500 solve cases compared to a structurally different four-word snapshot
  oracle: cycles, self edges, ordinary and filtered edges, out-of-range register
  numbers, invalid targets, bad partitions/counts, dirty starts, limit zero,
  forbidden limit and convergence/exhaustion. Entire output arrays compared,
  including untouched suffixes. Random generators are seeded and reproducible.
* Ordinary reusable functions, dynamic subdivision, disjoint subview calls,
  access recovery after an early callee return, bounds failures, dynamic overlap
  refusal without edits, nested calls preserving x9, flags across another compare,
  wrapping arithmetic, scalar/SIMD agreement and short SIMD ranges.
* 17 invalid language examples: conflicting loans (including full bad.src),
  overlapping constant slices, edits through reads, unknown operations/values,
  impossible register demand, invalid exact instruction, recursion, fallthrough,
  type misuse, huge literals, break outside loop, unsupported division, flags
  misuse and reserved builtin definition.
* Fresh invalid CLI build produces no object. The checker refuses altered
  instructions, a modified BL destination, stale source and an object supplied
  instead of an executable. Corrupted copies are never executed.

The public object contains 5,008 instruction bytes, 5,544 file bytes. Latest
three-module build/check runs were around 0.11–0.13 seconds each; all objects
combined were 10,112 bytes. Public fixed frames, including saved FP/LR, are
144 B carry, 64 B unfold, 176 B compose, 304 B solve. The maximum public call
chain uses 320 B (compose plus carry). Data storage is supplied by the caller;
there is no extra heap or graph scratch allocation. Python/assembler process
memory and filesystem cache are separate build costs, not native frame costs.

## Linked instructions and transitions

Actual linked `unfold` disassembly includes the following sequence (addresses
vary by driver). This is deliberately shown with its overhead:

```text
ldr x10, [sp, #0x20]
str x10, [sp, #0x28]
mov x10, x9
mov x11, x10
ldr x10, [sp, #0x28]
eor x10, x10, x11
mov x9, x10
mov x10, x9
str x10, [sp, #0x28]
ldr x10, [sp, #0x18]
ldr x11, [sp, #0x8]
cmp x10, x11
b.hs failure
ldr x11, [sp]
add x10, x11, x10, lsl #3
ldr x12, [sp, #0x28]
str x12, [x10]
```

x9 holds the running decoded word across iterations. Buffer pointers and indices
remain distinct typed operands. Calls are real BL instructions: compose lends
views to carry then calls unfold. A pinned caller explicitly spills x9 before
BL and restores it afterward. Flags snapshots similarly cost MRS, a stack
store/load and MSR. SIMD control costs bounds checks and pointer construction
before its LDP/ORR/STP sequence. Exact NOP is emitted unchanged.

## Native timing, no parity

`benchmark.py` builds Rust with opt-level=3, panic=abort, and compares two source
schedules: four independent carries per row, and four separate lane streams.
Each paired sample processes 4,096 words 2,000 times. Order alternates between
samples. Unfold includes the same memcpy reset in both timings. Outputs are
compared before timing. These are local wall times, milliseconds:

| sample | Loom carry | Rust rows | Rust lanes | Loom unfold | Rust unfold |
|---|---:|---:|---:|---:|---:|
| 1 | 29.707 | 4.873 | 3.950 | 25.645 | 2.575 |
| 2 | 35.538 | 7.585 | 3.970 | 25.398 | 2.518 |
| 3 | 34.042 | 2.378 | 4.886 | 25.238 | 2.517 |
| 4 | 35.806 | 9.385 | 5.811 | 25.760 | 2.520 |
| 5 | 36.109 | 8.102 | 5.856 | 24.523 | 2.762 |
| 6 | 33.372 | 2.312 | 3.926 | 25.288 | 2.725 |
| 7 | 28.803 | 2.211 | 3.922 | 23.775 | 2.793 |

Large variability prevents precise ratio claims. Every pair shows a substantial
loss, not a noisy tie. Public assembly compilation took 47.8 ms in this run;
Rust benchmark object compilation 48.8 ms. Rust's three benchmark functions
occupy a 1,000-byte object; that differs in scope from the full public object.
An optimized clang C reference also beat Loom carry by a wide margin (roughly
0.5–1.6 ms against 7–9.5 ms for 500 repetitions).

These are baseline measurements, not independently tuned Rust, shipping Rust,
or expert assembly comparisons. Solve and compose timing comparisons and peak
build RSS remain unmeasured. Stack traffic, repeated checks and scalar control
lowering are clear optimization candidates; they have not been profiled or
repaired in this frozen build. Fast assembly/build time does not imply fast code.

## What the checker establishes

`check.py` rechecks current source, regenerates an object with the same compiler,
parses both Mach-O files and compares every byte inside each exported source
function's start/end range. It understands only direct ARM64 BRANCH26 call
relocations, resolves them against the named linked destinations, checks branch
range and BL encoding, and rejects unsupported relocations/formats. There is no
sidecar certificate to go stale. A source change that changes emitted code,
a different destination, a different instruction, missing symbols or a different
function extent is refused. Semantically irrelevant source changes may emit the
same bytes and legitimately pass.

This establishes exact source-translation identity and internal call destination
identity, conditional on the compiler, assembler and Mach-O reader. It does not
independently prove the source's algorithm, native instruction semantics, driver
behavior, stack availability, host promises, absence of races, or OS execution
integrity. It does not certify bytes outside source function ranges. Tests provide
behavioral evidence; the same compiler on both sides is not an independent
translation-validation oracle. There is a check-to-execution race if another
process can modify the executable. Trusted components include Python, this
compiler/checker, clang assembler/linker, Darwin ABI, hardware and host storage.

## False starts and limits

The first harness extracted disassembly by function label. Mach-O alias labels
at end/start boundaries caused otool to choose a different displayed name, so
that harness failed after native correctness tests had passed. It now extracts
by the actual symbol address ranges. No algorithm changes were needed.

A general raw-instruction escape was intentionally not implemented: validating
arbitrary memory effects and ownership transitions would exceed this experiment.
Only safe NOP is admitted as an exact word. Register control supports x9 only;
requesting x8 is rejected. Other limits include no structs, local arrays,
polymorphism, separate source compilation/imports, external declarations,
division, recursion, concurrency, general vector algebra, proofs of termination,
or unboxed failure types. Source diagnostics generally identify the construct;
parser errors carry line numbers, but all type errors do not yet do so.

## Laser K conjecture, based only on the brief's failed behaviors

Conjecture: the fundamental error is allowing evidence about types or source
shape to stand in for a relation between actual live machine state, capabilities
and effects at a boundary. Equal return types do not imply equal available
storage; a pin request is not proof that the emitted loop kept the value there;
two agreeing backends are not a correctness oracle. A permission must describe
which address and extent it authorizes, and every transition needs an explicit
cost and state meaning. Scheduling must preserve effect order and flags or
materialize their state. This conjecture is not a claim about unexamined K
implementation details. Loom avoids several listed failures but pays heavily
for simplistic lowering and does not solve the general proof problem.
