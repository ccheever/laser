# Whole arithmetic leaves

The [ordinary record observer](RECORDS.md) separately tests one actual
retained JSON symbol with fixed memory loads and a data-dependent branch.

The [real-leaf follow-up](REAL.md) adds a separate bounded bit-function
experiment. Its inline-exposure and ordinary-artifact results are reported
separately; the original affine trial below remains unchanged.

This is the explicit experiment for LLP 0068.031.006, .007 and .008. It does
not participate in ordinary builds, authorize raw code, or prove the compiler.

On an ARM64 Mac, from the repository root:

```sh
LASER_CACHE=$(mktemp -d) python3 -B one/leaf/test_leaf.py
LASER_CACHE=$(mktemp -d) python3 -B r/laser.py build one/leaf/plain.lsr --target arm64-macos -o /tmp/plain.o
LASER_CACHE=$(mktemp -d) python3 -B one/leaf/verify.py one/leaf/plain.lsr /tmp/plain.o mix
LASER_CACHE=$(mktemp -d) python3 -B one/leaf/emit.py one/leaf/plain.lsr mix -o /tmp/direct.s
clang -c /tmp/direct.s -o /tmp/direct.o
LASER_CACHE=$(mktemp -d) python3 -B one/leaf/verify.py one/leaf/plain.lsr /tmp/direct.o mix
python3 -B one/leaf/measure.py --consumer /path/to/ibex
```

`verify.py` returns 0 for equivalent, 1 for different and 2 for inconclusive.
Unsupported input never means equivalent. `emit.py` emits literal static
machine words as assembly directives; the system assembler packages them in
its existing object format. System linking and dynamic loading are used for
the native tests. There is no writable executable mapping or JIT.

The production S front end checks the selected declaration's names and
types. The judge uses its resolved syntax, without using generated C/IR to
derive the specification. It admits a plain `fn` or `pub fn` in the root
file, at most eight distinct `u64` parameters, a `u64` result and exactly one
unconditional return. Its expression consists of parameters, `u64` literals,
wrapping `+%` and wrapping `-%`. Every arithmetic subtree must contain a
`u64` argument: literal-only arithmetic is rejected rather than assuming
its inferred width. No aliases, casts, calls, checked arithmetic, contracts,
effects, loops, memory or other types are admitted. Other functions in a
file are outside the claim. The raw fixture has a real S caller; its raw
leaf uses a different arithmetic order than ordinary Clang output.

The independent word decoder models 64-bit ADD/SUB with an LSL register
operand or immediate, the ORR move alias, MOVZ/MOVN and constant-only MOVK.
It compares canonical affine forms in the ring modulo 2^64. All initial
general registers are independent variables, so dependence on an uninitialized
scratch register cannot pass. Only x0 through x17 may be written. The only
control transfer is the exact final `ret x30`; earlier returns, trailing
padding, SP access, x18 through x30 writes, flag writes, memory, calls and
unknown instructions fail admission. Memory, vectors, SP, flags and saved
registers remain unchanged because no admitted instruction can write them.
LR is unchanged and used by the return. The claim assumes a valid caller and
return address, normal executable instruction fetch, and no asynchronous
interrupts or faults; it does not model timing or speculative effects.

The object reader supports only little-endian ARM64 Mach-O `MH_OBJECT`, an
exact `_name` symbol in `__text`, and its full interval through the next
strictly greater section-symbol address or section end. Same-address
assembler labels share that interval. It rejects intersecting relocations,
malformed ranges and missing/duplicate exact names. Symbol boundaries and
Mach-O metadata are trusted; this is no claim about a linked program, ELF,
other machines, the parser, the S front end or general compiler correctness.
The Python decoder, ring arithmetic and object reader are tested trusted
code, with no mechanized proof. `emit.py` has separate instruction constants;
the checker never imports the emitter. Two handwritten coefficient
specifications bypass the parser, and disassembly/native hardware provide
additional checks of instruction interpretation.

Seven tests cover actual ordinary and raw objects, changed source with fixed
words, changed object bytes with fixed source, wrong registers/operators,
saved/platform registers, SP, flags, memory, calls, relocation, malformed
objects, narrower arithmetic and return mutations. Native tests compare 64
boundary triples and 1,000 seeded varied triples across ordinary, direct and
raw-through-S-caller functions. This corpus is supporting evidence; affine
coefficient equality is the all-input argument for the admitted fragment.

[Observed] `results.json` records seven alternating warm-cache paired runs
on 2026-12-29. Both paths start in a new Python process and finish with the
same two-function object and independent validation. Ordinary uses the
actual S compiler at its normal optimized settings. Direct runs production
front-end admission, independent emission, the system assembler and the
same validator. These are unchanged warm builds of tiny fixtures, not
consumer edit measurements. Already generated C timings omit front-end work
and validation. The file contains every raw sample, stage timings,
object/text bytes and the unmodified `/usr/bin/time -l` memory readings for
each complete path. Single-run memory readings have no uncertainty estimate.
No runtime speed comparison is claimed. Object container size and generated
text size are reported separately.

[Observed] The Ibex feasibility scan admitted zero of 184 parsed functions.
One existing sum/shift ambiguity was reported, so this does not establish
total corpus coverage. The scan reads syntax only; fixtures additionally
pass ordinary production type checking. No useful consumer function was
demonstrated.

[Inferred] Keep .006 and .007 as narrow, opt-in research. Revise .008 to
retain only a reproducible emitter experiment and withdraw its production
proposal: a toy build advantage establishes neither useful-work coverage
nor acceptable runtime/code-size cost. Ordinary Clang remains the production
path. Broader instructions, semantics and consumer admission would require
a new experiment, independent tests and a new comparison.
