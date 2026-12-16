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
