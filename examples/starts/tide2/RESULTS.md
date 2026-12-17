# Frozen experiment — 2026-12-17

Implemented from an empty directory on the supplied Darwin Arm64 Mac, using only
installed Python 3.9.6, Apple clang 21, rustc and local inspection tools. No git,
agents, network, packages, reference sources or external project material.
Compiler implementation frozen after approximately 12 minutes; documentation and
final checks completed within the requested 10–15 minute window.

All four public entries are implemented in source. They have no allocator,
system calls, interpreter, imported runtime symbols, or input-dependent stack.
Compose calls the actual carry and unfold definitions through BL, with no body
copying or workload recognition. Solve's six buffers and nested loops compile
without a register-allocation failure. Arbitrary function names use the same
compiler path. This is a language experiment, not a production switch.

## Behavioral evidence

`python3 -B test.py --bench --rust` passed both schedules, with:

- 3,000 randomized cases each for carry, unfold, compose and scalar arithmetic.
- 2,500 randomized graph cases mixing valid graphs, malformed geometry, out of
  range targets, absent ordinary successors, self edges, edge registers outside
  0..255, nonzero starting outputs, exhaustion and limit UINT64_MAX.
- Complete return-value and buffer comparison against a separate C implementation.
  The optional Rust carry/unfold/solve implementations also pass differential tests
  before their timings are used. Dirty carry outputs and partial unfold failures
  are included. No second compiler backend is used as a correctness oracle.
- 5,050 partitions with adjacent simultaneous edit loans, 100 SIMD counts including
  tails, direct host alias rejection, empty inputs and out of range views.
- A 65,536-row graph, 65,536 edge pairs and 262,144 words per liveness column,
  three passes, with complete output comparison. Its host allocations total
  about 13.5 MiB; the compiled solver still uses 544 stack bytes.
- 17 refused programs: actual duplicate edit in bad.src, read-only stores, unknown
  operations, wrong arity, out of range literals, missing definitions, recursion,
  escaping branch locals, impossible register demands, a pin across a call,
  unsafe exact encodings and malformed syntax. Fresh output paths stay absent.
- Linked-byte, call-destination and stale-source corruption refusals. The runner
  never executes the corrupted files.

A final default-suite rerun additionally checks edit32 truncation, a read before
an editing helper call, preserved edits after an out of bounds store, and exact
unfold-symbol disassembly selection. Tests are deterministic and reproducible.
The native test uses assert: do not add `-DNDEBUG` to its build.

## Costs

Public object, default left schedule: **7,440 bytes**, including **7,108 text
bytes**, no relocations or imports. Right schedule: 7,960 object bytes and 7,628
text bytes. Code and frame sizes from the compiler's actual emitted layout:

| Entry | Text bytes, left | Local frame | Total own stack including saved FP/LR |
|---|---:|---:|---:|
| carry | 1,432 | 320 | 336 |
| unfold | 340 | 192 | 208 |
| compose | 564 | 256 | 272 |
| solve | 4,772 | 528 | 544 |

Compose's maximum simultaneous stack is 608 bytes (its frame plus carry's).
The object contains no stack probing or dynamic stack adjustment inside loops.
Its conservative outgoing argument area is 128 bytes even in leaf functions.

Seven fresh compiler-process runs gave default median 30.459 ms, range
29.749–31.278 ms. Checking both public and example code in the Rust-linked
executable took 14.145 ms in one Python process. A separate command-line build
and check each rounded to 0.03 s. These are warm-cache observations, not cold-disk
claims. Peak RSS measurement via `/usr/bin/time -l` was unavailable because the
sandbox denied its sysctl query; no peak RSS figure is asserted.

| Independent functions | Source bytes | Object bytes | Linked bytes | Build incl. Python startup | In-process linked check |
|---|---:|---:|---:|---:|---:|
| 100 | 6,379 | 14,023 | 20,872 | 31.081 ms | 3.503 ms |
| 1,000 | 65,779 | 139,123 | 157,976 | 55.492 ms | 26.973 ms |

Each scaling function has genuine scalar arguments and arithmetic. The generated
scale program is compiled, clang-linked, checked in its entirety, then one entry
is called natively. This measures local verification scaling, not a complex
1,000-function program or a solver proof. No scale artifacts are submitted.

Native timing is nanoseconds per call, five consecutive rounds; values below are
median [minimum, maximum] from the final Rust-comparison run. Every row uses the
same 4,096-word input dimensions. Carry uses 2,000 calls/round. Unfold also uses
2,000 and includes memcpy reset in all implementations. Solve uses 100 calls,
a 1,024-row forward chain, no edge pairs, limit 100, and includes resetting both
outputs. Solve converges in two passes. Results are consumed by a volatile sink.

