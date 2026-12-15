# Graph experiments

The first slice compares one allocation followed by release, optional
reacquisition and budgets 0 through 7. Sixteen Rust vectors agree on
identity, spent steps, presence, live count and emptiness. The replay still
dispatches the empty fragment's space itself. The portable join uses
borrowed storage because a native owner cannot build on Wasm. K selects
the slot, manages the free list and rehashes on growth. The API join
already provides layout/unit. No external hash table is needed here.

The same sixteen traces now take the production insert, drain and space
completion paths. Native64 and wasm32 verify the shared join. The compiler
requires an explicit binding even when a helper returns void. The graph
stores a fixed 26-word fragment with separate presence bits and owner
handles. Reading through an unknown ID is a precondition failure. A
missing child during lookup is an ordinary miss.

[Observed] The first adapter runs all 115 API checks and 22 column checks
in debug, including ignored tests. Its K cache has four layout, four
measure, four indefinite and eight definite intrinsic entries. Rust still
owns the peer services and a mirror of payloads needed by receipt readers.
The first 383 Rust cases passed 38 three-arm batches after correcting a
misspelled helper and encoding negative four as raw bits.

[Observed] Eight alternating [pairs](oracle/baseline.csv) on the shared
Linux host measure 8 x 8,192 new empty fragments, releasing the whole
batch and draining 256 at a time. Both processes check every ID, the total
steps and zero survivors. All checksums were 268533760. Peak RSS includes
the process, all tables and the adapter. The adapter was slower and used
roughly 2 MiB more at peak. It still keeps a second copy, does conversions
and crosses the ABI per operation. This is a baseline without an isolated
compiler comparison or a noise control.

[Observed] The observation mirror logs public inputs and returns in order.
The first comparison missed 11 releases performed inside K cache updates.
The instrumented build now records those IDs at the two K release sites.
The full stock and adapter streams then matched all 58,376 events. There
are six publication tests and four reuse tests with graph activity. The two
remaining reuse tests exercise tree and space operations outside graph.
The instrumented binaries and the uninstrumented suites run separately.

[Observed] Integration a4758abd added core PageKey and page operations and
lists normalization. The graph now uses them directly. The shared record
join remains necessary for nested LaFragment and LaConstraintSpace. The
first expanded Wasm replay failed Lean verification on la_graph_test_child.
Moving drain loops into separate helpers and spelling out two releases and
three child ID writes preserved the assertions and cleared the cutpoint.

## Runtime boundary

The fragment table in lifetime.lsrk replaces the Rust lookup and free
slot operations with bucket chains and a free list. The session lends
a flat allocation. The queue is a ring with head and length in one word.
In records.lsrk the column and natural flag directories hash full node
keys and resolve collisions by checking each key in the chain. Retiring a
column yields one release per piece, one step per column even when empty,
then the content and the final iterator poll. The K cursor decides this
order. Rust holds the vector backing each column and performs its drop.

These are group-specific tables. They need no external hashbrown or libm
calls. The lead supplies the vendored unit implementation. The joined
core supplies PageKey and page operations, and lists supplies normalized
constraint values. The Rust mirror uses the lists group's ABI codec.
The graph does not implement a second copy of the peer interners.

## Earlier evidence at a4758abd

The 397 rows from the pinned library run in 39 batches. Twelve private
tests inspect refusal, pending work, callbacks, reservations, producer
identity and cursor order. All 51 passed on the optimized native,
sanitizer, Pilot and Wasm runs. The 50 mutations each failed at least
one test in the selected function closure. This samples specific
boundaries. It gives no exhaustive guarantee about arbitrary producer
failures, large sessions or allocator exhaustion. The combined production
join approved 987 of 1,668 sites on each target with 681 residual sites.

Only the replaced bodies in fragment.rs have integrated evidence.
The 58,376 observations cover selected graph entry points and ordered
answers in two instrumented Rust copies, separately from the 397-row
K replay. The remaining entry points depend on Rust interning, child
chunks, lines, object lifetime, borrowed callbacks and tree mutation.
The K poll protocol runs against local replies. Replacing those services
and rerunning all twelve cases is required for full test-file coverage.

The first restricted-memory Lean probe reported
`failed to create thread: Resource temporarily unavailable`. It passed
without that artificial limit. Early attempts also exposed a missing
joined callee, a reserved generated Rust parameter and different overflow
behavior for negative signed casts. The lane blocker log has the exact
diagnostics and small examples. The completed checks use full Lean
verification and preserve the original Rust assertions.

