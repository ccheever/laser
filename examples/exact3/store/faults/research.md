# Crash explorer port observations

## State and scope

sf_step and sf_driver own inventory, byte extents, call and edit numbers,
fault consumption, durable snapshots and both trace points of a flush.
A cloned Rust handle retains the same append-only command stream. Every
query rebuilds the K state, so repeated small accesses can be expensive.
Unpublished scratch dies with the call. The reference error message for a
duplicate file number and opaque OS error payloads are decoded at the Rust
boundary. State search, including resolve, corruption and the debug
history count, runs inside K. sf_paths uses explicit swaps, a bounded
stack, mixed-radix enumeration, deterministic anchor paths and the same
sample order as Rust. Only the first path to each ordered image survives.

For native cuts, folder entries and data have separate pending lists. K
retains inode assignments, lost directory updates, former owners, partial
writes, projected names and cumulative mask and sampling counts. The
adapter transports raw Unix paths. Windows path prefixes and separator
semantics have not been tested. Callbacks receive
materialized snapshots. The entry order and contents are checked at the
output boundary. K keeps each distinct version's bytes and path until
the call ends. A large image stream can use more memory than Rust's
reference counting. The biggest native-cut answer was 7,402,943 bytes.
No peak RSS measurement was taken.

The initial adapter retained visitor orchestration in Rust. The current
request machine replaces that visitor. See the audit section below.
Prefix harvesting
includes edits proposed by refused and stale steps to test the pure include
operation. It does not assert that those steps were accepted.

The disk embeds the small inventory, request and refusal surface needed
from exact-store-files. Both UTF-8 wrappers use base snapshot 002. No numbered store-files
snapshot was available. The per-file join remains
needed on dc92ac9b. Public flat integer records do not cover the private
records containing booleans or calls that take record arenas. The new
workaround notes confirmed the use of zero-budget arenas, byte literals
for eq_at, explicit stacks and separate edit declarations. A scan of the
joins found no duplicate declarations or missing sf calls.

## Differential and integration results

The initial 32 mask widths and 64 scripts passed. Extending the set with
all 64 length-eight seeds used by the hourly search gave 160 three-way
and 160 Wasm checks. The mask build approved 11/23 Lean sites. The Wasm
test build approved 514/549. Disk-only Lean approved 161/343 with 182
runtime checks. The earlier native join approved 435/777 with 342 residual.

The 11 debug disk cases yielded 370 observable prefixes or queries. Native
comparison matched all 370, including attempted histories, every answer
byte, order and refusal class. Pilot replayed 311 of 312 distinct vectors.
The 2,387,481-byte result exceeded the fixed array bound. Six shorter
witnesses catch the five disk mutations. All three private trace tests passed. They cover call order, short output
and two occurrences of the same row prefix. They also rejected two changes
to the flush and trace boundaries.

Before the Unix path extension the original cases and a supplement produced seven
image streams. All matched natively. Six fit the three-way harness. The
33-write input produced the oversized stream. A command parameter written
as edit samples,masked changed only samples in the caller. The answer bytes
matched but the comparison reported [2, 3] against [2, 11]. Repeating edit
and the type fixed the masked count. An initial mutation deleting the owner
copy survived because the owner ended inside already durable data. A
128-byte owner extending beyond the 18-byte file now exposes that mutation.

The observer accepted all 30 explorer tests, including the longer search.
All 175 distinct comparisons passed across optimized native, sanitizers and
Pilot. They comprise 79 sequences of ordered row prefixes, 78 reports and
18 findings. Four mutations cover key lengths, coverage totals, replay
fields and rule text. The first adapter passed 41 faults tests
and 42 reader tests. One longer faults case and two longer reader cases
were ignored in that run. The longer script's
visitor calls are not replayed end to end in that adapter.

## Build failures and corrections

The root workspace could not resolve the unrelated ibex-bc package offline.
The local scratch workspace retains the release profile and packages in
the tested dependency closure. Rust builds and tests run offline and
locked. The first native link reported `clang: error: invalid linker name
in argument '-fuse-ld=lld'`. The linker bundled with rustc resolved this.
The Wasm link initially reported `posix_spawn failed: No such file or
directory`. The harness gives the installed linker the versioned name
Clang expects. The full freestanding build lacks LaserArena support.

The first adapter generator matched a doc comment inside NativeOp and
reported `error: this file contains an unclosed delimiter`. Matching the
top-level item boundary fixed it. The extra explorer workspace reported
`error[E0432]: unresolved imports exact_store_faults::record_prefixes,
exact_store_faults::record_result` with shared Cargo artifacts. The
observer now uses an isolated target directory. The disk driver's original
copy loop failed the Lean cutpoint check for function 74. Binding the
length before indexing fixed it.

## Single baseline

