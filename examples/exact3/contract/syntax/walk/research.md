# Contract syntax traversal study

The first slice used 39 binder observations from the two inline walk
fixtures. The three distinct sizes matched on the optimized, forced-check
and Pilot builds. Lean retained all five checks. The representation
preserves empty range IDs separately from absent names. No allocation
is needed for this query. Rust still selected the binders in this slice.
The baseline protocol is in README.md.

## Walk

The K cursors keep names and slots separate. Repeated spelling cannot
identify a unique AST field. Three-arm replay matched 13 trees, including
the two walk test inputs. Both original Rust suites in the scratch workspace
passed through the walk adapter (167 syntax and one validate). The first
adapter materializes the K result to bridge disjoint Rust references.
The native Rust reference stays lazy.

## Span visitor

The landed tree schema supplies field kinds and list flags for the
visitor. Component and AppDecl visit in a different order from their
storage layouts. Reading the tree schema avoids duplicating the AST.
Rust's empty ExpressionRanges entry synthesizes a span to preserve
the source ID. The K request represents that callback by the pair ID.
The map log drives sorting, collision removal and rekeying after the
visitor returns. The visitor is an external effect. The Rust adapter
is responsible for translating the occurrence field and applying the K
result back to the existing public objects. A thrown visitor or trap
does not publish the staging buffers.

Six differential span projections matched 158 requests on all three
builds. The same 158 locations and 309 walk queries passed through
Node's WebAssembly runtime. The Rust integrated run with both files
overlaid passed all 168 tests. The external wire conversion cannot read
the private expression handle, so those vectors use zero there. K-only
commit tests include nonzero occurrences, and the integrated Rust
conversion preserves that private field.

## Interface and ownership findings

The tree representation already covered every type needed here. There
was no call to exact-motion and no external Rust dependency to vendor.
A row for each occurrence plus an explicit stack lets K traverse without
recursion. A binding can reference one name, a slice of names or an
additional index. A cursor holds both ends of a fixed window and so can
alternate next and next_back. The distinction between an immutable
padding slot and an empty mutable list is observable. The fixed mutable
window has only actual lists.

An ordinary K function cannot carry a Rust iterator's borrowed reference
type or store a Rust closure. Keeping references in the wire converter
and lending row and slot IDs made it possible to give K the selection
and ordering logic. The cost is clearest in Rust's open VisitSpans
trait. For types outside the schema K can request a particular child
or comparison and continue with the reply, but the caller has to execute
the implementation. The order buffer for generic maps stores one index
per original key. Ordered edits are linear. Reversing all keys can make
the in-place insertion sort quadratic. All storage costs discussed here
assume checked disjoint occurrence trees and u32-sized shared tables.
Shared mutable subtrees, malformed graphs and arbitrary callback panics
are outside the checked document protocol.

There are two distinct tests of composition. The full K join checks
declarations, references, Lean, native code and Wasm with lex, tree and
members. The smaller module carries identical walk sources into the
differential and adapter tests. Only traversal and span handling are
replaced here. Parser, document construction in the Rust tests and all
other groups remain Rust in the adapter runs. These results establish
no whole-crate K pipeline.

## Time and memory

Run `./check.sh bench` for the [raw pairs](oracle/bench.txt). The
workload is the 11-node view in the first walk test, with optimized
Rust and optimized native K folding node line numbers in preorder.
The following figures are paired differences per traversal on the
shared host, measured with compiler 9d7587d8. The last column is the observed range over nine pairs.

| Later column minus earlier column | Median extra ns | Range in ns |
| --- | ---: | ---: |
| Prepacked K minus Rust | 700 | 542 to 1,412 |
| Projected K minus Rust | 7,346 | 4,050 to 13,296 |
| Rust control minus Rust | 4 | -83 to 149 |

Both K paths lost all nine pairs. The prepacked path includes the ABI,
ID output and a lookup of each folded line. The projected path also
constructs the wire representation and returns Rust loans. Rust
streams results. The difference between the two experiments includes
allocation, conversion and result handling. The samples cannot isolate
compiler cost or establish a production timing bound.

The K stack and output use 128 bytes together, with 1,251 bytes of
packed input, excluding the fold's line lookup. Rust's iterator header
uses 24 bytes. A separate build counted additional peak live heap bytes
using requested allocation sizes on a single thread. Rust used 64,
prepacked K used zero and the projected path used 3,648. Using one output word per preorder ID
reduced that last measurement from 5,204 bytes. These figures
exclude preexisting input, allocator bookkeeping and native stack
frames. Shipping Rust remains in place.

