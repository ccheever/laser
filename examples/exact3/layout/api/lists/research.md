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
and a 32-way recent cache use the full key on collision, adapting the
mixer and lookup scheme in examples/layout_graph.lsrk. The directory
example's reserve-before-publish rule still applies. The original fixed bucket count caused long searches. The audit revision grows both indexes together. The snapshot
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
the original Rc for the public interface only after K checks every
decoded value. Installation and readback cost time proportional to
the snapshot payload, including the item buffer. These checks do not establish P9 code
size or constant-time append through the integration boundary.

## Children and graph ownership

K uses separate counts for physical chunk references and graph ownership.
A regular clone shares a tail. A writer prefix detaches its partial tail.
Attaching a foreign list copies the occupied chunks before publishing
retains. On replacement the new edge is held before releasing the old one.
A detached chunk on its final graph release keeps a pin until graph finishes
with its child edges. The release cursor works backwards by chunk. A directory shared at the first pop keeps the original links. If its
last reader drops between polls, the graph inherits the remaining pins
as directory work. Otherwise the shared reader keeps the links. An
exclusive directory frees its storage at the last pop. Cloning directory links costs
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
indexes, recent slots and the lane snapshot index. They need no external
hashbrown or libm calls. Layout-unit arithmetic comes from the lead's
vendor copy. No unlanded Exact3 dependency is substituted.

## Prior Linux run

All 90 tests agreed across optimized native, forced ASan/UBSan, Pilot and
Wasm. The direct Wasm call also matched the 307 normalization vectors.
The gate rejected 49 of 49 executable mutations. The unchanged Rust suites
passed through the three-module overlay, with 112 API and 65 grid release
tests and six debug publication tests. Relinking the generator against
this overlay reproduced all six streams byte for byte. The current evidence supersedes these counts.

The [final seven pairs](oracle/final_samples.csv) gave median K 20.52 ms,
Rust 6.80 ms and repeated Rust 7.65 ms. Both primary processes reached
2,656 KiB median high water. The call boundary and host contention matter.
This workload does not measure storage or reclamation throughput.

## macOS revalidation

Rust's shared directory can become exclusive between two one-step polls.
The previous adapter always returned an empty directory. A 33-element list
takes 35 steps when the reader is gone before the first poll and 37 when
it disappears just after that poll. The two extra steps drop physical
pins without releasing any child twice. The oracle now compares 15 such
traces covering one, two and three chunks. In K a nonzero saved count in
the high half of the old allocation hint distinguishes a borrowed tail
from a popped one. The host still constructs a typed vector for the Rust
graph's directory callback. Copying directory links or returning the
typed vector costs linear time even when the charge matches. This limits
what the poll-count comparison says about latency.

A second check distinguishes the initial hold order from the order of
copy-on-write operations. Every first hold comes before any detachment.
Distinct fragment numbers expose reorderings that reference totals miss.
K reserves copies and event space, writes first holds in list order and
then detaches the changed chunks. Cross-arena copies use the same child
numbers, so their holds can be emitted in this first pass too.

The lane snapshot reader now checks directory and chunk bounds before
publication. The interner checks whether the entire header and payload
could ever fit a u32-indexed buffer before asking the caller to grow it.
The largest admissible payload has 4,294,967,092 words. A scalar test
checks both sides of this limit. No allocation that large was attempted.

## Earlier fault seeds

Each of the four implementation files was sampled with kmutate's default
40 edits and seed 1. A copied group used the lead's original definitions
and ran the committed vectors through the native executable. These
samples are separate from the hand-selected three-arm faults in the gate.
The first pass accepted 12 allocator, six space, 11 lane and seven child
edits. A later sample exposed additional gaps after validation changed.
The new cases check exact hole reuse, copy refusal and retry, dropping
shared lanes, malformed snapshot spans, high rectangle words, short
interner loans, token hash tails, edge credit and reader lifetimes.

The original sample showed 154 refusals out of
160, with no timeouts reported by kmutate. A native loop that consumes
the CPU limit also causes the check command to fail. Six equivalent
changes survived, five in store and one in child_list. The
[explanations](mutation-survivors.tsv) also cover two equivalent
space edits from earlier samples. These tests sample the fault space.
They do not prove exhaustive coverage of all operators.

## Pre-audit macOS results

