# Layout lists experiment

## Constraint normalization

The workload is 512 sweeps of the captured and seeded spaces, with one warmup
of equal length per process. Report elapsed ns including the fixed-width input
and output conversions and full comparison against Rust, and process high-water
RSS in KiB. Alternate order over seven pairs and repeat Rust for noise.
Use median elapsed time descriptively. This measures a foreign call on the K
side. There is no performance adoption claim. Both use the same release inputs
and stack scratch. The host owns the input file, clock and verification.

The record has optional and nested fields. Native record imports at dc92ac9b
cannot carry it. The fixed join lets core share hint accessors and the vendored
unit arithmetic. Rust puts optional payloads behind tags. K zeroes inactive
payloads in the stored representation so equality and hashing agree.

The first 307 cases include 51 distinct inputs from 706 calls in 112
release tests and 256 generated cases. Native, forced checks, Pilot and
Wasm agreed. Six executable normalization mutants failed. The first
[raw samples](oracle/samples.csv) show median K 15.00 ms against 4.78 ms
Rust, with 2628 KiB median high water for both processes. This includes
conversion and call overhead, and work on the shared machine was noisy.

## Interner

For each domain a K allocator reuses sorted holes. Two linked indexes
and a 64-way recent cache use the full key on collision, adapting the
mixer and lookup scheme in examples/layout_graph.lsrk. The directory
example's reserve-before-publish rule still applies. The fixed bucket
count trades expected lookup cost at scale for simplicity. The snapshot
002 map does not manage dual indexes, owned keys or refcounts. Break
tokens cost eight bytes per byte here. The stable Rust typed view of an
interned value is materialized on demand for reference-returning methods.

The stock release suite and grid passed on the space overlay (112 and
65). An early run accepted the ID exhaustion mutant (7/7 tests still
passed). A wrapped sentinel looked like a refusal. Added checks on the
unpublished allocator frontier and ID sequence too.

## Lane storage

K owns the 64-item chunks and their reference counts. A list clone shares
chunks, a no-op set takes no space, and truncation detaches a partial
tail. The first 285-operation trace and two private tests passed all
three Laser arms. The optional table keeps generation in the key. K
copies the full payload, including track vectors, checkpoints and item
storage, to avoid borrowed data across calls. A Rust projection keeps
the original Rc for the public interface. This makes installation
linear in the snapshot size. These checks do not establish P9 code
size or constant-time append through the integration boundary.

## Children and graph ownership

K uses separate counts for physical chunk references and graph ownership.
A regular clone shares a tail. A writer prefix detaches its partial tail.
Attaching a foreign list copies the occupied chunks before publishing
retains. On replacement the new edge is held before releasing the old one.
A detached chunk on its final graph release keeps a pin until graph finishes
with its child edges. The release cursor works backwards by chunk. The K
directory is private to the cursor and can be freed at the last pop. Rust
receives an empty directory at that point. Cloning directory links costs
linear time in the number of chunks. Inline storage still needs a directory
and the host materializes typed slices. Small-list allocation parity and
end-to-end grid performance remain unmeasured.

The observer recorded 66,512 construction, append and replacement inputs.
The hash replay regroups the 27,222 distinct values in sorted batches of
up to 65, so it checks their values and ordering within each batch. It
does not reproduce the original call sequence. Fourteen separate lifetime
traces compare list digests, sharing masks, equality, queue steps and final
fragment counts across two arenas. The integrated suites exercise original
call order. The 42 interner rows and 285 lane operations are generated
stateful cases. Test instrumentation is in a scratch copy. A second build
links the vector writer to untouched Rust for every expected answer.

## Checks and missed defects

The compiler's two-target Lean check covers the fixed join with core,
unit, this group and its call adapters. The separate lead build also joined
the groups present at merge 2e152b5a and returned 1,236 of 2,222 sites
approved, 986 residual on each target. Residual checks remain active.
The tests export the same zero-argument entry points to Wasm with a 1 MiB
stack. Mutations use focused test subsets with their transitive callees.
Each corresponding control must pass and the edited K must yield failing
tests. A compilation failure is insufficient.

The first 45-seed run accepted two changes. A second writer check caught
the wrong arena on a chunked append. Lack of room for a copy hid an invalid
lane span. An inline writer and an exclusive lane tail isolate each guard.
A review also found that the adapter could remember a weak arena on a
no-op edit. It now projects the K writer tag and leaves empty prefixes
unbound. The lane and child stores use owner-relative handles. Callers must
preserve the correct buffer, handle provenance and pin lifetime.

The K helpers local to this group are the variable-size free list in
store.lsrk, chunk copy and cancellation, hash mixing, the two interner
indexes, recent slots and the lane snapshot list. They need no external
hashbrown or libm calls. Layout-unit arithmetic comes from the lead's
vendor copy. No unlanded Exact3 dependency is substituted.

## Final run

All 90 tests agreed across optimized native, forced ASan/UBSan, Pilot and
Wasm. The direct Wasm call also matched the 307 normalization vectors.
The gate rejected 49 of 49 executable mutations. The unchanged Rust suites
passed through the three-module overlay, with 112 API and 65 grid release
tests and six debug publication tests. Relinking the generator against
this overlay reproduced all six streams byte for byte. See [evidence.json](evidence.json)
for both pins, commands, counts and stream digests and [REPORT.md](REPORT.md)
for earlier failing output.

The [final seven pairs](oracle/final_samples.csv) gave median K 20.52 ms,
Rust 6.80 ms and repeated Rust 7.65 ms. Both primary processes reached
2,656 KiB median high water. The call boundary and host contention matter.
This workload does not measure storage or reclamation throughput.