## Differential coverage and misses

The two inline walk cases remain in the Rust suite. Their source strings
also seed the frozen vectors. The driver links Cargo's unmodified release
artifact, regenerates the answers and compares the files before replay.
The committed cases contain 39 observations of binding emptiness, 13
walk trees and six span projections. The three-arm check also exercises
private state, capacity failures, exact fits, discarded edits and retry.
The named fault checks compile the same replay as a checked native
library, require the original to pass and require each changed executable
to return failure. A compile error alone cannot satisfy that gate.

The first sweep missed a comparison of source IDs in increasing order.
A direct check of both directions now distinguishes the fault. The
first binding loop also had an unreachable final return. On exhaustion
it now breaks and takes that return. Each additional sweep runs
`kmutate` against a source file and the committed replay. The supplementary
sweeps sample possible faults and are separate from the named gates.

For broader native coverage, the crate's lexer-boundary recorder harvests
the syntax suite in a disposable copy. The driver calls the stock partial
parser with each captured source and source ID. Origin line and column are
capture metadata. The comparison includes diagnostic locations on failed
inputs and processes every available partial file. It checks node and
expression preorder by reference identity and span callback coordinates
in order. This larger corpus exercises views, derived and state expressions,
functions, launch steps, tests and VNext data. It runs on native K only.
A separate seeded comparison of binding membership uses one million
UTF-8 queries. Invalid bytes cannot enter the Rust str interface.

The supplemental adapter client compares the same observable results
with the stock library. Temporary wrappers then return early for one
K entry at a time. Both changed output and a failed client count as
detection. The unmodified suites run with these faults disabled.

## Results on the integration pin

The run recorded in [evidence.json](evidence.json) used compiler
9d7587d8 and rustc 1.100.1. It ran from a `git archive` of the branch
and wrote nothing into that tree. Lean approved 174 of 433 sites in the
standalone module and 1,539 of 2,606 in the lex, tree, members and walk
join. Both modules built for native64 and wasm32. 31 three-arm tests
passed. The native corpus compared 13,142 distinct inputs from 159,284
boundary calls, including 13,086 available trees, 21,625 nodes, 190,486
expressions and 315,517 span visits. The 31 named faults were rejected.

The [mutation sweeps](oracle/mutations.tsv) seeded every fault `kmutate`
proposes in each implementation file. binds.lsrk refused 69 of 69,
walk.lsrk 715 of 723 and spans.lsrk 414 of 416. All ten survivors are
listed with the reason each changed program equals the original in
[mutation-survivors.tsv](mutation-survivors.tsv). Eight write cursor
fields that their mode never reads, or a value overwritten before use.
Two widen a type filter across values that the frozen schema never
contains. The earlier sweep's survivors in the span comparison
(`-1` to `-2`, `1` to `2`) are now refused by a test that pins the
exact -1, 0 or 1. The five-second trial limit treats a nonterminating
mutation as a failure. The limit applies only to mutation trials.

The integrated run passed all 167 syntax tests and the dependent
contract-validate regression. Early returns at all 13 K entry points
used by the adapter were detected. Ten changed the output and three
caused the client to exit on an invalid result. The first instrumented
build had failed with Rust E0463. Using the crate's expected rlib
filename fixed downstream lookup.

## Pre-audit checks

The public Fixed variant accepts arbitrary byte endpoints. In Rust the
forward path indexes before incrementing. The reverse path decrements
before indexing. The original adapter incremented front even when it
was about to panic. The K fixed-window operation now tests exhaustion
first, returns the invalid index as a refusal and reproduces both
cursor states. The probe compares the original panic messages in
separate processes. K replay tests the cursor after refusal.

The wire conversion also checks start and exclusive end before adding
a row, range, string, edge list or payload. The endpoint vectors cover
zero, exactly u32::MAX, crossing that limit, a start above it and
machine-word overflow. Actual allocations remain bounded by the
machine and the checked-document representation.

The [entry probe results](oracle/reach.txt) cover all 34 production K
functions. The control passed. For each changed function the same
native replay failed on an inserted checked access beyond the end of
a slice. This establishes that each entry ran. The Rust comparisons
and individual mutations give separate evidence about results.
