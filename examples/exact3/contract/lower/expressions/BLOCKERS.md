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

Staging both the joined table and functions.lsrk's import produced
`LSR0203 duplicate native export base_map64`. The standalone assembler
now imports base_map_bytes from the same table.lsrk module. In the
reindexing test, keeping a named slice of the output across another
index build caused LSR1003. Lending the short slice at each call avoids
extending its lifetime past the last read.

## Remaining production dependency

**contract/lower/src/expr.rs** remains partial. The lead's three
published services now supply scoped occurrence storage, checked
instruction and body emission, and function lookup. The checked
visitor still has to supply their inputs.

At the reference pin, contract/types/src/lib.rs:1017 computes the
condition and branch types with the active Scope and Shapes. Its
inference walk can short-circuit before visiting a sibling. The types
group's shared/ternaries.lsrk accepts visit and return events and a
caller-supplied type on close. It cannot infer the types of those
branches from the syntax. The lowering adapter instruments the pinned
inference walk in scratch to expose parent and child ordinals and
optional results. It no longer uses a pointer-keyed FnBudget map.

The direct inference block spans 841–855 of the original 1,352 lines
(15 lines, 1.11%). The wider visitor at 145–1196 spans 1,052 lines
(77.81%) and overlaps the K paths. These counts describe integration
scope. They do not estimate missing lines. Rust still walks general
syntax, resolves lexical names, expands function and shared bodies,
and supplies typed, path, text and builder services. The concrete
missing inputs and publication boundary are in NOTES.md.

Run `./check.sh replay` for repro/checked_scope.lsrk and the imported
services. A local load in two scopes can have the same bytes while
a nested carrier conversion needs a distinct checked result. The
live adapter tests substitute malformed branches after checking to
exercise exits from the left arm, right arm and a nested visit.
