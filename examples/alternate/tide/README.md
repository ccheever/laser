# Tide

Tide compiles finite, borrowed-buffer functions to leaf routines for
little-endian Darwin arm64. Write an ordinary function first. To take over
part of its implementation, replace a basic block and prove its effect at
the boundary. Deleting that replacement gives the compiler control again.

## Try it

Use Python 3.9+ with the Apple command line tools. Run from this directory.

```sh
python3 -B test.py
python3 -B tide.py inspect alternate.tide --only carry
python3 -B tide.py build alternate.tide -o public.o
python3 -B tide.py build extra.tide -o extra.o
clang -O2 exercise.c public.o extra.o -o trial
python3 -B tide.py check alternate.tide trial &&
python3 -B tide.py check extra.tide trial &&
./trial
otool -tvj trial
```

Use `suite.tide` in place of `alternate.tide` in both build and check to
get automatic scheduling. The two files have the same entries and bodies.
Only the latter requests `carry.lock`. For a different program, link the
generated object to an ordinary C caller and check the resulting executable
against each Tide input. Keep the executable unstripped. Check again after
any change. No generated headers, runtime, initializer or library are needed.

One local trial with system Python 3.9.6 took 0.09 seconds for the alternate
object and 0.05 seconds for its final check, including process startup, via
`/usr/bin/time -p`. That object occupied 800 bytes. The two functions were
96 and 152 bytes. These are sample costs, with no performance claim about
other hosts or workloads.

## Write an entry

```python
def mix(old, word):
    return (old * 257) ^ word

@entry(0)
def hashes(a: read32, b: edit64, seed: u64):
    h = seed
    for i in rows(1, a, b):
        h = mix(h, a[i])
        b[i] = h
        if not h:
            return i
    return len(a)
```

This fragment uses the following C interface.

```c
uint64_t hashes(const uint32_t *a, uint32_t na,
                uint64_t *b, uint32_t nb, uint64_t seed);
```

Only Python's expression and statement parser is shared. Tide source never
executes as Python. A file contains entries and nonrecursive expression
helpers. Arguments evaluate once, left to right, before a helper runs. It
inlines with the actual types and buffer identities. Helpers can read
buffers and fail. They have no stores or captures. Unused helpers are refused.
See `extra.tide` for data-dependent addresses, partial failure, nested loops,
control flow, vectors and stack arguments.

* An entry returns a u64 on all paths. Its annotation supplies a literal
  fallback return value on a failed index or shape check. Earlier stores
  remain visible on every exit, including failure. A store evaluates its
  right side before the target index. Later loads see the updated elements.
* Entry parameters and loop cursors are immutable. First local assignment
  binds a scalar or pair for the rest of that suite. Inner suites may update
  existing locals, including by augmented assignment. A copy of a scalar
  or pair copies its bits. A buffer is never a local value or return value.
* Use `u32` or `u64` parameters. Values are zero-extended into unsigned
  64-bit arithmetic. Literals fit u64. Arithmetic wraps modulo 2^64.
  Operators are `+`, `-`, `*`, `//`, `%`, `&`, `|`, `^`, `~`, `<<`, `>>`
  and `ror(x, count)`. Counts use their low six bits. Right shift fills
  with zero. Division by zero returns zero and remainder by zero returns
  the dividend. Index arithmetic wraps too, then bounds apply.
* `if` with optional `else` tests a scalar for nonzero or uses one unsigned
  comparison. Combine tests with short-circuit `and`, `or`, `not`.
  `range(stop)` or `range(start, stop)` walks the half-open interval.
  `reverse` walks the same interval backwards. Bounds are snapshotted.
  A start at or above stop means zero iterations. Use `break` and
  `continue` for the innermost loop. No recursion or open-ended jumps.
* `rows(width, a, b, ...)` requires equal counts divisible by a literal
  width in 1..4095 before any iteration. Cursors are row **element indices**
  from zero in steps of width. `backrows` visits these in reverse.
  An additional argument `view(b, offset)` instead requires space for
  `len(a)` at an immutable scalar parameter or cursor offset in b.
  Index the original buffer as `b[offset+i]`. Even an empty view checks
  its start. Use a plain range when shape failure needs a custom exit.
* `readN` and `editN` accept N of 8, 16, 32 or 64. Scalar loads zero-extend
  and stores keep the low N bits. `pair(a,i)` loads two consecutive 64-bit
  elements. `splat(s)` repeats a scalar twice. Operators `+ - & | ^ ~` on
  pairs act lane by lane. Assign a pair to `b[i]` to store two words.
  Shape checks and both lane bounds precede that store.

## What the caller owes

Each buffer consumes its pointer followed by its u32 count in elements.
The pointer must be non-null, aligned to N/8 bytes even when empty, and
valid for a contiguous initialized region of at least count times N/8
bytes for this call. Use ordinary, nonvolatile memory. No wraparound of
actual address ranges. Pair operations on normal memory need only 8-byte
alignment. Reads may overlap reads. Edits require exclusive ownership,
including against other arguments, threads and concurrent readers.
The host establishes these conditions and follows the platform C ABI.
There is no runtime test for a lying count, misalignment or an aliased edit.
The language rejects writes through a read and cannot save a pointer for
later. There are no raw pointers, allocations, deallocations or callbacks.