## Earlier benchmark

Eight alternating pairs on the shared Linux host used 8 × 8,192
default fragments per sample and a drain limit of 256. The median
elapsed times were 14.40 ms for stock Rust and 56.84 ms for the K adapter.
Median peak process memory was 4,444 and 6,530 KiB respectively.
Every checksum was 268533760. Both optimized builds also reproduced
all 397 rows before timing. The raw samples are in oracle/latest.csv
under the graph directory. They include the adapter and its mirror.

## Update on compiler 378c10b8

The graph build uses one copy of each production manifest and the lead's
unit and base snapshots. The compiler rejects unresolved calls. The join
also checks the declaration names before invoking the compiler. An
intermediate tree manifest included the same base text implementation
as text. That join stopped with `ValueError: base_compare defined in`
before compilation. The join compares bytes before coalescing that path.
Only text supplies it in the current manifests. An ABI join without the
shape helpers failed with `unresolved joined calls ['la_text_bit',
'la_text_wide']`. The graph ABI now includes those helpers. Nested
records, mutable loans and Wasm still need the single joined file.

No graph use of eq_at, f32 arithmetic, Slice[i64] or arena_new was found.
The largest generated graph fixture buffer is 2,048 u64 words. The Wasm
test stack is 1 MiB. The production library uses caller loans. Every
session owns the indices into its own loans. A failed operation does
not give a different session permission to use those indices.

The new peer bindings run lists, text and core pages alongside graph.
The instrumented graph comparison retains Rust peers to preserve the
original order of observations. The uninstrumented full suites have
the joined peers. The extra fixture binding calls the tree and lengths
groups directly for the authored style, text and calculation inputs.
This distinction matters because two reuse cases do not emit graph
events. The only Rust code for foreign iterator and closure calls runs
at the request boundary. K owns the queue and decides which continuation
to request and how much credit to consume.

## Mutation checks on the updated join

The original 50 selected faults are part of every full check. For the
additional 280 kmutate trials the unchanged copy must pass first.
The original seed 1 run before the regression tests had 262 immediate refusals,
two timeouts and 16 survivors. Two first-allocation tests now fail
before the corrupted free link can be followed. Added checks rejected
all six drain, three records and six cache survivors. Both possible
positions of the ambiguous records operator were rejected. A clamp
change is [equivalent](mutation-survivors.tsv) because the guard has
already excluded absence. These tests sample guards and failures.
They cannot establish safety for arbitrary session sizes or foreign
destructors.

The cache seeding shell was edited while it was still running. After
writing the complete 40-row result it exited with `status: unbound
variable`. The current launcher initializes status before each run
and checks that the output has its header and all 40 rows.

## Joined production build

At 57ddbe47c the parent `./check.sh build` passed on both targets.
Lean approved 6,505 of 11,381 sites per target and left 4,876 residual.
The graph check joins a smaller set, including the dependencies for the
two reuse cases. It approved 3,925 of 6,948 with 3,023 residual on each.
The 403 Rust rows comprise sixteen release traces, 367 cache, flag and
value cases, fourteen child and column rows and six tree observations.
The separate stock and graph-only event streams agree on 58,376 entries
in ten tests. Neither that count nor the extra fixture runs increase
the number of unique Rust tests.

## Compiler 2f0700f0

The compiler changed during a repeat of the 378c10b8 gate. That repeat
was stopped after the replay because its build and later phases would
have used different compilers. It is excluded from evidence. The first
complete 378c10b8 gate is in 275dc38fc. The cache-only launcher repeat
completed with 40 refusals and no timeouts. Its trials span the compiler
transition. The archived seven kmutate runs predate that transition.

After merging 9a723f226 the graph check passes the Wasm replay stack
as one `-zstack-size=1048576` argument. The new compiler accepts records
across modules. The group still follows PLAN.md for the common join
with nested records and peer ABI helpers. There are no graph arithmetic
expressions using f32 constants to rebaseline.

## Baseline before the audit checks

Each optimized library first reproduced all 397 rows from the fragment
programs. Eight alternating pairs then ran 8 × 8,192 default fragments
per sample with drain limit 256. All checksums were 268533760. On this
shared Linux machine the median elapsed times were 33.40 ms for Rust
and 334.16 ms for the joined K adapter. Median process peak RSS was
4,448 KiB and 9,296 KiB respectively. The samples
include ABI crossings, borrowed view storage and the K peer bindings.
They show substantial scheduling variability. These are end-to-end
measurements and cannot isolate compiler or graph cost.

