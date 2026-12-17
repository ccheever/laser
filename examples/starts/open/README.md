# Sprig

Sprig is a small systems language experiment for this local Darwin Arm64 Mac.
It has real reusable functions, checked buffer views, temporary loans, wrapping
integers, SIMD values, and a few explicit Arm64 controls. All four requested
programs are ordinary language source in `public.src`. Nothing recognizes their
names or algorithms. This is a frozen experiment, not a production language.

## Run it

Installed Python 3 and Apple clang suffice for compilation and checking. The full
test also uses installed `rustc` for a comparison; no packages or downloads.

```sh
python3 -B test.py
python3 -B test.py --bench
python3 -B test.py --disassemble
```

Tests put artifacts in temporary subdirectories and remove them. Disassembly
uses installed `llvm-objdump`; alternatively use macOS `otool -tvV executable`.
The compiler creates no main function. To call one from C:

```sh
mkdir -p .run
python3 -B build.py public.src "$PWD/.run/public.o"
cat > .run/main.c <<'C'
#include <stdint.h>
extern uint64_t unfold(uint64_t *, uint32_t);
int main(void) {
    uint64_t words[] = {5, 2, 7};
    return !(unfold(words, 3) == 1 && words[1] == 7 && words[2] == 0);
}
C
clang .run/main.c .run/public.o -o .run/demo
python3 -B check.py public.src "$PWD/.run/demo"
.run/demo
```

Use arbitrary input and output paths, including spaces. Output is a standalone
relocatable Mach-O object. No hidden runtime object, allocation, system call,
interpreter, or dynamic stack is used by compiled functions. Buffer arguments
expand to pointer then `uint32_t` count; scalar arguments and every return are
`uint64_t`. Ordinary Apple C ABI handles arguments beyond x0–x7 on the stack.
Do not strip symbols, enable dead stripping, or apply instrumentation before
checking. Multiple Sprig objects can link together when their names differ;
check each source separately against the final executable. Cross-source Sprig
imports are not implemented: put definitions that call each other in one source.

## Writing programs

```text
fn sum(data: read64) -> u64 {
    var total = 0;
    var i = 0;
    while i < len(data) {
        total = total + data[i];
        i = i + 1;
    }
    return total;
}
```

Definitions may appear in any order. Arguments have types `u64`, `read32`,
`edit32`, `read64`, or `edit64`. Local `var` declarations infer `u64` or `v2`.
Arguments are immutable bindings; edit arguments permit writes to their storage.
Locals have block scope and cannot shadow an existing name. Functions return
only `u64`. Calls are real non-inlined ABI calls, even within a source file.
The whole call graph must be acyclic, so stack use has a static finite bound.
There are no pointers in user expressions, heap objects, arrays of locals,
references that escape, exceptions, globals, or implicit conversions to buffers.

Statements are `var name = expression;`, assignment, expression statement,
`if condition { ... } else { ... }`, `while condition { ... }`, `break;`,
`continue;`, and `return value;`. Braces and semicolons are required. Comments
start with `//`. Unknown names, instructions, operations and types are errors.
Function names beginning `_` and builtin names are reserved.

Decimal and hexadecimal literals fit unsigned 64 bits. Scalar `+ - *`, unary
`-`, and bit operations wrap modulo 2^64. `~ & | ^ << >>`, comparisons, `! && ||`,
and unsigned `/ %` are supported. Shift counts are masked by 63. Comparisons
return u64 0 or 1. Precedence follows C; parenthesize when uncertain. Evaluation
is left to right, including call arguments. `&&` and `||` short circuit, including
bounds checks and effects. Reading `edit32` yields zero-extended u64; storing to
it truncates to 32 bits. There is no signed arithmetic or floating point.

A failed bounds/slice check or division by zero returns UINT64_MAX from the
**current function**, retaining earlier edits. Falling off a function also
returns UINT64_MAX. A caller chooses what a returned status means; failures do
not automatically propagate through calls. All indexing is checked before the
access; vector access checks two elements. There is no rollback. Loops can run
forever: termination and algorithmic complexity are the author's obligations.

## Lending storage

`len(buffer)` is an element count. `buffer[lo:hi]` is a checked half-open view,
accepted as a buffer argument. Reads may overlap. An edit loan must be disjoint
from every other argument in the same call, including read arguments. Loans
end on every return, including checked failure. A callee cannot retain a view.
The caller recovers access immediately and sees all partial results.