A buffer argument occupies two integer positions. The first eight positions
use x0..x7 with explicit zero extension for u32. Additional arguments are
read at naturally aligned offsets above incoming SP. Locals use x0..x17
and v0..v7 or v16..v31. There is no spill path. Register exhaustion is a
compile error. Both public functions use zero local stack, zero incoming
stack arguments and zero bytes of additional data memory. Their only data
copies are register computations, loads and explicit result stores.
`inspect` reports incoming stack use separately for larger signatures.

## Select instructions

1. Place `block("step")` before the code of interest. Mark another boundary
   if desired. Branches and their targets split blocks automatically.
2. Run `python3 -B tide.py inspect my.tide --only my_entry`. Copy one or
   more complete labeled blocks into a sibling `my.lock` and request them
   with `@entry(failure, "my.lock")`. Omitted blocks remain automatic.
3. Edit the instructions. The first two fields are function-relative byte
   offset and little-endian instruction **word**, both in hex. For example,
   `d65f03c0` means bytes `c0 03 5f d6`. Use `-` for either field while
   experimenting. Operands use decimal immediates, physical registers,
   and explicit branch labels. Reinspect to obtain all final offsets and
   words. Copy them back to demand exact layout. Entries align to 16 bytes.
4. Rebuild and check. A refusal points to the block and source line or
   offending word. A changed branch distance can invalidate pinned words
   even in an otherwise unchanged block.

`machine.py` defines the closed instruction vocabulary and assembly
spellings. `ux` writes W, `movi` and `patch` select MOVZ and MOVK,
`addr` adds a shifted register and `scale` shifts by three. ld/st suffixes
1, 2, 4, 8 give element size in bytes and take element indices. The q
suffix transfers 16 bytes using a byte offset. Vector bitwise operations
span 128 bits and vector sums or differences use two 64-bit lanes.
`carry.lock` pins offsets, registers, encodings and branches. It groups
loads, changes destinations and preserves live NZCV across intervening
instructions. `linear.lock` shows a shorter schedule replacing two
multiply and add/subtract sequences with MADD and MSUB.

## Evidence and limits

* **Source and bounds.** The trusted frontend checks types, scopes and
  permissions and constructs the register plan. General accesses compare
  the index against count. A pair checks the first index before adding one,
  so the second check cannot wrap. For a row loop the frontend recognizes
  sums of that cursor, its immutable view offset when required, and literal
  offsets contained in the row. Counts are u32, arithmetic uses 64 bits
  and view fit checks use subtraction after checking the start. Equal
  lengths and divisibility establish the row invariant. Inline helper uses
  keep these facts when the registers match. Other expressions retain
  dynamic guards. A range walks toward its exclusive endpoint and never
  increments past it. The reverse form decrements only when nonempty.
* **Substitution.** For each block the checker assigns distinct symbolic
  inputs to every available register. It compares all outgoing registers,
  exit kind, predicate, destination, ordered writes and reads grouped by
  number of preceding writes. Equal read groups permit independent loads
  to move. A new compare replaces the earlier flag source. No conditional
  branch can consume flags from a previous block. A small set of integer
  identities normalizes terms, including BIC and fused modular arithmetic.
  This permits block-by-block induction with the same fallthrough layout.
  The check is conservative. It can reject a harmless dead temporary,
  a different iteration order or a correct rewrite beyond these identities.
* **Identity.** clang assembles a restricted vocabulary. A separate decoder
  checks every word of both the object and linked functions against the
  selected plan, including the concrete displacement to each unique block
  start. It repeats the effect check on decoded instructions. The checker
  resolves external symbols, checks section extents, alignment and final
  text mapping and compares an embedded SHA-256 of source, locks and
  compiler files. The stamp detects staleness. It is no signature.
  This assumes a conventional Apple linker and loader, an intact symbol
  table and no subsequent rewriting, rebinding or hostile image forgery.
  Code outside the declared functions, including caller behavior, remains
  outside this check.
* **Tests.** `test.py` links and verifies both schedules before execution.
  `exercise.c` compares results and edits to independently written C loops
  on deterministic inputs. The test also challenges substitutions, changes
  only a source newline, and flips each of 1,984 bits in the linked
  alternate bodies in memory. It never executes a mutation. These tests
  sample semantics. They cannot prove translation of arbitrary source,
  every u32 count or every machine decoding. A bug in register placement,
  bounds reasoning or the machine model could survive. Trusted dependencies
  include the three compiler modules, Python and its standard library,
  Apple tools, Darwin ABI, loader, CPU and memory model. The C compiler and
  harness also matter for differential evidence.

## Why this design

The choice of a restricted surface and direct register placement makes
costs and refusal sites easy to inspect. An optimizing C backend would
offer wider program coverage, with less control over final layout and
live state. Raw assembly islands would be compact but leave correspondence
to manual review. A symbolic boundary on one basic block keeps the solver
small and avoids proving arbitrary loop invariants for each rescheduling.
The price is narrow rewrites, no general interprocedural optimization and
sensitivity to register placement.

Today, compose by specializing pure expressions or by calling checked leaves
from the host. The host retains resource lifetimes and cleanup. A larger
system could add separately compiled calls with summaries of permitted
borrows, failure effects, clobbers and bounded scratch. Borrow splitting
would require disjointness evidence and joins on every exit. Richer loop
changes would need invariants over live values and memory. Those are open
design questions. Tide currently has no owned storage, user-defined types,
cross-entry calls, spills or general proof of frontend correctness.
