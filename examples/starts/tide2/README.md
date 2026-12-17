# Tide II

Tide II is a small systems language and direct native compiler for Darwin Arm64.
It emits actual AArch64 instructions into a self-contained relocatable Mach-O
object. Python 3 is the implementation and command interface; compiled functions
never invoke Python. No packages, assembler, installation, network or setup.
Clang is needed only to link a C driver. There is no main in the language object.

Run from this directory:

```sh
python3 -B test.py
python3 -B test.py --bench --rust   # optional installed rustc comparison
python3 -B build.py public.src /tmp/tide-public.o
clang -O2 tests/smoke.c /tmp/tide-public.o -o /tmp/tide-smoke
python3 -B check.py public.src /tmp/tide-smoke
/tmp/tide-smoke
```

The test runner creates and removes its artifacts in the system temporary
directory. `public.src` implements all four requested programs. `bad.src` is
its conflicting-edit variant and must fail compilation. `examples/reuse.src`
demonstrates independent reusable functions, split edits, SIMD and exact encoding.
The build/check commands accept arbitrary source and destination paths. Errors
exit nonzero with a diagnostic. Compilation writes the output only after the
whole source has passed checking; an existing output is not deleted on failure.
Always use a fresh destination for an invalid-source test.

## Write a program

Files contain one or more function definitions. Semicolons start line comments.
Identifiers use letters, digits and underscores, beginning with a letter or
underscore. Every function is public and returns `u64` through the ordinary C ABI.
Definitions may occur in any order; recursion is refused.

```lisp
(fn sum ((data read64))
  (let i 0)
  (let total 0)
  (while (lt i (len data)) (do
    (set total (add total (load data i)))
    (set i (add i 1))))
  (return total))
```

Compile this saved as `sum.src` using `python3 -B build.py sum.src /tmp/sum.o`.
A caller declares `extern uint64_t sum(const uint64_t *, uint32_t);` and links
`/tmp/sum.o` with clang. Include `<stdint.h>`. There are no hidden arguments.
Every buffer argument expands to pointer, then uint32_t element count; scalar
`u64` arguments expand to uint64_t. For example, `solve` takes six such pointer /
count pairs followed by uint64_t limit. Stack arguments beyond x0..x7 follow the
Darwin C ABI. Count zero is allowed. Naturally aligned, non-null, live initialized
storage is the host's promise, including for zero-length buffers.

Types are `u64`, `read32`, `read64`, `edit32`, `edit64`. Buffers have fixed lengths
and cannot be allocated, resized, converted to raw pointers or stored in scalars.
Loads zero-extend; stores to edit32 keep the low 32 bits. Scalar arithmetic wraps
modulo 2^64; comparisons are unsigned and produce 0 or 1. Shifts mask the amount
by 63. There is no implicit integer/string conversion, division, signed arithmetic,
floating point, heap, global mutable state, syscall, or runtime library dependency.

Expressions:

| Form | Meaning |
|---|---|
| `42`, `0xff`, scalar name | u64 literal or initialized scalar |
| `(len buffer)` | element count |
| `(load buffer index)` | checked element read |
| `(add a b)`, `(sub a b)`, `(mul a b)` | wrapping arithmetic |
| `(and a b)`, `(or a b)`, `(xor a b)`, `(not a)` | bit operations |
| `(shl a b)`, `(shr a b)` | logical shifts |
| `(eq a b)`, `ne`, `lt`, `le`, `gt`, `ge` | unsigned comparison |
| `(call function arguments...)` | synchronous reusable function call |

Statements are `(let name expression)`, `(set name expression)`,
`(store buffer index value)`, `(return expression)`,
`(if condition (do statements...) [(do statements...)])` and
`(while condition (do statements...))`. Nonzero conditions are true. `and` and
`or` are eager bitwise operations, not short circuit booleans. A local declared
inside a `do` cannot escape it. Existing locals may be updated there. Every
scalar use must have a declaration on that path. Falling through returns
UINT64_MAX. Loops have no fuel or termination proof: authors must arrange
termination. Stack consumption is fixed per function and bounded across the
acyclic call graph. Frames above 4080 bytes or calls above 24 ABI words are refused.

Bounds failure returns UINT64_MAX immediately from the function performing the
operation, preserving all prior stores. A caller receives that scalar result
and chooses how to handle it. There is no exception propagation or rollback.
Explicit failure values such as unfold's 0 are ordinary source-level returns.
Do not use UINT64_MAX as an unambiguous error channel if it is also valid data.

