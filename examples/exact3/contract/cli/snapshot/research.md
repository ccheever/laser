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
