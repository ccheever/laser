# Rill

Rill makes a function an executable specification. The same definition can be
run by a small reference evaluator or compiled into native ARM64 instructions.
A refinement declaration selects storage and instruction choices without changing
callers. This experiment includes a mechanically checked stack-to-register
refinement, not a general theorem prover for arbitrary replacement algorithms.

Requires this local Apple Silicon Mac, installed Python 3 and clang. No packages,
setup, network, allocator or runtime library is needed by compiled functions.
Rust is optional, only for the benchmark. All compilation products go to temporary
directories. The submission consists only of source and documentation.

## Start here

From this directory:

```sh
python3 -B test.py
OUT=$(mktemp -d /tmp/rill-user.XXXXXX)
python3 -B build.py examples.src "$OUT/examples.o"
clang -O2 examples.c "$OUT/examples.o" -o "$OUT/examples"
python3 -B check.py examples.src "$OUT/examples"
"$OUT/examples"
```

`examples.c` is an ordinary C caller, demonstrating reusable functions, dynamic
operands, read32, splitting an edit, recovery, and preserved partial results.
To compile the public workloads and use the supplied binary test adapter:

```sh
python3 -B build.py public.src "$OUT/public.o"
clang -O2 driver.c "$OUT/public.o" -o "$OUT/public"
python3 -B check.py public.src "$OUT/public"
```

`driver.c` takes an entry name and a binary input filename; `test.py` documents
and generates its packets. For a normal application, replace it with your C
caller. Never strip the executable before checking. Check before executing.
Objects contain no main and need no Rill runtime. Compiler/checker accept other
source paths and absolute output paths. Choose a fresh output filename; existing
outputs are refused rather than overwritten. Invalid compilation publishes no
output. `python3 -B benchmark.py` runs optional C and Rust comparisons.

## Write a program

```text
spec sum(data: read64, seed: u64) fails 99 {
    let acc = seed;
    let i = 0;
    while i < len(data) {
        acc = acc + data[i];
        i = i + 1;
    }
    return acc;
}
```

Its C declaration is:

```c
#include <stdint.h>
extern uint64_t sum(const uint64_t *data, uint32_t count, uint64_t seed);
```

All functions return u64. A buffer parameter expands to a pointer followed by a
uint32_t element count. Declaration order is ABI order; edit pointers omit const.
The six-buffer `solve` demonstrates stack-passed arguments as well as register
arguments. All function names are ordinary public C symbols. No name or algorithm
has special treatment. Functions in a source file can call any other definition
in that file, including forward definitions. There are no imports or external
function declarations. Separate C translation units can call compiled Rill.

A specification consists of `spec name(parameters) fails INTEGER { statements }`.
Types are `u64`, `read32`, `read64`, `edit32`, `edit64`. Scalars are unsigned 64-bit
values, including constants, comparisons, counts and loaded u32s. There are no
implicit pointers, casts, strings or dynamic type conversions. Buffer widths and
mutability must match at calls; edit may be lent as read. Names must be declared
before use; shadowing a live name is rejected. Reusing a name in disjoint scopes requires the same storage type. Blocks give declarations lexical
scope. All functions must end syntactically with a return, even if earlier paths
return. Comments begin `//`.

Statements:

- `let x = expression;` declares a mutable scalar; `x = expression;` assigns it.
- `buffer[index] = expression;` writes through an edit parameter/view.
- `return expression;` exits, preserving all preceding stores.
- `if expression { ... } else { ... }` (else optional).
- `while expression { ... }` repeats while nonzero.
- `view v = source[lo:hi];` makes a checked half-open **read** view.
- `split buffer at count into left, right;` makes checked disjoint siblings.

Expressions include decimal and hex u64 literals, names, loads `b[i]`, `len(b)`,
function calls, parentheses, unary `~ ! -`, and binary operations. In increasing
precedence: `||`, `&&`, `|`, `^`, `&`, `== !=`, `< > <= >=`, `<< >>`, `+ -`, `*`.
Binary operators associate left; unary binds tighter than binary operators.
Comparisons are unsigned and return 0 or 1. Arithmetic wraps modulo 2^64.
Shifts use the low six bits of the shift amount. A u32 store truncates to 32 bits;
a u32 load zero extends. `&&` and `||` are **eager**, not short circuit. All
operands and call arguments evaluate left to right. Unknown operations, variables,
controls and types are rejected. Division and floating point are absent.

Every load/store has an unsigned bounds check. An invalid index, split or view
immediately returns the current function's `fails` literal. There is no rollback:
previous stores survive. A caller receives a normal u64 status and chooses how
to propagate it. `fails` is deliberately not a distinct error type. Public solve
validates geometry and initial columns before its first edit, while unfold
explicitly checks each raw word before editing it. These are user code, not
compiler rules. Empty buffers still require a non-null, aligned live host pointer.

Loops are ordinary potentially nonterminating loops. Recursive call cycles are
rejected, so stack depth is statically bounded. Public loops terminate on finite
counts/limits; solve rejects MAX limit before edits. The reference evaluator uses
a configurable fuel budget to avoid hanging test tools; fuel exhaustion is a
tooling error, not a native return value. Native execution has no fuel counter.

