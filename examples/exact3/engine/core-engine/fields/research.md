# Projection fields study

## Video flags

The test harness executes the video test body with a recording call
around the private Rust function compiled verbatim from the pin. It
links the unmodified engine and uses its actual column dependencies.
The three writes read back as 29, 61 and 29. The 128 seeded inputs also
include missing and wrong-typed columns. K owns the flag computation.
Rust still owns the immutable column set and packs six optional Booleans
for the ABI. No point in either computation allocates heap storage.
The K call takes a four-byte word and a Boolean and writes four bytes.
Both timings include the column lookups. The first run used an optimized
Rust driver and debug dependencies. See bench.tsv for raw samples.
The dependency build and shared host limit performance conclusions.

The K video replay ran with the initial offline build's cached dependency
paths while Cargo compiled stock integration tests. Clean verification
rediscovers the artifacts via Cargo JSON. Multiple versions of serde in
the same build require retaining all search paths including proc macros.

## XST development sites

The reader borrows one immutable byte buffer and owns two offset lists.
The K index uses at most two u32 words per entry plus two counts.
Paths share the backing bytes. Duplicate detection scans earlier entries,
so construction is quadratic in the worst case. The Rust tree scales
better. The adapter retains the full bundle and copies out source strings
for the Rust interface. No native pointer is stored in the index.
An unsuccessful fresh index is discarded. A lookup refused for space
does not change the file list. The same offsets, error bytes and lookup
order were checked in all three arms and Wasm. The initial refusal test
picked a single-path input so it failed to exercise exhaustion. Selecting
the multi-path trace fixed it. SHA-256 and UTF-8 use unchanged base 004
digest and text. Only indentation is normalized for the scratch join.
The shared record import facility cannot remove that join for Wasm.
No independent timing comparison for this section.

## Publication

The compact keyed store keeps both memberships on one node. A scan
projects by key in node order. This trades logarithmic tree operations
for linear lookup and movement. Removals use stable insertion sort,
including unknown tables before ranked tables. In the replay Rust
performed the original map operations and sorted real Removal values.
The header and cache checks are K-only. Resolution of a requested
declaration (Site::with_styles and Sites::kind) and section_header
requires the projection and plan owners. The cache stores opaque
handles for success or absence. It cannot resolve a declaration itself.
The Rust integration still uses its map fields directly. These are
partial results. There is no publication timing comparison.