At each public C boundary the **host promises** live, initialized, non-null,
naturally aligned storage of the stated extent, and that every edit is disjoint
from all other arguments. Host memory validity and aliasing are not dynamically
checked. Within Sprig, the compiler checks permissions and preserves each
view's original root and bounds. Different argument roots inherit the host
promise. For a shared root the compiler accepts two slices only if their
endpoints prove disjoint: literal nonoverlap or a shared adjacent endpoint on
the same parent. Other overlap questions are conservatively rejected. There
is no runtime overlap test and no general symbolic inequality solver.

`examples/general.src` demonstrates splitting an edit into adjacent slices,
reading before a helper edits the buffer, short circuiting, and partial failure.
`compose` lends overlapping read slices and distinct edits to actual `carry`,
then lends one recovered edit to actual `unfold`. `bad.src` must fail:

```sh
python3 -B build.py bad.src "$PWD/.run/bad.o"
# error: conflicting loans of incoming to carry
```

## Native controls

`vec(a,b)` constructs two u64 lanes. `vload(buffer,index)` and
`vstore(edit,index,vector)` access two words, with no stronger alignment demand
than the buffer's 8 bytes. Vectors support wrapping `+ -` and `~ & | ^`.
`anydiff(a,b)` returns a scalar predicate. These operations compile to native
NEON instructions; scalar/vector transfers are real instructions, not free.

`var prev @x9 = expression;` requests a fixed scalar register. Supported registers
are x9–x15; other requests and conflicting live pins are rejected. A pin is
materialized at initialization, assignments, loop heads and explicit instruction
operands. Ordinary expressions may use temporaries; this is not a promise that
all computation uses that register. Calls while a pin is live are rejected;
declaring a pin after a prior call is also conservatively rejected. The public
unfold uses `insn eor prev, word;`, forcing the running decoded word in x9 across
iterations. `examples/unfold_plain.src` gives the same meaning with the optimizer
choosing the schedule and registers, without changes to the caller ABI.

Supported two-operand update statements: `insn eor/orr/and/bic/add/sub dest, rhs;`.
`insn adds dest, rhs, carry;` emits an indivisible adds/cset pair and writes the
carry as 0/1 to a distinct mutable scalar. Flags do not escape this pair, so a
later instruction cannot silently invalidate them. `insn nop;` demands the exact
encoding 0xd503201f. `insn dmb;` emits `dmb ish` with a compiler memory barrier.
There is no arbitrary machine-code escape. Structured conditionals control
branches; exact branch scheduling, arbitrary encodings and cross-call register
contracts remain unsupported. This is a deliberately limited control surface.
Storage is caller-owned contiguous native-endian memory; layout and slice offsets
are explicit. C optimization can reorder unobservable operations; the language
does not specify every machine instruction's order. It has no thread/data-race
model or atomic memory operations.

## What check.py establishes

It reads the **actual linked** thin Arm64 executable, rebuilds the source in a
temporary directory, and compares every byte of every source function to the
fresh object. Direct BL relocations are resolved to the final named target,
range checked, and compared too. The embedded identity covers exact source
bytes, the four compiler/checker Python files, flags, and clang version. Even a
comment change makes old evidence stale. No executable is run by the checker.

Only supported thin unstripped Mach-O layouts and direct BL relocations are
accepted. Literal-pool/page-address relocations, external runtime calls, linker
thunks, stripping, instrumentation and unexpected formats fail closed. A valid
program may compile but be outside this checker's supported relocation subset.
Extra unrelated driver code is outside its scope. On multiple-source links,
each source has its own identity and is checked separately.

Byte correspondence is **not** an independent proof of source semantics or
algorithmic correctness. The trusted base is Python, this frontend's type/loan
and bounds lowering, clang/assembler, the Mach-O reader/comparator, the linker
layout and the host/OS. Two backends agreeing is not evidence here. The checker
does not prove the driver calls the right function, verify unrelated code, or
prevent a file from being modified after checking. Run the exact checked file in
a trusted local environment. Malformed or mutated test binaries are only checked,
never executed. Native differential tests provide separate behavioral evidence.

Read `RESULTS.md` for measurements, real linked instructions, failed approaches,
limitations and the conjecture about Laser K. Compiler sources are `lang.py`,
`native.py`, `build.py`, `check.py`; test sources are `test.py`, `test.c` and
`baseline.rs`. Every source file is below 1,500 lines.
