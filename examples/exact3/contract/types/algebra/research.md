# Type algebra in K

**Type:** Research
**Status:** Draft
**Date:** 2026-12-15

## Design and measurement plan

Keep the private K logic free of Rust lifetimes. Lend a compact projection
of types and syntax, and use explicit requests when inference needs a
different owner. Validate against the original Rust module bodies and
check the unmodified tests through generated native bindings. Compare
deep and shallow checks in rotating triples of optimized Rust, its
repeat and the K adapter. Include projection and diagnostic rendering.
Measure allocation calls and requested bytes in a separate run. Preserve
all 21 timed triples and paired bootstrap intervals. Measure the enclosing
checker as well as its individual queries.

The lane forbids reviewers. Astra 6.3, Fable and Neon remain open.
No syntax change proposed before testing the fixed-width interface.

## Resolution and depth

The first two replacements passed 233 comparisons in 41 tests per arm,
including Wasm. The original 78 type tests and two analyzer tests pass
against both replacements together. K uses a field cursor and one parent
per shape. A back edge returns a refusal before publishing depths. The
Rust interface supplies rows for the existing stores and materializes
the measured table. Replacing the two BTreeMap projections with direct
shape indices is a candidate for the integrated performance pass.
The current check covers the depth guard at 64 and 65. The initial
mutation audit exposed unexercised exact-fit writes and two diagnostic
placeholders. No timing conclusion until the group benchmark.

## List bounds

The K proof traverses the expression rows with a parent and cursor.
Only requested inference calls run in the adapter. The scalar classifier
uses IEEE bits, accepting negative zero and rejecting a missing fraction
bit, infinity and NaN before conversion. The first fixture failed with
`syntax-legacy-shape`. Rewriting the declaration in the pinned parser's
`type S = { x: number }` grammar fixed the harvest. The first benchmark
linked a source path under the wrong directory and failed with
`couldn't find file`. The runner now passes an absolute scratch path
to rustc. The first audit also accepted an invalid mode in the action
query and missed boundaries on malformed wrapper tags, short slices,
option position and overflow. Explicit transport tests cover those.

[Raw samples](oracle/bench-length.txt) include 21 rotating triples
after three warmups. Shipping Rust is the equivalent comparator and
runs twice. The paired median change uses a 95% percentile interval
from 10,000 bootstrap resamples. A separate allocator run counts calls
and requested bytes, excluding stack, RSS and releases.

| Workload | Rust repeat | Adapted change | 95% interval | Calls and bytes, Rust to adapted |
|---|---:|---:|---:|---|
| Four nested types | −0.04% | +1032.27% | +913.66% to +1097.21% | 0 / 0 to 42 / 5,172 |
| Checker, 32 slots and 16 actions | −0.23% | +8.01% | +6.61% to +9.05% | 1,732 / 166,300 to 2,083 / 187,368 |

Both comparisons regress. The checker measures the three algebra
replacements together in the original surrounding driver. It exercises
declarations and action types but does not stress nested concatenation.
Serializing a tree repeatedly dominates short depth queries. The
integrated pass should compare direct type indices and reuse of storage
with the same oracle and refusal cases. The explicit frame form
supports deep input, at the cost of separate storage for positions
and results. No syntax change is necessary for these cases. Retain Rust.

## Closed types and identifiers

The tree tape keeps an explicit end for each open value, including
empty enums and actions. K merges the two streams and publishes only
a complete result. Unknown and wildcard branches advance over one
subtree, leaving siblings in place. Replaying the structural answer
compares the numeric tags, carriers, arities and text contents even
when equal names came from different offsets. The first spelling
of the result cursor, `out`, failed with LSR0002. `written` works.
A four-word mark key follows the pinned Span coordinate equality.
The mark store borrows a mutex from the driver. K controls the used
prefix, insertion, deduplication and membership. Queries scan the
prefix linearly. A persistent index may matter for large checkers.

The Unicode escape table is local. The shared base text snapshot
handles validation and scalar decoding. It lacks the str debug
escape classifier. The check reconstructs the change points for all
1,112,064 scalars using the pinned Rust formatter. Rust keeps no
formatter in the adapter. The tests include grapheme extenders,
private scalars and escaped punctuation. The original 78 type and two
analyzer tests passed with the four replacements. Repeated builds
copy a substantial amount of text at the boundary. The first baseline
predates this section, so its timings cannot establish ID performance.

## Tagged declarations

