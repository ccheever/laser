# Placement through a user call

This follow-up adds scalar pins x19–x22 to the existing x9–x15 leaf
placements. `examples/call_placed.src` is an ordinary user program: two
loop-carried values surround a real call to `fold_step` on every iteration.
The helper deliberately uses the same two pins. No function names, expressions,
algorithms, or workloads receive compiler special treatment. README.md describes
the frozen baseline; its restriction rejecting every call with pins is superseded
here for x19–x22 only.

A user writes, for example:

```text
var left @x19 = seed;
var right @x20 = seed ^ 0x9e37;
// Within a loop:
var word = fold_step(data[i], i);
insn eor left, word;
insn add right, left;
```

The frontend permits live pins across calls only when all are in x19–x22.
It emits fixed-register read/write inline-assembly operands immediately before
and after each emitted user call, in addition to the existing initialization,
assignment, loop-head and instruction-operand materialization. These empty
assembly statements generate no instruction themselves. Clang implements the
ordinary Darwin Arm64 callee-save convention, including prologues and all return
paths. Functions retain the existing `noinline` attribute; no forced inlining or
new calling convention is used.

## Guarantees and assumptions

* At the documented materialization points a pinned scalar occupies the requested
  register. A call's incoming and recovered caller values are materialized on
  both sides of the call. A callee can save and reuse the same register, then
  restore it: the caller's value is not promised to remain in the register while
  the callee executes.
* This is not whole-lifetime register reservation. Ordinary expressions can use
  temporaries; return values still use x0, arguments follow the normal ABI, and
  spills, copies, scheduling and stack layout are compiler choices. Explicit
  instruction updates provide concrete register operands. There is no guarantee
  of speedup or absence of memory traffic for arbitrary programs.
* Pins are scalar locals and conflict by lexical scope, rather than by computed
  last use. Duplicate live pins, vectors, and registers outside x9–x15/x19–x22
  are rejected. A live x9–x15 pin still prohibits a user call, even alongside
  callee-saved pins. Declaring x9–x15 after an earlier user call remains
  conservatively rejected, including call-containing initializers. Pins in
  ended blocks may be reused. x19–x22 may be declared after calls.
* The target is the existing local Apple clang, Darwin Arm64 ABI and thin,
  unstripped Mach-O executable. This relies on clang's fixed local register
  operands and ABI lowering, not an independent register allocator or proof.
  No external imports, recursion, arbitrary assembly, instrumentation, LTO,
  stripping or changed compiler flags are added to the supported path.
* Existing host storage/alias promises, checked failures, loans, source identity
  and linked-byte checker limits still apply. `check.py` compares every source
  function and resolves direct BL targets in the actual linked executable; it
  does not independently prove placement or source semantics. Placement tests
  inspect linked disassembly separately and execute only fresh checked binaries.

## Actual linked fast path

On this machine, `python3 -B test_placement.py --disassemble` produced these
instructions from the linked executable (addresses omitted):

```asm
_fold_step:
    stp x20, x19, [sp, #-0x10]!
    mov x19, x0
    mov x20, x1
    eor x19, x19, x20
    add x20, x20, x19
    eor x0, x19, x20, lsl #1
    ldp x20, x19, [sp], #0x10
    ret

_fold_words:                  // selected instructions; full dump via command
    stp x24, x23, [sp, #-0x40]!
    stp x22, x21, [sp, #0x10]
    stp x20, x19, [sp, #0x20]
    stp x29, x30, [sp, #0x30]
    // initialize left in x19, right in x20; handle empty input
loop:
    ldr x0, [x21, x22, lsl #3]
    mov x1, x22
    bl _fold_step
    eor x19, x19, x0
    add x20, x20, x19
    str x20, [x21, x22, lsl #3]
    add x22, x22, #1
    cmp x23, x22
    b.ne loop
    eor x0, x20, x19
    ldp x29, x30, [sp, #0x30]
    ldp x20, x19, [sp, #0x20]
    ldp x22, x21, [sp, #0x10]
    ldp x24, x23, [sp], #0x40
    ret
```

The loop uses both requested registers directly after BL, with no caller spill
or reload of either running value in that loop. The helper saves/restores 16
bytes on every call; the caller's frame is 64 bytes, for 80 bytes of simultaneous
Sprig stack in this example, excluding its host caller. Those are observations
of this build, not fixed layout or performance guarantees. Both functions total
140 instruction bytes, with one verified direct call site. The focused test
also rebuilds the same source with x21/x22, checks its linked register operands
and save/restore pairs, and executes it against the same independent C oracle.

## Reproduce

Run the existing suite plus the new focused suite:

```sh
python3 -B test.py
python3 -B test_placement.py --disassemble
```

Both remove their temporary directories. The focused tests cover 2,000 cases
per register pair (empty through 64-element loops, wrapping arithmetic and
buffer edits), all four pins together across calls, nested calls, initialization
from calls, declarations after calls and lexical reuse. They retain linked
checks for `placed.src` and `swapped.src`, the original `conflict.src` refusal,
and new mixed caller/callee-saved, unsupported-register and vector refusals.
The existing behavioral, loan, stale-identity and linked-corruption tests remain.

For a standalone linked executable, create a temporary directory **inside this
source directory**, with the following `main.c`:

```c
#include <stdint.h>
extern uint64_t fold_words(uint64_t *, uint32_t, uint64_t);
int main(void) {
    uint64_t data[] = {3, 5};
    uint64_t result = fold_words(data, 2, 7);
    return !(result == 40498 && data[0] == 40498 && data[1] == 40510);
}
```

With `D` set to that directory's absolute path:

```sh
python3 -B build.py examples/call_placed.src "$D/call.o"
clang -O2 -arch arm64 "$D/main.c" "$D/call.o" -o "$D/demo"
python3 -B check.py examples/call_placed.src "$D/demo"
llvm-objdump --disassemble "$D/demo"
"$D/demo"
```

Inspect `_fold_words` and `_fold_step`, including the BL target and both
prologues/epilogues. Remove the temporary directory when finished. Each source
remains below 1,500 lines; public sources, existing examples and README.md are
unchanged. No benchmark parity or adoption claim is made by this prototype.
