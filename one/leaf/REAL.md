# Real leaves, still an experiment

This is the bounded follow-up in LLP 0068.032.002. Use the existing
`verify.py` for the original affine fragment. `bitcheck.py` is a separate
opt-in judge. No compiler, prover, emitter or production build path changes.

```sh
LASER_CACHE=$(mktemp -d) python3 -B one/leaf/test_bits.py
LASER_CACHE=$(mktemp -d) python3 -B r/laser.py build one/leaf/generic.lsrr --target arm64-macos -o /tmp/real.o
LASER_CACHE=$(mktemp -d) python3 -B one/leaf/bitcheck.py one/leaf/generic.lsrr /tmp/real.o align32 --symbol probe_align32
LASER_CACHE=$(mktemp -d) python3 -B one/leaf/real_measure.py /path/to/ibex-6s/s
LASER_CACHE=$(mktemp -d) python3 -B one/leaf/real_measure.py /path/to/ibex-6s/s --prepared
```

[Observed] The input is Ibex `f3e78e5204c19f3693653874c3f87e844485a865`.
The evidence tool checks `git rev-parse HEAD` and rejects modified consumer
source. Private declarations are read only from a user-supplied checkout,
extracted into temporary storage and deleted after the run. No consumer
source, emitted words, disassembly or quoted diagnostics are committed.
`generic.lsrr` contains independently authored public controls with different
names and constants. It contains no copied Ibex declarations.

[Observed] `real-results.json` records the untouched input; `prepared-results.json`
uses the existing `one/compile/edits.prepare` parenthesization in temporary
storage, preserving the benchmark boundary of the previous cycle. Both
reports include source hashes, each file's parsed-function count, diagnostic
counts, build results and separate exposed-leaf comparisons. Both parsed
184 functions; parser-error counts disclose incomplete enumeration. The
unchanged source admits two declarations through their original modules;
the prepared source admits three. The old affine reader admits zero.

[Observed] The three selected inline declarations perform two distinct useful
operations: reference masking and size alignment. In the unchanged input,
one selected declaration needs isolated type checking because unrelated
syntax in its module is rejected. The prepared input admits all three
through their original modules. All three test exposures compare equivalent
on all admitted inputs and pass 1,008 native cases each. The comparison uses
independently derived source-bit semantics and decoded actual compiler words.

[Observed] Untouched full ordinary and parts builds fail existing parsing
checks. The prepared full ordinary and parts builds succeed, but retain none
of the three selected standalone symbols. **Ordinary artifact coverage for
these targets remains zero.** Test-exposed inline functions must not be
reported as integrated-symbol coverage. No full compiler or program is
verified. Searches of the standard library and other existing workloads
found no further ordinary useful symbol within this fragment. The bridge
workload's native build has existing record-return ABI errors; its normal
JavaScript build succeeds but uses a different, memory-based ABI.

[Observed] The test exposures of `ref` and `at_of` are a single RET each.
The caller consumes only the low 32 bits through a `ctypes.c_uint32`
return type. Only `up8` has work beyond the return, with three instructions
in total. The harness lists defined symbols with `nm -j -U` before reporting
absence. A failed listing leaves the result inconclusive. A mismatch fails
the run even when Python assertions are disabled. The judge rejects reads
of x18, the reserved platform register.

The source rules admit type-checked `fn`, `pub fn` and inline declarations
with up to eight distinct `u64` register arguments, a `u64` or `u32` result
and one unconditional return. The expressions use argument names, literal
`u64` constants, wrapping add/subtract and AND/OR/XOR. An arithmetic subtree
must have a `u64` argument or explicitly typed constant; literal-only
arithmetic remains unsupported. Only an outermost `u32` or `u64` cast is
admitted. The judge proves that all discarded bits of a checked `u32` cast
are identically zero. Nested/intermediate casts, unsupported types, effects,
contracts, branches, calls and memory remain inconclusive. The front end's
parsing, name resolution and typing are trusted; its lowered C is not used
for the source meaning.

The source and word decoder independently construct boolean functions.
A reduced ordered binary decision diagram uses the same fixed variable
order for both: bit number first, then initial register number. Reduction,
unique nodes and recursive boolean operations give a canonical representation;
equal output node tuples represent the same function on every input state.
Ripple-carry addition explicitly drops the final carry. There are limits of
50,000 diagram nodes, 500,000 boolean-operation visits and 1,024 words.
Exhaustion or an unsupported rule is inconclusive. The Python implementation
and instruction semantics are trusted tested code, not a mechanized proof.

Only explicit modeled instructions may write x0 through x17: 32/64-bit
ADD/SUB, logical register/immediate operations, wide moves and non-wrapping
UBFM extracts. W writes zero the upper half before any later X read. Every
initial X register is otherwise arbitrary, including unused registers.
For a `u32` result, only w0 is defined by the ABI: RET may leave incoming
upper x0 bits untouched. A `u64` result compares all 64 bits. The checker
never assumes upper input bits are zero. NZCV-writing instructions, SP,
reserved/saved register writes, early or unexpected returns, memory and
calls fail admission. Those states remain preserved. The existing strict
Mach-O object reader, relocation restrictions, symbol-boundary trust and
valid-return/no-fault assumptions still apply.

[Observed] Six new public tests pass. They compare 1,010 boundary/seeded inputs
per independent generic probe with native hardware, exhaust all four-bit add/sub inputs,
vary source while holding the emitted words fixed, change word operands,
and attack result widths, checked casts, scratch state, preserved registers,
SP, flags, encodings and both resource limits. Eight separately assembled
instruction cases compare the decoder with hardware, including W/X behavior,
logical masks, UBFM and wide moves. The original seven tests also pass.
The native corpus supports the decoder; it is not the all-input argument.

[Inferred] Keep the narrow research extension with its explicit boundary.
Prepared source admission improved from 0/184 to 3/184, but the requested
ordinary-artifact target is still missed. Record that miss and defer wider
coverage. There is no basis here to reconsider a production backend or claim
runtime performance. The one-shot build/validation times are provenance,
not paired performance evidence.
