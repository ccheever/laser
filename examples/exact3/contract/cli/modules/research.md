# Module expansion study

## Ownership and costs

The syntax owner lends a projection for one call. K controls reservation,
growth of each list, lookup, traversal, ordering, rejection and publication.
The host supplies backing storage, retries a short loan and copies results
into the original syntax file. All temporary storage is released together.
This keeps row IDs stable across a rewrite. A grown list leaves its previous
payload in the loan. The adapter has to retain the original expressions
and spans as well as the projected input and output during the call.

The Rust reference uses hash tables, sorted maps and recursive descent.
The K pass keeps ordered row lists, looks up the last occurrence for maps
that replace a key, sorts declaration groups and uses explicit stacks.
A schema walk pushes a separate exit task for each record. Only active
names count as a cycle, so two sibling fields can reuse a shape. Scans
over many distinct names and insertion in sorted order can be quadratic.
Both scratch storage and rebuilding the projection can be costly.

[Store](store.lsrk), [list](lists.lsrk), [text](texts.lsrk) and
[writer](written.lsrk) helpers implement the needed parts of Rust
collections and formatting. [JSON](json.lsrk) builds module metadata,
orders object keys and compares JSON values on top of base snapshot 006.
Comparing encodings for deduplication can split equal signed zeros.
Direct value comparison reuses a stack within each scan. The join uses
the vendored syntax declarations and lexer for spelling, plus only
referenced dependencies from the copies of num, color, kernel style,
SVG parsing and base. No external Rust serializer runs inside the pass.

## Evidence and limits

The private functions are compiled from the unmodified source files
alongside a harness linked to the pinned contract crate. A fresh harvest
must match the committed bytes. The harness extracts the inline declaration
fixture including its sixteen runs, the bounded list input and the dotted
keyword input. It supplies a matching geolocation declaration for the
dotted call. The formatter and its assertions remain in Rust.

The 191 reference answers cover 73 type comparisons, 27 written types,
25 schemas, nine schema errors, 43 expansions, seven event bindings and
seven outer name lists. The replay compares reachable syntax, spans,
ordered refusals and generated metadata independent of allocation IDs.
For 118 of those vectors the native adapter also reconstructs the
original Rust types and compares whole files, ordered errors, record
lists, names or text. The 73 type comparisons use the private K helper
directly. Replacing each of the three ABI calls in turn with a success
code leaves the output sentinel intact and trips a runtime assertion.

Four additional tests exercise private stack exhaustion, malformed input,
sum arities and retry at exact capacity. All 195 passed under native
optimization, sanitizers, Pilot and Wasm. A separate native JSON replay
agreed with serde_json for 1,000,000 seeded inputs, including 219,293
invalid ones. That sample measures JSON handling only.

All seven shape-cycle tests supply 40 inputs, including deep chains
on a 2 MiB thread. The standalone harness compares whole files after
native K expansion and records the Rust compile result, with 20 accepted
and 20 refused. These inputs have no module declarations, so this is
weak evidence for the module pass. Rust owns the downstream cycle and
depth checks. No three-build claim rests on this native-only replay.

An early sample of mutations survived for enum lengths, empty stack
pop, empty JSON text, the tool handler selector and operation dispatch.
New cases cover these points. The empty-file test initially miscounted
the space for a directory and an error list. The correct loan takes
eight header words, 31 payload words and four five-word entries. The
test requires success with 59 words and refusal with 58.

The first UTF-8 fault run printed `195/195 passed` after replacing the
validation check for inequality with a greater-than comparison. An
invalid leading byte sets the high bits of the validator result. A
truncated multibyte sequence can instead return a short prefix. Adding
a lone byte 0xc3 to the malformed input test caught the mutation on
all three arms, leaving `194/195 passed` in the faulty build. The
15 targeted K faults include both dispatch and the original empty-string
fault so that moving a seeded mutation to another line cannot hide
either regression.

The per-file audit ran one sample with seed 1 for each of the 15
implementation files. All were refused. In api.lsrk the mutator changed
a range token. A direct replay of that change exited 2 with
`seed.lsrk: K line 3613: expected exclusive upper bound '..<'`.
That refusal establishes no runtime behavior. The separate targeted
dispatch, width and UTF-8 mutations compiled and failed tests.

## Authoring friction

K cannot put borrowed slices in a record. The traversal helpers pass
the cell and byte loans explicitly. The Lean cutpoint check refused
a counted loop whose upper bound read through a helper from a store
edited inside the loop. Binding the bound once before the loop passed.
The release build approved 1,942 of 2,472 sites. The remaining 530
keep runtime checks. These numbers include selected dependencies.

## Baseline

[Seven pairs](baseline.txt) time 10,000 calls per arm to write a nested
option, list and enum with a newline and Unicode. Ordering alternates.
Both return the same 39 bytes. Median elapsed time was 14.20 ms for
optimized Rust and 26.60 ms for release K including projection and copy
back. The K adapter's output loans occupied 2,176 bytes. The Rust result
string had capacity 76 bytes. These are retained buffer sizes. They omit
input loans and transient allocations and cannot establish peak memory.
Shared-machine variance is high. This small query lost time and space.

The original and adapted contract suites both fail on the pinned tree.
[The integration report](REPORT.md) lists the failing targets and a
sample refusal. Keeping the failing exit status distinguishes a matched
baseline from a clean integration run.
