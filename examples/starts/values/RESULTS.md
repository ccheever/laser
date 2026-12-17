# Frozen experiment results

2026-12-17, local Darwin Arm64. Apple Clang 21.0.0; installed rustc 1.97.0.
No dependencies, installations, network, agents, git or external project material.
The implementation uses Python's AST parser, a typed frontend and C emission,
then installed Clang -O3 for Arm64 Mach-O. This is a native compiler with a
trusted lowering backend, not a new machine-code optimizer. Python is a build
and check interface only. Public functions have no allocator, interpreter,
system calls, unbounded stack, or runtime library dependencies.

## Behavior and ownership

`python3 -B test.py` passed 3,000 randomized trials each for SIMD carry, scalar
carry, unfold and compose, plus 2,500 full solve trials against a separate C
reference. Buffers include dirty suffixes, zero counts, malformed lengths,
malformed graph geometry/targets, self edges, absent successors, out-of-range
register numbers, pass exhaustion, zero limits, partial decoding failure and
zero decoded words. Entire fixed arrays are compared, including untouched
suffixes. Additional native cases cover reduction, safe constant subloans,
dynamic views, a helper retaining a shortened bound, partial writes before
bounds failure, and exact instruction controls. These tests are empirical,
not exhaustive proofs. The reference and compiler may still share a mistake.

Negative tests reject a real conflicting call in bad.src; read-only writes;
unknown operations; recursion; missing returns; unsupported registers/encodings;
x9 demands crossing calls; ignored keyword attempts; reserved builtin definitions;
and nested overlapping subviews. Linked instruction mutation, redirected BL,
changed source with changed results, and unsupported files fail check.py.
Corrupted executables are never executed by these tests or by the checker.
The refused register-boundary experiment remains in refused-controls.src.

The simplicity result is qualified: no loan ever becomes a stored or returned
value, so loan recovery needs no path-dependent permission state. Views retain
both provenance and bounds, and lending is a synchronous call operation. This
makes failure with partial results straightforward. It does not prove that the
same simplicity survives escaping references, threads, ownership transfer,
allocation, or general data structures; none are implemented. Dynamic disjoint
subloans are refused even when a person can prove them safe. Values still have
local rebindings, and effects still require explicit program order: starting
with values does not eliminate memory dependencies.

## Actual linked instructions and transitions

The final public object contains 1,780 text bytes, 2,232 total file bytes:
carry 260, unfold 60, compose 100, solve 1,360 text bytes. Disassembly inspected
with installed llvm-objdump. A caller linked with ordinary Clang was checked
before native execution. Public object has no undefined symbols.

Unfold's actual loop (relative positions omitted):

```asm
ldr  x9, [x0], #8          // seed; this happens once
...
ldr  x10, [x0]             // loop start
cbz  x10, failure
 eor x9, x9, x10
str  x9, [x0], #8
subs x8, x8, #1
b.ne loop
```

There are no decoded-word spill/reload transitions. X9 contains the running
decoded word throughout every iteration. The explicit EOR demand is satisfied.
The carry loop uses Q-register loads/stores and BIC/ORR on 16-byte vectors.
The scalar alternative visits lanes independently with scalar BIC/ORR.
Controls includes actual `d503201f` NOP, DMB ISH, CMP and CSET EQ.

Compose uses a 32-byte frame, saves x19/x20 and frame/link registers, marshals
the four buffer pairs, BLs carry, checks status, restores its frame, and tail
branches to unfold. These transitions are real costs, not zero-cost logical
lends. Carry and unfold use no stack frame; solve uses a fixed 176-byte frame,
including spills and saved registers. Six buffers and nested loops compile and
run; register pressure remains visible rather than triggering a refusal.

For independent inspection, build/link as in README, then run:

```sh
/opt/homebrew/opt/llvm@22/bin/llvm-objdump -d /tmp/your_program
```

The disassembler is optional; the checker parses instructions as bytes itself.

## What checking means

check.py recompiles the supplied source into a fresh object using the current
compiler and Clang. It parses thin Arm64 Mach-O, locates every source function
in the unstripped executable's __TEXT,__text, and compares its full object extent.
Only external PC-relative ARM64_BRANCH26 relocations to functions in this same
source are supported. For those instructions it checks B versus BL opcode and
resolves the actual linked displacement against the intended destination's
linked symbol. Every other instruction byte must match exactly. Unsupported
relocations, missing symbols, malformed files, non-executables and mismatches
fail closed. The public object has two such linked call destinations.

Fresh reconstruction eliminates stale saved certificates. An informational
source hash is printed, not stored as an executable certificate. A source change
that produces identical bytes remains valid; it is not falsely reported as a
semantic difference. A changed executable path is inspected on its own bytes,
not accepted because another path was checked. Redirecting a call to a different
address fails even if its opcode remains a BL.

This establishes byte correspondence, not an independent translation proof.
It trusts Python's parser, frontend type/provenance/bounds lowering, Clang,
assembler, checker, symbol/loader interpretation and host storage promises.
It does not inspect the C driver, runtime libraries, loader protections, ABI
misuse, post-check file/memory changes or unrelated executable functions. It
neither cryptographically authenticates symbols nor prevents a check/run race.
Clang's assembly constraints implement register demands. The checker does not
independently prove register residency or safety. No safety certificate is issued.
A wrong compiler and checker can agree on wrong bytes; native reference tests
are a separate, incomplete source of evidence.

