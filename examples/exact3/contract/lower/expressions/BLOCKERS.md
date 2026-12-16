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

The first release build of the expanded consumer reported
`cl_expr_typed (function 2) failed Lean cutpoint check, cl_expr_lookup (function 7) failed Lean cutpoint check`.
Both used a local FixedArray for the file header alongside a traversal.
Moving the fixed storage into cl_expr_lease and cl_expr_checked kept
the loops, bounds and calls intact. A single function with fixed local
headers and a variable-length walk would avoid these extra helpers.

## Remaining production dependency

**contract/lower/src/expr.rs** is partial at rung 2. The published
interfaces cover storage and operations on projected inputs. None
supplies a live checked lowering job for a general expression.

* Lines 145–440 still dispatch open syntax and obtain active builder
  slots, property expansions, write-id sites, and checked services for
  text, paths and origin. The function document is the authored fns
  list. The expanded and rewritten bodies are still Rust loans.
* Lines 503–749 still borrow the file-function expansion, checked
  parameter and result types, lexical parent and open writer. K now
  emits unary, field, call, template, local, derive and status fragments,
  patches jumps and interns bodies in the projected code pool.
  The general visitor still selects instructions and places labels while
  lowering children. The builder stores live in Rust between calls.
  K assigns local slots and resolves ordinary names from raw frames.
  A persistent checked environment would avoid projecting all frames
  anew for every identifier.
* The direct ternary inference at 841–855 still needs the producer at
  contract/types/src/lib.rs:1017. The shared recorder consumes results
  and marks failed open visits. It cannot infer a condition, unify two
  branches or check an ascription from syntax. The scratch producer
  exposes recursion events without expression-address keys.
* The wider visitor through line 1196 overlaps K operations. The
  ranges describe integration points and cannot be added as missing
  line counts. The complete request is under For the lead in NOTES.md.

Run `./check.sh replay` for the checked scope reproducer and service
tests. The live comparison also repeats one nested function body and
exercises errors on the left, right and nested ternary exits.


The open and closed body projections rebuild the code index on each
admission. N distinct ten-byte bodies require reading 5*N*(N-1) old
bytes in total. See the measurements in research.md. Pass persistent
Plan code, span and link arenas from the builder owner to avoid this.
The projected input planes have u32 lengths. Growth now uses a final
partial doubling up to u32::MAX, tested by compile-time assertions.
Projections beyond that ABI still fail. No >4 GiB projection or
multi-billion-element source was attempted. These limits are separate
from the checked field, argument, local and collection operand widths.
