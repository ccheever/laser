# Frozen experiment results

Implemented and run locally on Darwin Arm64, 2026-12-17, in approximately twelve
minutes. Apple clang 21.0.0 (clang-2100.4.1.1); installed Rust 1.97.0. No network,
installation, git, agents, reference sources or other project material used.

## Behavioral and negative evidence

`python3 -B test.py --bench` compiles actual user programs, links ordinary C
callers, checks each language unit against the linked executable, then executes
native tests. Deterministic seed 0x123456789abcdef; all arrays include suffixes
whose preservation is compared too.

- 3,000 cases each for carry, unfold and composition: empty lengths, dirty outputs,
  mismatched counts, four-lane carry, zero stopping word, decoded zero, partial
  updates and overlapping read slices. Both unfold schedules and optimized Rust
  are compared to the same independent scalar reference.
- 4,000 solver cases: random graphs including cycles, self edges, absent successors,
  ordinary plus edge successors, register boundaries 0/63/64/127/128/191/192/255,
  ignored 256/UINT32_MAX, exhaustion and convergence. Mutations exercise geometry,
  intervals, targets, odd counts, invalid limits, wrong column sizes, and nonzero
  initial edits. A separately written scalar C reference checks status and every
  output word. The language implementation uses two SIMD pairs per graph row.
- General programs test reduction, forward calls, actual helper mutation, read
  ordering across a helper call, short circuiting around a bad index, disjoint
  edit subdivision, bounds failure after an edit, masked shifts of a boolean,
  divide by zero, carry flags, exact NOP and DMB.
- Rejected: same edit twice, read/edit alias, overlapping edit slices, unknown
  operation/instruction, read-only write, unknown type use, unsupported register
  demand, recursion and malformed syntax. Fresh destinations remain absent.
- Check rejection: stale source even after a comment-only change, wrong file kind,
  truncated Mach-O, changed instruction, and redirected BL. Corrupt files are
  never executed. Input/output paths with spaces work.

These are tests, not universal semantic proofs. They share the host and toolchain.

## Linked instructions and costs

From an actual unstripped executable linked with a trivial C main, checker passed:
4 functions, 1,728 instruction bytes and 2 direct call destinations. Sizes: carry
380, unfold 60, compose 100, solve 1,188 bytes. Public object 2,552 bytes; linked
executable 33,896 bytes, mostly Mach-O/page/layout overhead. Embedded identity is
72 bytes per source unit. There are no runtime dependencies from public code.

The linked unfold loop had these exact instruction words (addresses vary by
link; this is a transcription of `llvm-objdump` output):

```text
f8408409   ldr  x9, [x0], #8       // transition: seed into demanded register
...       // count setup
f940000a   ldr  x10, [x0]          // loop head
b40000ea   cbz  x10, failure
ca0a0129   eor  x9, x9, x10
f8008409   str  x9, [x0], #8
f1000508   subs x8, x8, #1
54ffff61   b.ne loop
```

No spill or move of the running word in the loop. Public unfold and the plain
schedule both have 60 instruction bytes and no stack frame. Pinning here has no
additional byte cost; a different algorithm can incur register-pressure costs.

Compose's successful path includes `stp x20,x19,[sp,#-32]!`, saves x29/x30,
rearranges pointer/count arguments, and performs real `bl carry`, `bl unfold`.
It then restores four registers and the 32-byte frame. No free cross-function
transfer is claimed. Carry's frame is 16 bytes; solve saves 80 bytes of registers.
The maximum public call-chain stack is compose's 32 plus carry's 16 = 48 bytes;
solve is a separate 80-byte leaf. SIMD/scalar mask construction uses actual
`movi`, `mov.d`, `and.16b`; reductions use `dup`, `orr.16b`, `fmov` and comparisons.
The solver has dynamic bound branches left in hot loops; they are not optimized
away by assertions or a hidden workload-specific proof.