## Paired local timing and costs

`bench.py` compiles Rust with opt-level=3 and target-cpu=native, and includes both
an unsafe scalar baseline and an explicitly tuned NEON baseline. No bounds or
allocation is hidden in those Rust loops. Equivalent outputs are compared
before timing. The linked Relation functions are checked before execution.
Nine sequential pairs, 50,000 calls per carry sample; no CPU pinning, frequency
control or randomized ordering. Numbers are nanoseconds per call, median [range]
from one run. They are observations with visible noise, not statistical parity
certificates. All arrays are stack-allocated by the driver.

| Workload | Relation | Rust scalar | Rust explicit NEON |
|---|---:|---:|---:|
| carry, 64 words | 14.84 [14.84–16.06] | 17.78 [17.76–18.48] | 14.94 [14.88–15.80] |
| carry, 512 words | 120.44 [118.68–123.72] | 143.26 [142.06–151.84] | 128.02 [125.82–136.58] |
| carry, 4096 words | 1338.16 [1269.38–1523.24] | 1176.90 [1151.56–1230.44] | 1277.56 [1227.58–1624.66] |
| unfold, 4096 words + input copy | 1246.80 [1246.00–1290.15] | 1246.95 [1238.65–1306.00] | — |

Unfold restores input with memcpy every call, included in timings; it does not
claim isolated kernel latency. Carry writes both outputs on every call and
uses repeated fixed inputs. The full test suite also measured the two source
carry strategies at 256 words: SIMD about 60–69 ns, lane-at-a-time scalar about
100–102 ns. SIMD improves this source schedule, but the larger Rust comparison
shows that choosing SIMD alone does not establish superiority. No overall win,
parity claim or adoption recommendation is supported. Compose and solve were
validated but not benchmarked against Rust or expert assembly. No frozen K
implementation was available within the assigned directory; no K timing exists.

Public compile wall time was about 0.08–0.11 seconds including Python and Clang;
check about 0.09–0.12 seconds including fresh compilation. A native test
executable including driver/examples was 51,544 bytes. Rust object including
three baseline functions and panic handler was 936 bytes, compile ~0.052 s;
these object sizes are not equivalent scope. Public native stack is fixed as
above, and no function allocates. Carry's semantic buffer traffic is 32 bytes
per word (two reads, two writes); unfold 16 bytes per decoded word plus the
seed. Compiler/runtime cache traffic is not measured. Peak compiler-process
memory was sampled separately via resource.getrusage; see final measurement
below. A system-wide time-tool query was restricted, so no hardware model or
system-wide memory report is claimed.

## False starts and limits

A compound inline assembly template used semicolon between CMP and CSET.
Darwin's assembler treated the suffix as a comment: the bytes contained only
CMP, and an undefined output happened to retain the input. Native semantic
tests caught this; a newline-separated template fixed it. Byte matching alone
would have accepted the wrong translation. This is a concrete reason not to
conflate instruction correspondence with correctness.

Inspection found that nested constant subviews initially forgot their parent's
offset. Absolute offsets are now accumulated; a nested-overlap rejection test
covers the case. C keyword local names initially leaked into emitted C; local
identifiers are now hygienically prefixed, with separate pointer/count names.
Keyword arguments and builtin redefinitions are explicitly rejected to avoid
silently ignoring user intent. These frontend fixes were followed by native
and negative reruns.

Other open limits: no heap, structs, buffer-valued returns, generic types,
separate-source imports, error sum types, unbounded loops, user-defined assembly,
general register allocation demands, flags spanning statements, or proven
dynamic interval arithmetic. All source functions must be present in a single
compilation unit, although external C callers and separately compiled objects
work. Runtime bounds checks remain in solve after geometry validation, and
carry retains checks that the optimizer has not proved redundant. These cost
code size and performance. The experiment favors usable checked general
translation over algorithm-specific fast paths.

## Laser K conjecture, limited to the supplied failure descriptions

The reported failures suggest that location/permission state and semantic
values were entangled too early, and evidence sometimes certified the chosen
translation rather than the intended meaning. This is conjecture, not a claim
about unseen K internals. Losing a bound at a helper, confusing count with
address, and equating return types despite different live state point toward
relationships that must survive abstraction boundaries. Reordered reads around
edits point toward missing effect dependencies. Refusing a pinned value across
a boundary could be a representation-transition limitation rather than a
fundamental ownership issue. Register exhaustion and a dominant scalar loop
need backend/schedule work; a values-first surface alone does not solve them.
Relation avoids some failure modes by restricting escape and retaining checked
view metadata, while leaving important expressiveness and performance costs
explicit. The experiment does not establish that K's broader design is wrong.

Final compiler memory sample: 42,582,016 bytes maximum child RSS reported by
macOS resource.getrusage for the build subprocess (about 40.6 MiB); wall 0.0874 s.
This is a build-process peak, not per-function runtime memory.