| Workload | Tide left | Tide right | Optimized Rust paired with left | C -O3 paired with left |
|---|---:|---:|---:|---:|
| carry | 4,566 [4,540, 4,610] | 4,779 [4,722, 4,810] | 1,591 [1,133, 3,827] | 1,383 [977, 1,612] |
| unfold | 4,153 [4,139, 4,172] | 4,333 [4,316, 4,406] | 2,916 [2,879, 3,849] | 4,398 [4,360, 4,437] |
| solve | 30,360 [30,000, 30,690] | 32,990 [32,890, 33,310] | 10,360 [10,030, 10,580] | 7,160 [7,080, 7,350] |

Rust uses `-O -C target-cpu=native -C panic=abort`, separate static library,
ordinary C ABI, checked slices and no allocations in the functions. C is compiled
in the driver translation unit and may inline/specialize. Tide additionally
performs entry alias checks; Rust/C rely on the host's disjointness promise.
The 1.41 MB Rust-linked test executable includes static Rust support code, so
that executable size is not the size of these three algorithms. The native
C-only full test executable observed was 68,736 bytes before the final extra
example tests. Benchmark working allocations are approximately 192 KiB, shared
across implementations. Peak traffic and hardware counters were not measured.

Rounds execute in a fixed order, with no CPU affinity or frequency control. Rust
carry/unfold variance is substantial, and right-schedule Rust unfold ranged
4,214–4,928 ns in this run, showing why a single favorable result is insufficient.
These short measurements establish neither statistical confidence intervals nor
parity. **Tide does not beat optimized Rust on the primary workloads.** No K
baseline or expert assembly implementation was available or invented. No shipping
Rust comparison or production adoption is claimed.

## Actual instructions and transition costs

`otool -tvV` of the clang-linked executable shows unfold's decoded state in x9:

```asm
mov x10, x9
mov x14, x10
mov x10, x20
mov x11, x14
eor x10, x11, x10
mov x9, x10
; bounds check and address construction
mov x10, x9
str x10, [x12]
```

The running word remains in x9 across the backedge; the scratch moves are real
transition costs, not omitted from timings. Its prologue saves x19/x20 and
allocates 192 bytes plus the 16-byte FP/LR pair. The right schedule deliberately
allows a NOP between a compare and its flag consumer. Native SIMD OR uses:

```asm
ldr q0, [x12]   ; checked first source
ldr q1, [x12]   ; x12 changed to checked second source
orr v0.16b, v0.16b, v1.16b
str q0, [x12]   ; x12 changed to checked destination
```

Address reloads and checks occur between these instructions and are included in
code size and tests. Exact XOR demands fix EOR x10,x11,x10 to word 0xca0a016a.
The raw NOP demand fixes word 0xd503201f. Other encodings are rejected unless
associated with a supported operation and matching operands/registers. Arbitrary
unsafe machine instructions cannot inherit a safety claim.

## Failed approaches and limits

The first backend placed every scalar and expression temporary on the stack.
Public text was 7,912 bytes, solver local frame 1,504 bytes, carry roughly
11.8–12.2 us/call, unfold 8.1–10.1 us and solve 64.5–67.3 us in an early short run.
Frequency-based callee-saved registers, expression scratch registers, immediate
arithmetic, flag-consuming branches and avoiding redundant store-address spills
reduced costs. These are generic compiler changes, not algorithm recognition.
The measurements are from different runs and are not a controlled speedup study.

The checker initially rejected duplicate local outlined-function symbols from
Rust's static library. It now indexes external defined symbols, while continuing
to reject ambiguous external definitions. This was a container-inspection bug,
not evidence that two translations agreed on semantics.

Limits remain visible: no independent machine-level safety proof, no verified
compiler, no arithmetic constraint solver, no higher-order abstraction or structs,
no cross-object language imports, no signed types, no arbitrary register demand
or raw-code block, no pin transition across a call, no automatic vectorization,
no loop bounds elimination, no termination proof, no memory/RSS profile. The
simple frequency allocator still emits many moves and repeated bound loads.
Local register choices are not globally optimized. A declaration at the ABI
boundary cannot certify that the host actually owns its memory.

## What the supplied failures suggest about Laser K

Conjecture based only on brief.md: K's fundamental problem may be an evidence
model that does not preserve enough relationships across boundaries—between a
value and its origin, permission and bound, code location and intended meaning,
or return type and live ownership state. Pinning one register or checking a
second backend would then treat symptoms. The supplied examples do not prove
anything about K's implementation or establish that a replacement needs this
language's syntax.

Tide's experiment carries root provenance and bounds through views, keeps calls
real, defines partial failure, checks conflicts, and compares linked destinations.
Its refusal to claim semantic proof from regenerated bytes is essential: it has
not solved the hardest verification problem. Its conservative loan solver and
unsupported call-crossing pins may repeat some of the usability failures. Those
are concrete open limitations, not a claim of superiority to an unseen K build.