A separate sample measured public compilation 0.149 s, linking 0.045 s, and
checking including fresh compilation 0.159 s. Peak child RSS across those three
operations was 43,368,448 bytes (~41.4 MiB, platform rusage). This is the maximum
of children including clang, not the sum of simultaneous RSS or a precise
compiler-only allocation measure. Temporary C, assembly and object files are
removed after each command. The checker recompiles instead of storing a second
machine-code image or trusting a stale sidecar.

## Timing, with unresolved gaps kept visible

Benchmark: 16,384 u64 words, 1,000 invocations per strategy, seven paired rounds,
rotating strategy order, checksum/status consumed. Every invocation resets the
same encoded input with the same memcpy. Thus each round includes 125 MiB of
reset traffic plus 125 MiB decoded, on 256 KiB of two backing arrays. No
per-call allocation. These are reset-plus-kernel timings, not isolated CPU-cycle
or bandwidth measurements; no thermal control, CPU pinning or outlier removal.

One complete run, milliseconds per round:

| Round | x9 demand | plain | scalar C reference | optimized Rust |
|---|---:|---:|---:|---:|
| 0 | 6.363 | 6.293 | 22.560 | 6.302 |
| 1 | 6.284 | 6.181 | 22.282 | 6.120 |
| 2 | 6.052 | 6.206 | 22.528 | 5.982 |
| 3 | 6.075 | 6.140 | 22.326 | 6.062 |
| 4 | 6.060 | 6.169 | 22.314 | 6.006 |
| 5 | 6.701 | 6.202 | 23.385 | 6.499 |
| 6 | 6.631 | 6.680 | 24.529 | 6.663 |

Median x9 6.284 ms versus Rust 6.120 ms: roughly 2.7% slower. Another full run
had x9 6.28–7.00 ms and Rust 6.07–7.25 ms; ordering varied. This does **not**
establish parity or superiority. The weak C reference reloads a prior word,
whereas Rust and both Sprig versions explicitly carry it in a scalar. Beating
that C reference is not the meaningful target. Rust uses opt-level=3, raw
pointers and the same early-exit semantics; no bounds-check disadvantage is
imposed on Rust. Its source is included. There is no K baseline, expert assembly
baseline, solver timing, or integrated compose/Rust comparison in this timebox.
Those remain missing, rather than inferred from the unfold microbenchmark.

## False starts, limits and Laser K conjecture

Initial lowering left buffer loads as C expressions, which would move a read
past a later emitted helper call. Loads now snapshot into typed temporaries.
Initial lowering eagerly emitted both sides of logical operators, which would
execute checks and effects on a skipped side. They now lower into conditional
blocks. These fixes have dedicated native behavioral tests. A first identity
literal accidentally included both an explicit and implicit NUL; the checker
refused it. Its fixed record has one terminator. A first common external proof
symbol prevented multiple source units from linking; records now have
source/compiler-derived unique symbol names. An attempted `/usr/bin/time -l`
measurement could not read a sandbox sysctl; reported memory uses rusage instead.

The language is intentionally small: no signed integers, records, local arrays,
heap, buffer-valued returns, generics, imports, indirect calls, recursion,
exceptions, concurrency model, complete assembly scheduling or universal borrow
proofs. It cannot express every systems abstraction. It does compile nested
loops with six buffers and dynamic bounds without a custom register allocator.
It relies heavily on clang rather than claiming a small independently verified
native backend. Unsupported checker relocations can limit which otherwise valid
programs receive byte correspondence evidence. The checker cannot establish
semantic correctness if the trusted lowering or toolchain is wrong.

**Conjecture based only on the brief's failures:** Laser K's fundamental problem
may be committing to local permissions/register promises without retaining their
meaning across abstraction and lowering boundaries. A count used as an address,
a lost caller bound, different live states with identical return types, and
incorrect read movement suggest that a type/permission label alone is too weak.
The contract must include provenance, bounds, effects and sequencing, and the
native implementation must remain traceable to it. This experiment avoids some
failure modes with ephemeral loans, bound-carrying internal views, explicit
partial failure, sequenced loads and linked-byte comparison. It does not prove
that this is K's actual architecture or that this design is fundamentally better;
we did not inspect K. A conservative language plus a trusted optimizing compiler
also leaves large expressiveness and independent-verification gaps.
