# Frozen experiment results

Built and tested locally on Darwin ARM64, Python 3.9.6, Apple clang 21.0.0,
Rust 1.97.0. No network, agents, git, packages or external project material.
All object files, linked executables and mutation artifacts were temporary.

## Correctness and ownership

`python3 -B test.py` passed 1,093 native public-program cases and 255 additional
cases with the stack replacement for unfold/compose. Both native schedules
agreed with executable specifications and a separately written task reference.
Coverage includes dirty outputs, empty inputs, count mismatch, zeros mid-unfold,
valid and malformed graph/edge geometry, absent successors, self edges,
out-of-range registers, limits zero/one/two/eight/MAX and partial progress.
Tests retain full output buffers and compare suffixes and edits, not just status.

Eight static rejection tests cover duplicate edit arguments, unavailable x19,
wrong exact instruction, unknown operation, recursion, writing through read,
an unknown scalar and incompatible reuse of a local name. The storage proof
rejects a deliberately wrong x9 MOV. Mutation checks reject changed instructions,
changed direct call destination and changed source identity. Mutated binaries are never run.
Separate native examples passed reusable calls, dynamic scalar operands, u32
loads, split siblings, recovery, invalid splits and preserved partial failure.

The actual stack-to-x9 object refinement is validated during every build and
again on checker regeneration. This narrow universal storage correspondence
is stronger than testing two native schedules, but does not prove that the
baseline compiler implements source correctly. Native/reference/oracle tests
remain necessary. Host allocation validity and separation are explicit promises.

## Costs

Representative final test run: object 7,008 bytes; checked function text 6,268
bytes; C-driver executable 34,216 bytes. Build about 0.105 seconds and linked
check about 0.106 seconds, each including clang and validation of the replacement
against a separately assembled baseline. These are single local wall times,
not stable statistical estimates. Test execution includes process/disk overhead
per case; native benchmarks time calls in one process.

Fixed frames, including saved FP/LR: carry 240 bytes, unfold 128, compose 240,
solve 384. Compose's maximum active path is 480 bytes including its carry call.
No native heap use or scratch argument. The x9 replacement retains its unused
baseline stack slot to make the relation and instruction positions simple.
User buffers occupy 8 bytes per u64 and 4 bytes per u32, no hidden copies.
The compiler temporarily assembles two objects when a pin is demanded; checker
repeats compilation instead of caching evidence. This keeps stale evidence simple
at the cost of an extra assembler invocation. No certificate file is trusted.

## Native performance

`python3 -B benchmark.py` compares 4,096 words, 3,000 calls per sample, seven
samples in one process. Compiler flags: clang -O3; Rust -O -C target-cpu=native
-C panic=abort. All three implementations' outputs are compared before timing.
Rust references use slices and four lane carries; they are independent source,
not a claim to be the best possible Rust. Memory is already allocated. Carry
reuses unchanged input and dirty outputs. Unfold includes equal buffer-reset
loops in both measurements. Samples run Rill then reference; no CPU affinity or
frequency controls. Ranges are observed variation, not confidence intervals.

| Paired run | Rill median (range) ns/word | Reference median (range) ns/word |
|---|---:|---:|
| carry vs C | 2.657 (2.587–2.871) | 0.351 (0.308–0.922) |
| unfold x9 vs C | 3.038 (3.005–3.161) | 1.113 (0.980–1.285) |
| carry vs Rust | 2.688 (2.603–2.931) | 0.877 (0.328–1.111) |
| unfold x9 vs Rust | 3.034 (3.006–3.334) | 0.311 (0.307–0.329) |
| unfold stack vs Rust | 3.089 (3.065–3.096) | 0.307 (0.305–0.314) |

No parity claim. x9's small observed advantage over stack is insufficient evidence
of a stable improvement. Carry's large reference variance deserves a controlled
benchmark, but cannot erase Rill's consistent gap. Solver and integrated compose
performance were not benchmarked; correctness was tested. No frozen K or expert
assembly was available here. No shipping Rust implementation was compared.

## Real linked instructions and transitions

The checker compares actual linked words. Representative unfold instructions
(aliases as shown by LLVM objdump; offsets can move when the compiler changes):

```asm
100000e94: a9bf7bfd  stp x29, x30, [sp, #-0x10]!
100000e98: 910003fd  mov x29, sp
100000e9c: d101c3ff  sub sp, sp, #0x70
100000ea0: aa0003ea  mov x10, x0
100000ea4: f90023ea  str x10, [sp, #0x40]
100000ea8: aa0103ea  mov x10, x1
100000eac: 2a0a03ea  mov w10, w10
100000eb0: f90027ea  str x10, [sp, #0x48]
// ... checked seed load ...
100000efc: aa0a03e9  mov x9, x10
// ... checked raw-word load and zero test ...
100000f7c: aa0903ea  mov x10, x9
// ... expression operand transition instructions omitted ...
100000f88: ca0b014a  eor x10, x10, x11
100000f8c: aa0a03e9  mov x9, x10
// ... checked output store, loop branch, return value ...
100000fe8: a8c17bfd  ldp x29, x30, [sp], #0x10
100000fec: d65f03c0  ret
```

The excerpt contains real linked addresses and words with omissions marked;
run objdump for the complete listing. Entry moves normalize u32 counts. Every buffer
access checks its index; arithmetic expression temporaries spill. Compose has
real BL calls with argument moves and a frame, not body duplication. x9 stays
the running decoded word across iterations, but does not eliminate transition
moves or the temporary spill. These costs help explain the Rust gap.

## False starts and limitations

The first emitter materialized every frame address with ADD before LDR/STR.
Replacing that with scaled SP addressing reduced checked text from 9,036 to
6,268 bytes and object size from 9,776 to 7,008 bytes. Timing was noisy and
uncontrolled, so text reduction is the firm result. The initial Mach-O reader
rejected duplicate unrelated local symbols in Rust's static library. It now
permits those while refusing ambiguous symbols used as evidence. The checker
still deliberately refuses stubs, interposition, stripped/fat binaries and
unsupported relocation types. It verifies the specified source unit, not the
whole C application or its loader metadata.

General algorithm replacement remains open: only storage relocation and a small
instruction-choice whitelist have mechanically checked refinement rules. Full
SIMD, arbitrary flags scheduling, cross-call register demands and exact arbitrary
assembly were refused rather than simulated. The stack backend has excessive
traffic and branches. General recursive abstraction and imported definitions
are absent. Safety depends on host promises; termination is not universally
proved. Testing is finite, and the baseline emitter remains trusted.

## Conjecture about Laser K

Based only on the failure descriptions in the brief: K may be conflating a
value's type with its bounds, storage identity and live permission state. Equal
return types then conceal unequal ownership states, and a pinned register may
be treated as an immutable boundary rather than a representation choice.
Conjecture, not a diagnosis of an inspected implementation. The descriptions
also suggest backend agreement was being used as a proxy for independent
semantic evidence. Rill keeps these claims separate, yet still trusts its
baseline lowering and does not solve the general verification problem. Its
performance gap also demonstrates that clean permission handling and a register
demand alone do not produce competitive machine code.