## Earlier verification on the current pin

At integration 9a723f226, Lean approved 3,933 of 6,955 sites and left
3,022 residual in the graph join on each target. The parent production
build approved 6,668 of 11,637 with 4,969 residual. All 403 Rust rows
and 27 private tests passed in 68 batches on optimized native,
ASan/UBSan, Pilot and Wasm. Each of the 50 selected mutations failed
a test. Replaying the archived timeouts and non-equivalent survivors
on this compiler rejected 18 substitutions for 17 rows, including both
positions of the ambiguous flag operator. The original and adapted
graph traces again agreed on all 58,376 events. The trace and extra
fixture executions duplicate existing test inputs.

The joined Cargo runs on 2f0700f0 passed 115 exact-layout and 22
exact-layout-columns tests including ignored cases. The separate
tree-bound run passed all six publication and six reuse tests.

## Pre-audit checks

The direct K test join reached six additional production functions after
adding routes for the arena queue view, overflow projection, both kinds
of insertion in a space, deferred work and line borrowing. The gate
now rejects a production function absent from the replay call graph.
The 35 native graph and fixture entries are each bypassed separately.
An unchanged run of the same driver against the generated Rust binding
must pass before any early return is counted. Each bypass prints its
name when taken and must fail an assertion or the probe.

The new debug probe compares 40 results against the stock crate and
oracle/refusals.txt. This includes the original panic text when both
the clamp and space are invalid, absent fragments and wrong cache
owners. A lookup of a stale flag is an ordinary miss even for an
invalid slot. With a matching entry the checked implementation
reports shift overflow at 4 and multiply overflow at 128. Truncating
a child index at 2^32 could have made the first child appear again.
The adapter returns a miss and the ABI independently guards the width.
The K tests include the boundary at 2^32-1 and the next count.

An initial diagnostic run failed with `SyntaxError: invalid syntax`
in the template for the release panic. Escaping the inner string fixed
the template. The first no-Rust build verified and linked both targets
with RUST_TREE, EXACT3_BASE and LANE_ROOT unset. The initial archive
trial was superseded after verification to add the seeded token driver
to the gate. That trial was stopped and supplies no suite counts.

The new token comparison uses 8,192 independent sessions of 128 offers.
It compares returned IDs including equal, empty and one-byte-different
payloads. The generator is deterministic and the first mismatch reports
its input. Bytes are interned as opaque values. No UTF-8 validation,
serde derivation, floating-point comparison or grammar is involved.

A first Linux test of wait4 gave exactly 31,552 KiB for every process.
That figure can reflect the launcher before exec. The Linux benchmark
now reads VmHWM inside the measured process. Darwin uses wait4 with a
conversion from bytes. The Darwin branch has not been run on this host.

## Pre-audit Linux baseline

The pre-audit eight alternating pairs used the same workload
and produced 268533760 throughout. Both optimized binaries first
reproduced the 397 fragment rows. Median wall times were 48.74 ms
for stock Rust and 387.23 ms for the graph adapter. Median process
high-water memory was 4,444 and 8,788 KiB respectively. The adapter,
borrowed views and peer services are included. Shared-host variation
makes this a baseline only.

## Pre-audit fault sweep

On 2f0700f0 the [fresh kmutate results](oracle/audit-seeds.tsv)
record 279 refusals and one equivalent comparison across 280 trials.
There were no timeouts. The growth check runs before the other lifetime
cases so a broken free link is detected before following it. The
original run is preserved in the history before 6d761778e. The surviving
substitution and the reason it is equivalent are in
mutation-survivors.tsv.

## Earlier clean checkout result

The archive of 59edfe4dc9 ran on Linux x86-64 with the lane
variables removed, explicit tool and tree paths and a fresh target
directory. SHA-256 over the sorted paths, link destinations and file
content digests was identical before and after the full check.

```
8a1a4c68627abdd06efd5ec103adce29321b8286a80b83bf8b78dd0ed5c49294
```

