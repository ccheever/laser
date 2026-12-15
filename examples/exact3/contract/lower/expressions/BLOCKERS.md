# Expressions

## Friction

The default Xcode 27.2 SDK fails to link even a standalone K boolean test
with the installed lld. The first full parity run reported
`ld64.lld: error: could not load TAPI file .../usr/lib/libm.tbd: malformed file`
and `unknown target arm64e.x1-macos`. Selecting the installed SDK 26 with
SDKROOT resolved this. The driver discovers it through pkgutil. No K change.
For the Rust oracle, linking only rlib directories loses procedural macros
(E0463). Use every artifact directory from Cargo JSON and -Cpanic=abort to
match the release profile.

The first Wasm test build reported `suite.cl_expressions_shape_check (function 87), declared on K line 2363: Lean cutpoint check failed. Function not proved. See loops on K lines 2373, 2377.`
The function unpacked three FixedArrays then looped through capacity and output
comparisons. Passing their slices to cl_expressions_shape_arrays instead kept
both loops intact and certified. Prefer keeping setup and comparison together.

The failing Wasm case is reproducible at the shape comparison boundary.
The original form kept the following loop in the function that filled
the three arrays, with expected IDs unpacked from the Rust vector.

```lsrk
  for i in 0..<n:
    if ids[i]!=expected.read_u32_le(i*4): return false
```

The passing version in oracle/replay.lsrk separates unpacking from
cl_expressions_shape_arrays. The arrays and comparisons still run on
each target. The diagnostic above came from the full joined suite.
I did not isolate it in a standalone reduced file. No compiler change
or unchecked build was needed.

A later validation test hit the same Wasm boundary. The error was
`suite.test_cl_expressions_picture_ranges (function 489), declared on K line 8617: Lean cutpoint check failed. Function not proved. See loops on K lines 8623, 8630.`
Keeping the three arrays in the caller and passing slices to
`cl_expressions_picture_ranges` retained both loops and all comparisons.
A single function with local fixed arrays would be easier to maintain.

A multiline expression closed on a separate line produced
`close delimiters on the same line`. Keep the checked constructor on
one line for now. The reserved local `out` also failed with
`[LSR0002] expected binding name`. Use `items` for the destination.
Multiline constructors and a diagnostic naming reserved words would help.

The empty-package test held a command slice into a module row, then
edited the row between calls. The compiler reported
`[LSR1003] aliasing conflict on row: cannot acquire Exclusive access while Shared lock ... is active (Law 1)`.
The test now lends separate command and module arrays. A last-use
diagnostic pointing to the retained slice binding would help.

## Remaining production dependency

**contract/lower/src/expr.rs** needs a checked occurrence lookup for
one live lowering generation. In particular, nested ternaries need their
own inferred type under the current lexical scope. A cache miss and a
cached inference failure must remain distinct. At the reference pin,
`contract/types/src/lib.rs:1017` exposes `infer_recording_ternaries` with
a `HashMap<*const Expr, Option<Ty>>`. A Rust address cannot serve as a
ClStore occurrence ID. There is no K producer of that mapping in this
checkout. The lead also records the missing live job and occurrence map
in LEAD-NOTES.md under 0b618a2e6.

Run `./check.sh replay` to exercise
[the reduced case](repro/checked_scope.lsrk) with the production fragments.
The same resolved local under two scope IDs emits the same load. A nested
visit requests the memo. For the same entity, changing its expected
carrier from numeric to string requires ToString, while a numeric target
does not. The scope number by itself cannot supply that answer. This is a
missing service in the joined port. The reproducer is a passing test of
the boundary, not a compiler failure.

The direct memo lookup and inference block spans lines 841–855, **15 of
1,352 lines (1.11%)**. The enclosing ternary function spans 831–892,
**62 lines (4.59%)**, including logic already driven by K. The live typed
visitor, expansion and callback paths together occupy lines 145–1196,
**1,052 lines (77.81%)**. This wider range overlaps K substitutions for
loads, calls, binary operations, budgets, templates, callback layout
and field ordering. The new K callback path borrows the frame, cursor,
labels, patch list and instructions. It still needs the lexical binding
types and a typed visit of the arrow body. A named K function parameter
cannot supply the missing occurrence and inference data.
It measures the surface requiring integration, not a count of missing
statements. The entire file stays partial. The adapter still walks the
general syntax, resolves scoped names and shared reads, specializes
records and function bodies and calls the path, text and inference
services. It holds the Rust memo for that visit.

The required interface is a generation-scoped mapping from occurrence
and lexical environment to resolved reference, type or recorded failure.
Use the builder that reserved the body’s type and string IDs. Fill the
nested memo once per outer inference and drop it on either outer exit.
The K step protocol already distinguishes cache hits, misses, conditional
conversions and outer cleanup. No compiler change or layout change is
requested.