20,000 mask sets, widths 2 through 8, alternating the execution order.
The raw columns are Rust nanoseconds, K nanoseconds and checksum.

```
5417793,2310333,7778854953206950964
5405251,2404850,7778854953206950964
5400160,2287921,7778854953206950964
5300303,2298270,7778854953206950964
5369803,2276459,7778854953206950964
```

This workload measures small sorted sets. It says little about large disk
or visitor workloads. Replaying the full request stream on each file call
made the reader dependent much slower in the integrated run.

A separate untimed probe wrapped malloc, calloc, realloc and free at link
time. One pass through widths 2 to 8 measured 28 allocation requests with
488 peak live bytes for Rust and seven requests with 112 peak live bytes
for the K adapter. Both checksums were 14281984103092240027. The adapter
copies each result to a vector. K uses a 104-word local array and a
104-word caller buffer. The counts exclude stack, allocator overhead and
process RSS.

## Independent audit

The joined programs had no duplicate declarations, unresolved names, nonliteral
eq_at needles, f32 operations, nonzero arena budgets or unsafe exported arena
or i64 slices. Wasm tests had at most 160 elements per local array. The new
checkout supplies snapshot 002. Both crates now use its unchanged text.lsrk.
The scripts take their tool, target and Rust roots from the environment.

The old Unix path adapter failed test_sf_cuts_6, 7 and 8 with pilot=Ok(0)
and both native builds returning 0. The original 8/11 became 11/11 after
switching to component order and retaining raw names. Only the suffix sent
to the visitor must be UTF-8. Root and ancestor paths can contain arbitrary
Unix bytes. The host supplies paths in its native byte encoding.

The new sfStep record carries a tag and its payload. The request frame
retains the corresponding script index. The host owns the actual Subject
objects, edit arrays and immutable Crash handles. K requests creation,
commit and observation at specific epochs, and issues nested requests for
repair refusal, strict probing and reopened acknowledgements. K controls
the cursor and calculates the prefix floor, witness validation, probe
key, duplicate suppression, branch text and coverage. The Rust visitor
body is removed in its entirety. The active explorer binary passed all
29 active cases in the first integrated trial.

The first build of sf_remember failed with
`Lean certify gate failed on cut (570 residual site(s)): function 95 failed Lean cutpoint check`.
Splitting the scan identified the same problem in function 96. Binding
the base, checking capacity separately and writing four explicit length
bytes fixed the proof. Unpublished storage lives in a caller-owned slice.

The request adapter now takes its row observation, writer, injected
refusal, witness and duplicate flags from sf_subject_args. The 55-word
frame is private to one invocation. The first exploratory hourly process
was stopped when those requests changed. Only the final version counts.
The disk borrows immutable command bytes for queries until an operation
needs mutable state or detailed tracing. sf_driver falls back to the
complete request history in those cases. All 11 private driver and
suspension tests passed on three builds and rejected 13 changes.

An initial private short-buffer test produced
`[LSR0105] argument output of sf_driver: expected MutSlice[u8], found Slice[u8]`.
It now uses a one-byte caller array. The native fixture runner reported
`error[E0463]: can't find crate for exact_store_faults` when linked by hand.
Cargo now runs that collector as a test and passed all four cases. All
12 ordered streams matched natively. The former mutation of a component
start to true could move the scan backwards. It hung on the native arm
and was terminated. Skipping the leading current-directory component
instead failed the expected comparison. All six native mutations were
refused.

A running shell was edited to add the standalone build option and failed
after the disk batches with `unexpected EOF while looking for matching
double quote`. The remaining commands were rerun individually. The
evidence combines those stages with the earlier successful batches. The
file now parses as a single script. The same environment supplies all
tool, Rust tree, build and cache locations.

## Final proof

The full build passed from an empty cache with RUST_TREE unset. Lean
approved 708/1272 sites and left 564 checked at runtime. The adapter
passed 11 debug disk cases and all 41 active release cases. The unmodified
reader dependent passed 42 active tests with two longer tests ignored.
An additional comparison matched all 133 ordered report and replay
vectors on the active explorer inputs. The original ignored explorer
test passed through the K adapter in 387.52 seconds. All eight aggregate
counts matched the independent Rust recordings for the 64 generated
seeds and two authored scripts. Exhaustive script coverage was 2,492
points and 13,580 images. Sampled script coverage was 42 points and
33,427 images. Recovery covered 1,061,907 points and 2,365,426 images,
all exhaustive. The individual nested visits were checked by the test.
The eight totals are an aggregate comparison only.

The suite caught 32 mutations including the component, trace, checkpoint,
writer, replay and refusal changes. The remaining evidence limits are the
two large outputs outside the Pilot budget and the arena runtime on Wasm.
Unix semantics are the hosted target. No Windows integration ran.
