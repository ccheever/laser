# Snapshot port study

## Admission

The immutable table addresses the pinned style mask bit and prop wire ID.
The 326 props occupy 332 possible indices. Keeping gaps explicit avoids
treating declaration order as a wire ID. The unmodified Rust oracle enumerates
both ALL arrays and calls the two real lookups. K also refuses unused IDs,
one past each table and u32::MAX. See evidence.json for the mutation sample.

The nine alternating pairs in bench.tsv traverse both warmed columns 2,000
times per arm. Each result was 224,000 admissions. Median elapsed times
were about 1.26 ms for K and 11.45 ms for shipping Rust. The Rust global
allocator saw zero additional bytes per measured loop. K uses read-only
tables with no allocation calls. This excludes Rust initialization and
retained hash table capacity. The result compares direct indexing with
hash lookup and includes the generated K call boundary. It gives no
estimate of integrated compile speed or of a tuned Rust array lookup.

## Branches and loops

tree.lsrk reduces structural events with an arena of private frames.
Both counts saturate at two. A literal empty list still doubles a nonempty
paragraph, while its link contribution vanishes. The independent oracle
compiles the original private count, own_run and links functions verbatim
and uses the crate's parser on examples from tests.rs and boundary cases.
The generated differential joins seeded forests. It does not check the
parser or component expansion. The adapter still traverses syntax and
allocates the event buffer. A first sweep exposed an untested invalid tag
followed by a close. The replay now includes it. Two surviving rewrites
preserve the result for all tags, as recorded in mutation-survivors.tsv.

## Activity envelopes

K walks typed JSON loans and measures the escaped strings, punctuation
and maximum encoder width. The common base 007 decimal writer supplies
the shortest JSON spelling. Relative to that spelling, Swift needs an
extra exponent digit at exponents -6 through -9. Above 2^53 until 1e16,
Swift switches to scientific notation while JSON still writes sixteen
integer digits and .0. At the other cutoff Swift is shorter. These cases
allow a smaller implementation than repeating Rust's significant-digit
scan. K also charges the original integer spelling when longer. One
million seeded typed values and the shared envelope and number fixtures
agree. The adapter owns the typed projection, including Number::as_f64,
and formats the final budget refusal from the negative K charge. A single
loan cannot express a projection larger than u32::MAX bytes.

## Entry, inline and refresh

The component closure charges no work outside the dense ID scratch
and repeatedly scans the use edges. My original unbounded loop hung
under a fault that prevented convergence. I stopped that sample without
counting it and bounded scans by the number of names. Each productive
pass adds at least one name. Two redundant-scan mutations have the same
answer and the ledger records why.

Inline tests exercise the kernel enum and replay the Rust match body on
constructed node properties. They check the dimensions, descent decisions,
counter edits and refusal predicate separately. Actual bake and stack
execution remain integration dependencies. Refresh vectors drive the
public Rust check with a compiled widget and a controlled data seam.
The token discard, unknown source, unavailable and failed replies differ.
K owns the reply policy and message writer. Rust still computes nested
mismatch details and builds the combined source plan.

## Local images, placement and canonical schema

The image reader replaces expression recursion with a count of pending
alternatives and a separate count of literal or interpolated template
parts. It treats an empty symbol differently from an empty app path.
Paths reject a complete parent component, including one at the end.
The 89 fixed vectors and a million generated expressions cover literal
and dynamic paths, templates, schemes, directories and ternaries. The
adapter still walks Expr to lend the event stream.

Placement vectors use the private Rust body and plans compiled from
activity_tests.rs. They include an arm-bound root, a ninth root, a fresh
pool and duplicated names. K stages eight roots, scans the original pool
for the first matching name and assigns new IDs in placement order.
The host applies these IDs to the real plan. To exercise exhaustion
without a huge allocation, the inner writer takes the pool's exclusive
ID limit. The installed entry uses the reserved all-ones value.

The schema and declaration writers use the same ordered plan rows as
the agent group. They assume an already validated Plan with valid UTF-8
strings and field indices. They are not decoders of untrusted plan files.
The schema uses the agent group's JSON value store, stable canonical
sort and SHA-256 helper on base 007. The $schema key belongs to the outer
object, required fields remain in declaration order and properties
sort by key. A digest changes on a field reorder but agrees after a
paint change. The schema check compares exact bytes and all 64 hex
digits across 12 plans. The integrated adapter still materializes a
Rust Value for existing clients.

The separate declaration writer emits the whole TypeScript file,
including the shape twice and the final newline. It checks 14 outputs
against the original Rust type printer and formatting expression.
For the two Caltrain entries it also runs the public write_entries
and compares the actual files. Nested options, lists, enum names,
primitive types and escaped field names share one traversal. On the
first cycle test the stack filled before the cycle guard. Giving the
test one more frame isolated that rejection. Two boundary cases exposed
by mutation use an empty string table and an out-of-range name whose
adjacent words could otherwise look like valid byte offsets.

## State, dependencies and evidence limits

The group owns an ordered entry suffix and diagnostic suffix in K.
An ordinary failed compilation keeps diagnostics and rolls back staged
entries. A cancel drops both suffixes. Repeated keys replace the prior
row, and build selection controls which admission is retained. The
refresh machine requests inspection, token discard, refresh release
and bake in order, stopping on the first refusal. Six private tests
exercise these transitions, out-of-order completions, short arenas
and stale prefixes. They use provided IDs, lexical ranks, statuses
and completions in place of the missing driver and manifest producers.
No end-to-end equivalence is claimed for these two state machines.

The shared CLI base vendor supplies UTF-8, numeric display, quoting,
canonical JSON primitives, hex and SHA. The schema and TypeScript paths
stage agent/values.lsrk unchanged. The plan projection comes from
agent/oracle/adapter/transport.rs. No new general dependency schema
was forked. Local projections for node events, image alternatives,
component edges, JSON values, placement rows and data replies are
listed per file in NOTES.md. The Rust code still performs the conversions
and owns their allocations. These paths have no integrated allocation
or throughput comparison. A single u32-indexed loan also cannot represent
an arbitrarily large Rust allocation. No shipping replacement is proposed.

The 11 implementation modules have 229 of 422 sites approved in their
own Lean verification reports. The remaining 193 checks stay active.
Release build counts also include imports and should not be added to
these numbers. There are 1,210 recorded Rust rows, 271 predicates per
build including private and malformed cases, and three million seeded
native comparisons. These counts measure different things. The generated
sweeps do not run on Pilot or Wasm. The fixed replays do. The mutation
sample covers at most 40 faults per module and is not exhaustive.
