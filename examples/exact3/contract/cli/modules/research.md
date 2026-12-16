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
names count as a cycle, so two sibling fields can reuse a shape. Metadata
lookups scan backward while entries are appended. A stable merge sort
orders keys in the unused cell loan and folds duplicate keys at ordered
reads. The [wide-object measurements](AUDIT-RESPONSE.md) exercise
descending keys. Repeated linear searches across distinct names and
pairwise value deduplication can still be quadratic.
Both scratch storage and rebuilding the projection can be costly.

[Store](store.lsrk), [list](lists.lsrk), [text](texts.lsrk) and
[writer](written.lsrk) helpers implement the needed parts of Rust
collections and formatting. [JSON](json.lsrk) builds module metadata,
orders object keys and compares JSON values on top of base snapshot 007.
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

The 276 reference rows cover 73 type comparisons, 30 written types,
28 schemas, ten schema errors, 110 expansions, twelve event bindings,
two missing scope panics, four invalid declaration target panics
and seven outer name lists. The replay compares
reachable syntax, spans, ordered refusals and generated metadata
independent of allocation IDs. The panic cases check the specific Rust
panic and require malformed status in K. The type comparisons
call the private K helper directly. For 197 other vectors the adapter
reconstructs the Rust types and compares whole files, ordered errors,
record lists, names or text. Every schema vector runs through the text
and typed native paths.

Thirteen private checks cover exhaustion, malformed input, arities,
capacity and retry, word boundaries, scalar limits, schema rows, byte
windows, JSON ordering, directory and comparison boundaries, query
guards, list growth and the actual order published by operation 6. The signed-zero tests exercise direct equality
on nested values. For number limits above i64::MAX, Rust compares
the nearest representable double. The new vectors check min and max on
both sides of two ties, including the last tie before 2^64. The low bit
of the unsigned integer can decide whether a call is legal. The shape
rewrite vectors also test an empty option name in constructed syntax.
The object sorter gets a workspace with exactly enough free words and
then one word less.

For a duplicated platform word with different enum
constraints the first declaration controls membership. Event modules
with the same name resolve to the last declaration.

The native generator checks one million inputs each for JSON
round-tripping, UTF-8 validity and color acceptance. The reference
rejected 219,293 JSON values, 76,943 UTF-8 sequences and 282,128 colors.
The UTF-8 and JSON comparisons share inputs. The text writer also
matched the pinned Rust string debug formatter for all 1,112,064
Unicode scalar values, exercising the vendored lexer table. The base
snapshot does not supply a string debug table.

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
41 targeted K faults include both dispatch and the original empty-string
fault so moving a sampled mutation cannot hide either regression.

[The independent audit response](AUDIT-RESPONSE.md) describes the
additional cases, the six samples per file and the equivalence table.
The native harness tests three skipped calls and substitution of
Rust's written answer both before and after the K call. The test
binding perturbs a single byte on an additional known input to verify
that the K output reaches the caller. The integration run also
observes completed calls inside the installed adapter.

## Compiler audit

The CLI findings in the earlier silent-result scan covered vendored
invariants. The module join contains no such invariant. The only f32
math converts both inputs into locals before operating. The group has
no signed i64 slice or exported arena. The only dynamic eq_at call
became a bounded byte comparison with tests for equal length, mismatched
bytes, empty input and a short window. Both remaining literal probes
check the length first. The harness scans joined declarations for
duplicates and checks the joined source with Laser. Large replay buffers
use a 1 MiB Wasm stack. The pass itself takes its working buffers from
the caller.

## Authoring friction

K cannot put borrowed slices in a record. The traversal helpers pass
the cell and byte loans explicitly. The Lean cutpoint check refused
a counted loop whose upper bound read through a helper from a store
edited inside the loop. Binding the bound once before the loop passed.
The release build approved 1,953 of 2,523 sites. The remaining 570
keep runtime checks. These numbers include selected dependencies.

## Baseline

[Seven pairs](baseline.txt) time 10,000 calls per arm to write a nested
option, list and enum with a newline and Unicode. Ordering alternates.
Both return the same 39 bytes. Median elapsed time was 8.18 ms for
optimized Rust and 25.67 ms for release K including projection and copy
back. The K adapter's output loans occupied 2,176 bytes. The Rust result
string had capacity 76 bytes. These are retained buffer sizes. They omit
input loans and transient allocations and cannot establish peak memory.
Shared-machine variance is high. This small query lost time and space.

The original and adapted contract suites both fail on the pinned tree.
[The integration report](REPORT.md) lists the failing targets and a
sample refusal. Keeping the failing exit status distinguishes a matched
baseline from a clean integration run.