That run used 2f0700f0 and
rustc 1.100.1 (20ddd0171 2026-11-25). The run passed 403 Rust vectors and 33 private tests in
74 native and Wasm batches, 50 selected K faults, 35 binding skips,
40 refusal observations and 1,048,576 token offers. All 58,376 trace
events matched. The Cargo suites passed 115 and 22 tests respectively,
including ignored cases. The additional fixture run repeated six
publication and six reuse tests with the K tree binding. The benchmark
was run separately. Cross-platform execution on macOS remains untested.

## Independent audit follow-up

The original flag and column scans cost quadratic time over a stream
of distinct insertions. The new tables use a mixed 64-bit key and
separate collision chains. Their strides of five and seven words
include chain and bucket links. Geometric growth rebuilds the buckets
in K. Deleting a row moves only the final payload, relinks its bucket
and clears the vacated payload. No bucket word moves with a payload.
Heapsort uses the output loan and bounded scalar scratch. A chain can
still take linear time if many keys collide.

The [scale program](oracle/scale.rs) times insertion and retrieval on
fresh arenas, validating every result. Column timings exclude creating
the content fragments. Afterwards the program removes even then odd
keys, checks each displaced record, releases each fragment, drains
the queue and requires zero live fragments. [Measured values](oracle/scale.csv)
are medians of nine release runs per cell. The shared host introduces
substantial variability. The audit's runs used another OS and CPU.

The separate [paired benchmark](oracle/latest.csv) includes ABI calls,
K pages, Rust borrowed views and other peer services. Each process
inserts and releases 8 batches of 8,192 fragments and drains 256 steps
per call. Every checksum was 268533760. Both binaries first reproduced
the 401 non-tree vector rows. Timing uses a monotonic clock and the
Linux process high-water mark. The medians include the full adapter
workload. They cannot isolate the cost of the allocator or compiler.

The seven seed 17 runs with 2f0700f0 are archived in [km.tsv](oracle/km.tsv).
The new focused checks reject all 28 non-equivalent token substitutions
from 25 rows, including the two timeouts. [Equivalences](mutation-survivors.tsv)
cover a clamp at equality, an unsigned epoch cutoff of zero and the
unused high flag bits. The replay script checks token boundaries. An
earlier probe had also attempted the letters or inside work and failed
to parse the absent JSON. The first mixed-cache test used one definite
entry. Filling all eight slots before storing an indefinite entry exposed
the fault displacing the oldest definite entry.

With the two-insert loop in test_la_graph_cache_bounds the original
Wasm build failed at K line 13613 with `Lean cutpoint check failed`.
Two explicit insertions checking IDs zero and one passed. No verification
flags changed. The compiler changed during a later check. Only a
single-pin rerun can supply the committed report.

## Compiler 9d7587d8

The clean rerun uses archive 5bbaf27e5, separate build output and a
separate compiler cache. Both targets approved 4,145 of 7,354 sites
with 3,209 residual, three more approvals than the same production
join under 2f0700f0. The verification repair queues showed no new
checks by function and kind among graph, fragment arena or node cache
functions. Residual runtime guards remain enabled. The native replay
passed 85 batches on all three arms without Pilot fuel exhaustion.
The Wasm replay passed the same 85 batches. All 54 selected faults
and all 28 follow-up substitutions failed as expected.

| Release workload | Size | Stock median ms | Adapter median ms |
|---|---:|---:|---:|
| Flag insert and lookup | 10,000 | 1.346 | 0.774 |
| Flag insert and lookup | 20,000 | 2.880 | 1.645 |
| Column install and lookup | 2,000 | 0.232 | 0.779 |
| Column install and lookup | 4,000 | 0.660 | 1.519 |

The larger input took 2.12 times as long for flags and 1.95 times
as long for columns through the adapter. The larger column run still
took about 2.3 times the Rust time. These observations describe the
tested keys and machine only.

For the alternating batch workload, stock wall times ranged from
13.45 to 19.27 ms with median 15.86 ms. The adapter ranged from 94.95
to 123.14 ms with median 115.44 ms. Median peak memory was 4,448 KiB
for Rust and 9,292 KiB for the adapter. The port retains substantial
time and memory overhead for publishing and retiring default fragments.

SHA-256 over sorted paths, link destinations and file digests was
identical before and after the clean run.

```
333b050836922cc9d149117387f44b37a29699ac89b7ca546d46e08b76376b9b
```

The [evidence](evidence.json) records the current K join and Cargo results.
The compiler merge at 909bc245a left all graph and peer runtime inputs
unchanged. The final joined source hash matched the archived build.
