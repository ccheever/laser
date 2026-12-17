# Language reference

Relation uses Python's indentation and expression parser, but is a separate,
strictly compiled language. Python code is never executed. Files contain only
`def name(parameters) -> u64:` definitions. Every parameter requires one of
`u64`, `read32`, `read64`, `edit32`, `edit64`. Functions can call definitions before
or after themselves. Recursion and call cycles are rejected. All paths must
explicitly return a scalar. No implicit conversions between buffers and scalars.
All functions in a translation unit are exported, without inlining.

## Values and arithmetic

Local binding types are inferred once. `x = expression` initially binds a value;
subsequent assignments rebind scalars or vectors of that same type. Rebinding
buffer bindings is forbidden. Variables introduced inside a branch or loop are
local to it; preexisting scalar/vector bindings can be updated there. There is
no implicit merging of newly created branch variables. Loop indices must be
fresh. Parameters are ordinary bindings; buffer rights cannot be increased.
Names beginning `_`, type names, and function names cannot be local bindings.
Builtin/type names cannot be function names. Native C keyword spellings work as
local names through hygienic lowering; exported function names must also be
valid C identifiers to link from C (lowering rejects incompatible spellings).

`u64` is an unsigned 64-bit value. Integer literals range from 0 to 2^64-1.
`+ - * & | ^ ~` wrap modulo 2^64. Unary minus wraps. `//` and `%` are unsigned;
zero divisors cause a checked failure. `<<` and `>>` mask shift counts to six
bits; right shift is logical. `== != < <= > >=` are unsigned comparisons and
produce scalar 0 or 1. `not` tests zero. `and` and `or` produce 0 or 1 and
**evaluate all operand expressions, left to right**, including calls and checked
loads. Use nested `if` statements when later evaluation must be conditional.
Chained comparisons, floating point, strings (except the pin argument), arbitrary
Python features and unknown operations are rejected.

## Control and termination

Use `if condition:` / optional `else:`, `return expression`, and
`for i in range(start, stop[, step]):`. Bounds are evaluated once. The lower
bound is inclusive, upper exclusive; a stop <= start means zero iterations.
Step is a positive literal below 2^32, default 1. `reverse(start, stop, step)`
visits exactly that range's indices backwards, even for unaligned endpoints.
The iteration counter is private; rebinding the visible index cannot extend a
loop. There is no `while`, break, continue, exceptions, allocation or recursion.
All loops and call trees are finite, though u64 bounds can make execution
impractically long. Stack space depends on source size and maximum call depth,
not runtime buffer lengths or loop counts.

## Buffers and lending

`len(b)` is its element count. `b[i]` loads an element, zero extending read32.
`b[i] = value` requires edit rights and stores the low element-width bits.
Bounds are checked at every scalar/vector access; a failure immediately returns
UINT64_MAX from the current function. Earlier writes remain. A caller receives
this value normally and chooses whether to propagate or handle it. UINT64_MAX
is also a legal ordinary scalar: failure is a convention, not a sum type.

`part = view(parent, start, count)` creates a bounded relationship with its
parent and inherits its access rights. It checks start <= length and
count <= length-start without overflow. Views do not allocate or copy.
Their bounds survive helper calls. No addresses, casts, pointer arithmetic,
escaping references, buffer returns or stored references are exposed.

Calls lend arguments for that call's duration, recovering access on every
return, including failure. Multiple read arguments may overlap. Any argument
passed to an edit parameter must not overlap any other argument. Different
parameter roots rely on the host/caller contract. Equal roots are statically
rejected if either formal parameter edits, except when absolute constant
subview intervals prove disjoint. Nested constant offsets are accumulated.
Dynamic disjointness is conservatively refused; there is no runtime alias guard.
Live view bindings are descriptions rather than outstanding exclusive loans:
creating two overlapping views is legal, using them as conflicting call arguments
is not. Sequential loads/stores through a single root are legal. Nothing can
retain a loan after a call. These choices remove explicit recovery state while
limiting expressiveness.

```python
def add(a: read64, b: edit64) -> u64:
    if len(a) != len(b):
        return 0
    for i in range(0, len(a)):
        b[i] = b[i] + a[i]
    return 1

def pair(data: edit64) -> u64:
    left = view(data, 0, 2)
    right = view(data, 2, 2)
    return add(left, right)
```

`add(data, data)` is refused; reads overlapping an edit are conflicts too.
Invalid subview construction returns UINT64_MAX before the call.

## Machine controls

`v = splat(scalar)` produces a two-lane u64 SIMD value. `vload(b,i)` loads
adjacent u64 elements with a two-element check; `vstore(b,i,v)` writes both.
Vector `+ - * & | ^ ~` operate lane-wise. The target has NEON; the backend chooses
encodings and may combine traffic. These operations do not promise literal
load/store instruction counts. Scalar read32/edit32 views control element width.
Host allocation controls physical placement; source views control subdivision
and access order. No structs, alignment clauses or arbitrary location demands.

`word = pin("x9", initial)` requests x9 at binding/assignment assembly boundaries.
Only one pin per function is supported. Reassign normally. Functions containing
a pin cannot call another source function; demands for any other register are
refused. Clang's constrained register allocation is trusted; this is not a
whole-function register-residency proof. The actual public unfold loop keeps the
running decoded word continuously in x9, as shown in RESULTS.md.

`eor(a,b)` emits an explicit scalar AArch64 EOR through constrained assembly.
`eq64(a,b)` emits CMP followed immediately by CSET EQ; flags are private to that
operation and declared clobbered. `encoding(0xd503201f)` emits precisely NOP;
all other raw encodings are refused. `fence()` emits DMB ISH with a compiler
memory clobber. Branches come from structured control; arbitrary branch
encodings, exposed flags, general inline assembly and custom calling conventions
are unsupported. Calls may require register moves, stack frames or tail branches;
use the linked disassembly to inspect those costs. These limits are deliberate
refusals, not claims to satisfy every expert control in the brief.
