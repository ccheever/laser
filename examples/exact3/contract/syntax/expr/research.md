# Parser group findings

## Lookahead

The private Rust observations wrapper borrows unchanged parser methods
in a scratch copy. A second link checks token counts against the stock
release library. The 75 cases include arrows harvested from the Rust
tests, boundaries and deterministic pseudo-random token sequences. All
55 distinct streams passed three-arm replay. Forcing arrow detection
off failed 18 tests. The other predicates still need fault injection.

The first paired run is in oracle/arrow-baseline.txt. For 200,000 calls
the median Rust time was 5.09 ms and K took 35.26 ms. The Rust token
array used 704 bytes excluding strings, the K words and text used 494
bytes excluding vector overhead. Both loops reuse the stream without
allocating. K includes the native boundary on each call. The samples
are noisy and do not support substitution on speed. Use the same
workload after assembly. Shared records require the fixed join because
CsParser contains booleans. No direct exact-motion calls occur here.

## Patterns

The pattern builder uses the landed tree schema to check row fields
and edge lists. Pending items share a caller-supplied stack. An arm
records its own token for the duplicate diagnostic. Name validation
delegates to cursor, except that fields accept reserved words.
The native and Wasm build through enums.lsrk certified 2134 of 3561
sites. The builders still need runtime replay through the driver.
