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