## Lending and storage

Pass a buffer directly or `(view buffer start count)` in a buffer argument.
Views retain the element width, base provenance and capability. Every view
checks `start <= length` and `count <= length-start` before constructing its
pointer. Every load/store independently checks the current function's bound.
An edit can be weakened to a read; a read cannot become an edit.

Reads may overlap. For one call, overlapping arguments involving any edit are
refused statically when they share a root, unless intervals are constant and
disjoint, or have syntactically identical adjacent boundaries. For example,
`(view data 0 mid)` and `(view data mid (sub (len data) mid))` are accepted.
This is a deliberately small proof procedure, not a general arithmetic solver;
valid nonobvious partitions can be refused. `(call pair data data)` is refused
when pair edits either argument. A loan lasts for the call, so the caller
recovers its access on all returns, including failure. Views do not escape.

Different root arguments are also checked at native entry for byte-range overlap
whenever either is editable. Empty ranges never conflict. A violation returns
UINT64_MAX before editing. This provides an extra defense beyond the specified
host disjointness promise. Pointer validity, alignment, lifetime and initialization
cannot be established from a C pointer and remain host promises. There are no
threads, escaping loans or asynchronous calls in the language. The static rules
and dynamic checks are compiler obligations, not a separately proved type system.

## Machine controls

`(pin word x9)` is a top-level demand for a declared scalar. Its carried value
lives in x9; operation inputs/outputs can move through scratch registers. Only
one x9 demand is supported per function, and any function with both a pin and a
call is refused rather than silently spilling the demand. Other demanded registers
are refused. Public unfold uses x9 for its running decoded word across iterations.
The backend uses x10..x17 as scratch, frequency-ranked locals in saved x19..x28,
and bounded stack slots for the rest. It preserves all callee-saved registers.

`(simd-or destination di a ai b bi)` ORs two u64 lanes with NEON. All three
2-element ranges are checked before loading; both loads precede the store.
It accepts editable destination and read or edit 64-bit sources. Eight-byte
alignment suffices for the emitted vector accesses. It does not round or widen
the accessible range. `vector_or` demonstrates a tail and arbitrary counts.

`(exact 0xd503201f)` demands a NOP. Other arbitrary encodings are refused.
`(encoded xor 0xca0a016a a b)` demands the specific EOR x10,x11,x10 encoding
for the declared meaning. Other supported operation/encoding pairs appear in
`build.py`'s small `choices` table. The compiler refuses a mismatched encoding or
an instruction form displaced by an optimization. There is no unchecked raw-code
escape. Memory representation is contiguous little-endian u32/u64; arbitrary
struct layouts, register banks and instruction selection remain limitations.

The default `--schedule left` evaluates pure expression operands left first.
`--schedule right` evaluates them right first and puts a NOP between an if's
comparison and flag-consuming branch. Calls preserve left-first evaluation;
loads never cross a store statement. These are two schedules of the same meaning,
not two independent validators. Supply the matching schedule to both commands:

```sh
python3 -B build.py public.src /tmp/right.o --schedule right
clang tests/smoke.c /tmp/right.o -o /tmp/right
python3 -B check.py public.src /tmp/right --schedule right
```

## Evidence and trust

The checker parses a thin Arm64 unstripped Mach-O executable, locates external
function symbols, verifies executable read-only mappings and section/file bounds,
requires one consistent translation for all function addresses, and compares every
function byte with freshly compiled source. Thus it checks actual linked
instructions and internal call destinations, not an object hash or a stale
sidecar. It fails on changed instructions, changed relative call destinations,
wrong schedules, missing symbols and source changes that alter the code.
Unsupported containers, stripped executables and non-Arm64 inputs are refused.
Comments or other source changes producing identical instructions need not fail.

This is linked byte correspondence, **not independent semantic verification**.
The compiler and checker share translation code. A matching wrong translation
would pass. The tests provide separate C and Rust behavioral evidence; they are
not exhaustive proofs. Trust includes Python, the compiler/checker, instruction
encodings and ABI, clang/linker, OS loader, hardware and the C host's storage
promises. The checker does not certify the C driver, imported libraries, whole
process behavior, termination, or execution after someone modifies a checked file.
Check immediately before execution in a directory you control. Tamper tests never
execute their corrupted files. For human inspection run `otool -tvV /tmp/tide-smoke`.

Read [RESULTS.md](RESULTS.md) for frozen measurements, failed approaches and limits.