A bounded path stack records the next field and active position.
Cycle diagnostics start at the first active occurrence and carry
the final field span. Extracting the path renderer and binding the
first row before the loop resolved `failed Lean cutpoint check` on
ct_ag_cycles. A literal backslash-n in a directed mutation joined two
records and produced `too many values to unpack` in the first local
test. The repaired full check rejects 42 mutations in total.
The 1,142 vectors include the original mixed cycle through string,
action and Row. All 197 tests pass per arm. The layout adapter still
serializes names and displays for offset-only reads. Retaining an
index in the final driver could avoid those copies. Timing parity
remains open. The 78 type tests and two analyzer tests pass.

## Finite strings

The checker asks for a declaration compatibility test before descending
into an unbounded value. K then selects a child and its expected type,
requests scoped inference for a let or match and decides whether a
missing member must be refused or deferred. The adapter carries Rust
scope loans and executes the selected calls. K reuses cs_suggestion
from the vendored syntax source, including the ambiguous-edit case.
Adding it to just the combined graph avoids a second spelling provider
in the independent lead build. The local replay passed 1,278 vectors
and all ten additional directed changes. The compiler changed during
the full check. Retain the earlier evidence only for its original
inputs and rerun the entire group at the new pin.

## Lists and callbacks

K chooses which arguments need inference, whether a bound survives
addition or multiplication and when a callback can use an action.
A request advances after the checker supplies a result. Field reads
and count reads have separate mark prefixes. When insertion would
conflict, neither prefix advances. The checker still owns its mutex,
inference stack and the syntax tree. Returned indices borrow that
tree. A diagnostic too big for the initial loan requests a retry.
Private protocol tests probe invalid loans, exact limits, cursor
transitions, reads of the opposite kind and post-refusal state.

The first combined mutation run stopped at `finite_member`. Its
selector was a prefix of the longer list result literal. An explicit
newline now selects the one intended site. The independent seeded
pass exposed missing cases for enabling range maxima, a malformed
graph root, the last match child, a second option child, a non-list
reply and a bad member extent. Added independent tests for these
conditions. The graph probe previously violated two conditions at
once and still failed when the first check was removed.

The new generated run passed a million paired roster conversions,
roster membership queries and type displays. Input families include
nested type names, unrecognized and malformed spellings, long names,
empty values, delimiter characters, all byte values as Unicode
scalars, random scalars and controls. Only the projection has access
to the reference. These queries take valid Rust strings. Debug escape
classification is additionally regenerated for every Unicode scalar.

## Seven-module baseline

[Raw triples and allocation counts](oracle/bench-final.txt) use the
same rotating order and 21 paired samples as the first comparison.
`list-and-roster` concatenates bounded lists with an unknown element,
probes flattening and roster compatibility and displays the result.
The four item types are number, a Unicode enum, a list of Entry
and an optional Geometry. Both section workloads use 65,536 requests.
The check_all workload checks 32 state slots and 16 actions per file,
64 files per sample. The control repeats the optimized original crate,
which is also the shipping implementation.

| Workload | Median change | Paired 95% interval | Allocation calls, Rust → adapted | Requested bytes, Rust → adapted |
|---|---:|---:|---:|---:|
| Four list and roster calls | +333.72% | +329.09 to +337.35% | 29 → 115 | 637 → 4,599 |
| Four depth and bound calls | +1,091.32% | +1,085.49 to +1,097.16% | 0 → 42 | 0 → 5,172 |
| One checker run | +18.38% | +16.62 to +25.20% | 1,732 → 2,469 | 166,300 → 196,976 |

Intervals are percentile bootstrap estimates of the median paired
percentage change. Allocation counts come from a separate trace.
They exclude K stack space. Requested bytes do not measure peak
residency. The checker control interval reached +118.51% under
concurrent load. Its estimate is especially weak. All three runs
leave Rust in place. Both the depth projection and materialization
of list types allocate. Reuse an immutable type arena across queries
in the driver and profile the resulting full checker before inferring
the cost of the algorithm or proposing changes to the language.

The full seven-module rerun on 2f0700f0 passed 1,609 vectors in
282 tests per arm and in Node Wasm. It rejected all 68 directed
mutations and detected each skipped binding. Native Lean approved
897 sites and retained 648. Wasm with the test code approved 2,925
and retained 764. All 78 type tests and two analyzer tests passed.
See [evidence](evidence.json). The original and replacement test
names and outcomes are compared on the host. The separate replay of
the split Rust harvester reproduced the committed vectors exactly.

The [independent mutation rerun](oracle/mutation-audit.tsv) split nine
implementation files across three local runs with the same seed and
40-fault cap. The first worker stopped after list_maximum to avoid
duplicating the other two runs. The merged trial logs cover 342 faults.
335 were refused, three changes to the escape search exceeded the
eight-second execution budget and four are equivalent. The survivor
set exactly matches mutation-survivors.tsv.