The three-module adapter passed all 112 API release tests, 65 grid
release tests and six debug publication tests. The adapted generator
matched all seven reference streams. The extra checks for reader pins,
lane chunk sharing and the upper rectangle boundary brought the corpus
to 106 tests on each Laser arm and Wasm. The focused mutation gate also
requires actual test failures for 57 independently edited programs.
See [the evidence](evidence.json) and [the report](REPORT.md) for
verification counts and earlier failures.

The [seven paired samples](oracle/macos_samples.csv) include a fresh
Rust control in each pair. The median normalization times were 19.76 ms
for K, 6.06 ms for Rust and 6.62 ms for the control. The primary median
process peaks were 2,416 KiB for K and 2,400 KiB for Rust. K lost six
of seven pairs. Individual Rust times ranged from 3.18 to 13.75 ms.
This shared-host baseline does not separate conversion, ABI or scheduler
cost. Shipping Rust remains the reference.

The lead's earlier ledger failure occurred before the build. To isolate linking
from metadata, I used assignments and production from oracle/groups.py,
prepended the lead's SOURCES, checked the names and built the same
ordered source with verify and build on both widths. The 94-source join
has SHA-256 `04e8ca473423edb59d3a2fd56d4bbfa836bddf55a5d43eb23d65b5e82d6be578`.
This establishes symbol resolution and build compatibility. The separate
Rust integration exercises the lists group against the stock peers.

## Reusing the Cargo target directory

The adapter passes the generated Rust binding to Cargo with `--extern`.
Its path stays constant across builds. A warm run reused the API crate
after the binding changed and grid rustdoc reported E0463. Tracking
the K archive alone missed this change. The adapter now compiles the
binding first and writes both SHA-256 digests into the scratch API
crate root. It restores source timestamps only for byte-identical files.
This keeps the original Cargo test and doctest commands intact.
After the fix, the full check and a warm adapter rerun each passed
the 112 API, 65 grid and six debug tests, completed rustdoc and matched
all seven streams byte for byte.

## Independent audit on 2f0700f0

The prior 106-test replay missed an inline cursor trap and the Rust
adapter emitted the wrong lane Debug string. It also returned the
caller's Rc without decoding K's snapshot. The first two failures
reproduced before the fixes. A subsequent value-correct implementation
failed a pointer equality assertion. See [the response](AUDIT-RESPONSE.md)
for the inputs, changes and checks. The comparison now includes an eighth
stream from the public edge cases and a private handoff probe. It runs
the same generator with one K binding skipped at a time. Early returns
must produce different bytes or fail execution.

The first seed-23 samples accepted seven store, 15 child, 13 lane and
one space edit. I added tests for split links, large unsigned size
arithmetic, short output and event loans, the ninth child chunk, empty
tables, malformed checkpoint and directory spans, same-length truncation
with a shared tail and the pretty formatter. The allocator now exposes
its size predicate for scalar boundary tests. A second child sample
still accepted changing `and` to `or` in the detach credit calculation.
A five-event loan for a second holder now catches the unnecessary pin.
Adding child formatting changed which lines were sampled. The final
sample also covers a zero-length clone into a zero-word loan. The
intermediate run accepted its missing empty check, and the new input
requires success with no allocation.

The [new samples](oracle/kmutate.tsv) cover 55 edits per file. Store
refused 51, space and child_list 54 each, and lanes 55. The six survivors
are equivalent on valid loans. Four alter allocator conditions. One
returns a miss early when a loan contains exactly the interner header
and cannot contain a payload. The last copies unused words into a fresh
chunk. Its first four children overwrite each word before it can be read.
[The reasoning](mutation-survivors.tsv)
also records the auditor's M9 and three earlier equivalent changes.
The samples had no reported timeouts. A refusal can include a trap or
CPU-limit exit. The separate focused gate requires failed tests in the
Laser JSON result for each edit.

The new indexes bound average bucket load. Lane lookups search a
single hash bucket. Equal hashes still share chains and the backing loans keep
their high-water capacity. K releases grown bucket arrays to its internal
allocator when empty. Rust's typed projection map releases entries on
final decrement. The normalization benchmark does not measure these
storage changes. Its elapsed times include conversions and foreign calls.

The [seven new pairs](oracle/audit_samples.csv) at compiler 2f0700f0
gave median elapsed times of 8.43 ms for K, 4.17 ms for Rust and
4.08 ms for the repeated Rust control. K was slower in all seven pairs.
Median process high water was 2,416 KiB for K and 2,400 KiB for Rust.
The older samples came from a shared machine under different loads,
so they cannot establish a change in compiler speed.