## Lending, subdivision and recovery

A read permits loads; an edit permits loads and stores. Buffer values cannot be
stored in memory, returned, forged, or copied into scalar variables. The host
promises initialized, live, naturally aligned storage and that every edit argument
is disjoint from every other buffer argument. Read arguments may overlap. The
compiler cannot inspect host allocations or enforce this C boundary promise.

Inside Rill, call checking rejects two arguments with the same root if either is
an edit, unless the arguments descend from different sides of a checked split.
Read views may overlap. Editable views require `split`; arbitrary dynamic edit
slices are deliberately not admitted. A split suspends the parent for the rest of
that lexical block. At block exit the parent is usable again. Callee borrows end
at return, including failure returns. No runtime ownership counters are needed.
`examples.src` demonstrates nested calls with disjoint siblings and parent
recovery. These are path-sensitive structural separation checks, not arithmetic
interval solving. A pair of disjoint read views of one root cannot later be
promoted to edits. `bad.src` is an actual rejected conflicting call.

## Replace and verify an implementation

```text
refine unfold using register {
    pin prev = x9;
    encode xor = 0xca0b014a;
}
```

The executable specification remains unchanged. Removing this declaration, or
replacing it with `refine unfold using stack { }`, chooses stack storage. Only
one function-scope scalar can demand x9. It remains there across loop iterations;
ABI input/output and ordinary expression temporaries still require moves. Calls
inside that function are refused, because x9 is caller-saved. x19, conflicting
pins, unknown strategies, SIMD demands and unsupported controls are refused.
There is no silent fallback. This is a small control surface, not complete
expert-assembly control.

`encode` accepts exact instruction words for `add`, `sub`, `xor`, `and`, `or` on
x10 and x11 yielding x10. Add/sub allow their ordinary or flag-setting forms.
The compiler owns comparison/branch pairs and emits flag consumers immediately;
these extra flag writes therefore cannot cross a live flag dependency. Exact
words are checked against an explicit semantic whitelist, not accepted as opaque
assembly. EOR's accepted word is 0xca0b014a; a SUB word demanded as XOR is rejected.
There are no arbitrary encodings, intrinsics, explicit branch schedules or SIMD
operations yet. Buffer element size, memory access order, splitting and pinning
are the available representation/location/order controls. Statements and eager
expressions preserve source access order.

`refinement.py` validates the **actual assembled object instructions** against a
separately assembled all-stack baseline. The baseline must not use x9. Every
instruction must be identical except a selected stack load/store, which must
be exactly its corresponding MOV from/to x9. Code lengths and therefore branch
positions must stay identical; calls are forbidden in this proof region. The
invariant equates the baseline stack word with x9 after initialization. The
instruction decoder rejects unsupported baseline instructions. This establishes
the storage replacement for all inputs relative to the baseline, including
failure and nontermination. It does **not** establish correctness of the baseline
compiler, nor prove a different algorithm equivalent. Unused placement demands
are refused.

`check.py source.src linked-executable` regenerates that checked implementation
and reads Mach-O directly without loading or running it. It requires thin ARM64,
an unstripped symbol table, immutable executable text, valid section mapping,
exact function extents and exact instruction words. Direct BL relocations must
resolve to the named checked callee, with no stubs or interposition. A SHA-256
identity in the linked file binds the exact source and compiler/checker source
files. Changing even a source comment is stale evidence. Checked symbols must be
unambiguous. Unsupported relocations and file formats fail closed. The C driver,
OS loader, code signing, dynamic export trie and unrelated linked functions are
outside the certificate. The symbol table/linker must truthfully describe the
actual entry points; this is not a malicious-loader or forged-symbol-table proof.
The checker does not execute corrupted code; the tests never do either.

Inspect real instructions yourself:

```sh
llvm-objdump -d "$OUT/public"
```

Byte correspondence, storage-refinement validation, borrow safety conditional on
host promises, and sampled algorithm correctness are separate claims. The test
suite checks native code against both the executable specification evaluator and
an independently written task oracle. Agreement is evidence, not a universal
algorithm proof. Trusted components include Python, the parser/type/borrow
checker, baseline lowering, primitive instruction semantics/whitelist, ARM64,
Mach-O reader and clang assembler/linker. No solver or external proof library is
used. A general independently verified compiler is not claimed.

## Limits and results

See [RESULTS.md](RESULTS.md) for measurements, actual instruction examples,
failures and uncertainty. The current native compiler is slower than optimized
Rust on both measured workloads. It is an experiment, not a production switch.
There is no heap, syscall, interpreter, recursion or unbounded stack in compiled
functions. There are no aggregates beyond buffers, generic type parameters,
modules, globals, exceptions, SIMD, ownership-polymorphic signatures or automatic
termination proofs. Calls support at most 16 expanded ABI words; frames are
limited to 4095 bytes and oversized programs are refused. Loop-local variables
have fixed frame slots reused each iteration. Scalar arguments/results give
reusable abstraction, but this is a narrow first language.
