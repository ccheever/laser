# Loom

A small experimental systems language for this local Darwin Arm64 Mac. Python 3
parses and checks source; the compiler emits AArch64 assembly and invokes the
installed clang assembler. Output is a genuine relocatable Mach-O object. There
is no interpreter, allocator, system call or runtime library in generated code.
No installation or packages are needed. This implementation is frozen; see
[RESULTS.md](RESULTS.md) for measurements, trust boundaries and missing controls.

Run from this directory:

```sh
python3 -B test.py
python3 -B build.py public.src /private/tmp/program.o
clang -O2 examples/driver.c /private/tmp/program.o -o /private/tmp/program
python3 -B check.py public.src /private/tmp/program
/private/tmp/program
```

The example prints `status=0; 7 4 13 0 12`. Never run a modified executable as
part of checking it. `check.py` only reads it. Clang's default unstripped executable
is supported; stripped, fat, arm64e, dynamically relocated text and non-executable
inputs are unsupported. Do not strip the function end symbols.

`build.py INPUT OUTPUT [--asm ASSEMBLY]` accepts arbitrary source and output paths,
including spaces. Source need not be called `public.src`. Intermediates are deleted.
Invalid input returns nonzero with a diagnostic, without producing a fresh object.
The output object exports every source function plus `loom_end_NAME` range markers.
A module contains all its definitions, in any order. Calls across source files,
imports and external declarations are currently unsupported; concatenate definitions
into one source module. C can call any exported function from another object.

For independent optimized Rust comparisons (installed rustc required):

```sh
python3 -B benchmark.py
```

## Write a program

```text
fn sum(data: read64, bias: u64) {
    let total = bias;
    let i = 0;
    while i < data.len {
        total = total + data[i];
        i = i + 1;
    }
    return total;
}
```

Compile this as `sum.src`. Its C declaration is
`uint64_t sum(const uint64_t *data, uint32_t count, uint64_t bias);`.
Every buffer parameter expands to pointer then uint32 count, in declaration order.
Every function returns uint64. There is no `main` requirement or special entry name.
See [public.src](public.src) for all four trial programs and
[examples/reuse.src](examples/reuse.src) for ordinary reusable functions.

## Language reference

* Types: `u64`, `read32`, `read64`, `edit32`, `edit64`. Buffers carry a pointer,
  element count, element width and access permission. Reads produce u64;
  edit32 stores truncate to the low 32 bits. Counts are immutable u32 values,
  zero-extended into expressions. No raw pointers, casts, heap or local arrays.
* Decimal and `0x` hexadecimal literals must fit u64. Arithmetic wraps modulo
  2^64; comparisons are unsigned and produce 0 or 1. Shifts use the low six bits
  of their count, including a shift by 64 behaving like a shift by zero.
* Operators, from low to high precedence: `||`, `&&`, `|`, `^`, `&`,
  `== !=`, `< <= > >=`, `<< >>`, `+ -`, `*`, then unary `! ~ -`.
  Binary operators associate left. Parentheses override precedence.
  Logical operators short circuit. Other operands and call arguments evaluate
  left to right. Division and remainder are deliberately unsupported.
* `let name = expression;` creates a mutable scalar. Scalar parameters are also
  mutable. `name = expression;` assigns. Locals are visible after declaration
  until the end of their block. Shadowing an in-scope name is rejected.
* `data[index]` reads; `data[index] = expression;` edits. A store evaluates its
  value before its index. Every access checks its bounds before touching memory.
* `if expression { ... } else { ... }`, `while expression { ... }`, `break;`,
  `continue;`, `return expression;`, and `guard condition else expression;`
  are statements. Any nonzero condition is true. A failed guard returns its
  expression from the current function. Else is optional; braces are required.
* Calls such as `let ok = fill(data, 10);` use checked signatures. Forward
  definitions work. Calls are actual ABI calls, with no body cloning. Recursion
  is rejected. Every function must have a structurally evident return path;
  even an intentional endless loop needs an unreachable final return.
* Comments start with `//`. All statements shown with semicolons require them.
  Unknown operations, unknown names, extra arguments and unsupported encodings
  are errors. Identifiers use ASCII letters, digits and underscore, beginning
  with a letter or underscore. Keywords, builtins and `loom_` names are reserved.

## Lending and failures

`view part = data[start:count];` creates a bounded view, using a start and a
**count**, not an end. Its permission matches its parent. It cannot escape the
function. Slicing checks `start <= length` and `count <= length-start`, avoiding
unsigned overflow. A split needs no copying:

```text
view left = data[0:at];
view right = data[at:data.len - at];
let status = twin(left, right);
data[0] = status;
```

During a call, an edit argument must be disjoint from every other buffer argument;
read arguments may overlap. A read parameter cannot be upgraded to edit. The
same edit passed twice and statically overlapping constant views are compile
errors. Other same-root loans get dynamic range checks before the callee is
entered. Passing identical views is conservatively rejected even when empty.
For distinct formal roots, disjointness is inherited from the caller's obligation.
Lending suspends access only during that synchronous call; every exit returns
control and access, including failure. There are no retained references or callbacks.
The full negative compose program is [bad.src](bad.src).

Bounds, slice and dynamic loan failures return UINT64_MAX from the current
function. Earlier edits remain. This sentinel can also be an ordinary value:
there is no distinct failure type yet. Callers explicitly interpret or propagate
statuses. `guard` lets an API choose other statuses. `unfold` preserves its decoded
prefix on a zero input; `solve` completes all validation before editing anything.

The **C host promises** live, initialized, non-null, naturally aligned storage,
including zero counts, and no overlap involving an edit parameter. Loom cannot
verify allocation lifetime, initialization or external aliases. Source cannot
manufacture or return capabilities. Loops need not terminate, but every frame is
fixed and recursion is forbidden, so source cannot grow the stack without bound.
The compiler refuses frames over 4080 bytes excluding the 16-byte saved FP/LR.

## Expert controls

* `pin previous @ x9 = expression;` reserves x9 for that scalar throughout its
  lexical lifetime. It stays there across loop backedges. Only one pin per
  function is supported. Other demanded registers are refused, never approximated.
  Calls save/reload this pin using its stack slot; no claim of zero transition cost.
* `flags token = a, b;` compares unsigned scalars and snapshots architectural NZCV.
  `cc_eq(token)`, `cc_ne`, `cc_lo`, `cc_hs`, `cc_hi`, `cc_ls` test that snapshot.
  Tokens cannot be used as integers. Intervening arithmetic, comparisons and calls
  cannot stale them: emission uses `CMP; MRS`, and later `LDR; MSR; CSET`.
* `nop 0xd503201f;` emits precisely that word. Other exact encodings are refused.
  This intentionally narrow whitelist offers no unchecked machine-code escape.
* `or4(dst, di, a, ai, b, bi);` ORs four u64 words. It checks all three ranges,
  loads two Q registers per input, performs two `ORR .16b`, and stores two Q
  registers. The usual loan disjointness rules apply. No alignment beyond the
  ordinary u64 ABI is required. Compare the scalar and SIMD schedules in
  [examples/control.src](examples/control.src).

Source order controls memory order within a function: no optimization reorders
accesses. Branches use compiler-owned labels and flags. General register allocation,
custom branch schedules, arbitrary SIMD operations and arbitrary exact instructions
are open work. Unpinned locals and expression temporaries use explicit stack slots;
`--asm` and `otool -tv EXECUTABLE` reveal all loads, checks and transitions.
