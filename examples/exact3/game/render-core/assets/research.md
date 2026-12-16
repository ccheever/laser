# Asset transfer experiment

## Current decision

Keep shipping Rust. The six rows have integrated test coverage.
Production ownership is still split for layers and geometry. See
[the lane report](REPORT.md) for the boundary and checks. The first
packing results below describe earlier trials. The current compiler
is 3214567e. See [the paired results](#paired-measurements-at-3214567e)
for the cost of both the packing kernel and a public upload.

## Initial trial

Preserve a two-byte index at 65535, including at odd offsets. Reject
the original maximum before narrowing, invalidate cached reaches only
after a successful nonempty edit and widen only when needed. K returns
the aligned dirty range, including the untouched neighbour. The host
lends the corresponding region of the live Mirror. Widening retains
the old allocation until the new one is filled. For n live elements
that costs 4n plus the old 2n rounded up to four bytes. Normal rewrites
allocate no index scratch.

The texture queue stores a region and progress, never a pixel snapshot.
Every upload reads the producer again. Mip offsets are u64 and the
format provider returns the current block width and stride. The queue
head takes 36 bytes and the plan takes 32. The oracle checks 24 copies
including a compressed bottom edge and the deliberately repeated
first row. Initial fault survivors prompted checks for short buffers,
empty plans, oversize strides and invalid progress. The comparison
uses 1,383 rows and a seeded million additional index sequences with
454,637 empty or refused plans. Both targets keep runtime checks at 81
of 137 sites. No trap or short write is accepted for a valid request.

## K versus Rust on 2f0700f0

Each paired sample packs 2,048 slices of 31 or 4,096 indices into a
reused 16 KiB allocation. All arms read the same 16 KiB source and
agree on checksums. Twenty-one rotating triples follow three warmups.
The first comparison in paired-generic.csv showed median savings of
48.1% against shipping Rust and 45.6% against a checked wrapper over
the same split-at loop. The wrapper missed a much stronger comparison.

In paired.csv the checked equivalent branches once per slice and copies
two or four bytes through chunks_exact_mut. K took 52.2% less time
than shipping Rust (bootstrap 95% interval −59.9% to −43.6%) but
1,761.5% more than that specialized Rust (1,519.0% to 2,107.8%).
This excludes map traffic, GPU work and queue growth. Retain Rust.
Profile the integrated code separately. Compare specialization and
bulk writes with the same little-endian and ownership guarantees.

## RFC candidate for checked chunk writes

A mutable chunk iterator over a checked range could prove once that
every element has two or four bytes. Test a partial tail, an odd
starting element and widening under the existing refusal vectors.
Measure machine code, residual checks and frame time against the
specialized Rust path. The lane excludes reviewers. The Astra 6.3,
Fable and Neon seats remain open.

## Cache and world tracking trial

The primary section workload remains the 21 rotating packing triples
in oracle/bench.rs. Compare median paired percent changes with a seeded
95% bootstrap interval against both Rust arms. Equal output is required.
The frame path must also clear the same rule before adoption. A noisy
interval across zero leaves parity unresolved. Record bytes per live
row and spare capacity separately. Recheck stock output with the
unmodified tests, including device readbacks and work counters.

[observed] On the cache slice 1,385 cases passed 20 native and Wasm
tests, including the end-of-buffer empty reach. All 30 seeded changes
were detected. The ordered cache holds a 16-byte pair per entry plus
vector capacity, borrows no index bytes on a hit and retains capacity
when the K cursor invalidates it. It can shift every entry on a miss.
The packing control in paired-cache.csv measured −42.0% against stock
and +1,820.7% against checked chunks. This control excludes cache
lookups. It gives no speed claim for a renderer. Retain Rust.

## World geometry recordings

[observed] The three native arms and Wasm passed 24 tests over 1,419
vectors. The new Rust harvest uses the original WorldUsers methods
and frame filter. Thirty-two traces have 24 operations each. Both
draw traversals include overlay, invisible and repeated geometry.
Private tests check capacity retry, changed membership, rebuild events
and the all-ones ViewId. The inline header occupies 12 bytes. A
promoted set requires four bytes per reserved id in addition to the
host vector header, freed at demotion. A frame key takes eight bytes.
The K storage index maps ViewIds to recorded vectors. The Rust facade
still holds nested backing and live seats.
[inferred] Reverse order can shift a quadratic number of keys. Sorted
producer order appends cheaply. Check the integrated work laws before
drawing any performance conclusion. The packing baseline is unaffected.

## Queue and cache correction

[observed] Rust unit/reaches.rs requires an instrumented index and
bounds comparisons plus moves on descending ranges. The ordered
reference in shared/contracts/reach.lsrk shifts the suffix on insert.
The first adapter also lacked set_fault, moves and comparisons. The
live path now uses the shipped K game-data AVL via gd_pack and gd_op.
Only the SortedVec fault exercises rc_assets_cache in the adapter.
Each AVL node has six u64 words and the header is 72 bytes. K counts
rotations and inserts. The development control counts actual shifts.

[observed] Ten queue traces run the original rewrite_layers and
write_layers with a mock device and producer, including a 4 by 4
two-layer mip chain, the last short compressed stripe and an unchanged
epoch fault. Each trace checks all nine fields per row and every
frame's command count, written and retained byte totals, epoch,
queue length and next block row. An initialized loan holds 36 bytes
per slot. Rebuild asks once per level before publishing that level.
No queue operation stores a pixel buffer.

## Integrated timing rule

Use the Pool registration from tests/mips.rs. Time 2,048 warm
write_layer_mip and upload calls with a 16-byte payload, checking
the returned bytes, command count and completion on every iteration.
Run three warmups and 21 rotating triples of shipping Rust, the
combined K renderer and a second Rust control. The matched algorithm
here is the stock public write and immediate upload. Report the paired
median and bootstrap interval against the first Rust arm and the
control noise. Exclude compilation, process startup, device execution
and registration. Keep the optimized packing comparison separate.

## Paired measurements at 3214567e

[observed] The packing triples in packing-before-dispatch.csv have medians
of 9.160 ms stock, 5.317 ms K and 0.239 ms checked specialized Rust.
The paired K changes are −42.3% [−62.4%, −41.9%] and +1,979.0%
[+1,821.5%, +2,291.3%]. Both Rust arms and K received the same input
and produced digest 4543511953642580211. The section uses a 16 KiB
source and 16 KiB reusable destination, with no per-call buffer growth.

[observed] upload-before-dispatch.csv has medians of 262,750 ns stock,
345,167 ns combined K and 263,083 ns stock control for 2,048
operations. K took 30.3% longer [2.6%, 41.6%]. The Rust repeat
changed by −6.5% [−22.4%, 0.4%]. All 63 timed invocations produced
digest 8081711091366233088. Both queues held four 36-byte regions
after warmup. Both kept 168 producer bytes and published 16 payload
bytes and one command per iteration. These are payload and capacity
measurements. Allocator metadata, peak RSS, temporary binding costs
and GPU memory remain unmeasured.

[inferred] The repeated call crosses multiple FFI boundaries, including
the renderer and registration slots of other groups. This comparison
cannot isolate the queue cost. No parity or adoption claim. In a
separate profiling pass, measure dispatch, loan checks, row copy and
compaction separately, then rerun the same end-to-end triples. The
contiguous queue still shifts live rows after a partial drain. No
performance case yet for a new queue primitive.

The explicit prefix workaround and alternatives are in mutable-rows.rfc.md.
Keep the current loan model. Shared dependencies are the lead's
gpu/device helpers and storage's imported game-data tree. No new
external crate, generated Rust table or local math implementation.

## Integrated correctness and work

[observed] The final group replay has 1,429 vectors and 26 tests on
each of three native configurations and Wasm. Three additional tests
compare hooks, writer reservations and reach operations with the lead's
contracts. The join excludes these contracts. The comparisons exercise
a subset of their inputs, including six descending reaches and a clear.
The live reach tree comes from storage. The local writer and hook
functions remain temporary. The controller still publishes host loans.

[observed] All 47 directed faults were caught after the draw fixtures
gave excluded and included batches different geometry keys. Sharing
keys hid a change to the overlay predicate because deduplication still
returned the same set. The six 40-edit sweeps found six equivalent
survivors. See mutation-survivors.tsv. The samples do not exhaust
possible edits. Bypassing an ABI call checks that a caller depends on
its success. A caller may still ignore some output fields.

[observed] Both positive descending runs stayed inside the Rust work
bound. These are debug counters from tests/unit/reaches.rs.

| Ranges | Comparisons in each | Rust moves | K moves |
|---|---:|---:|---:|
| 1,024 | 18,434 | 8,158 | 3,050 |
| 8,192 | 196,610 | 65,496 | 24,548 |

At 1,024 the injected sorted-vector fault gave 529,908 moves for Rust
and 523,776 for K against a limit of 20,480. K counts tree inserts
and rotations and excludes backing vector relocation. Rust includes
slot and value growth. Treat the counters as a regression check.
They do not measure relative speed.

[inferred] Preserving the explicit initialized prefix is a workable
way to lend queue rows. A direct checked loan would remove a length
that can drift from its backing. Keep the compiler's view lifetime
rules. The independent proposals are [mutable row loans](mutable-rows.rfc.md)
and [checked chunk writes](checked-chunks.rfc.md). Both are drafts.
The lane brief excludes external and agent reviews. The three design
seats remain open.

## Update 7 and the world table

[observed] The pre-change run on 3214567e reproduced both targets'
92 of 216 approvals, 1,429 vectors, 47 faults and 31 bypass witnesses.
All 736 integrated cases passed with ten ignored. There was no older
pin to migrate. The two affected sweeps now use kmutate --fast on
the per-file Wasm replay. Only survivors reach native tests.

[observed] Each recorded frame now has a 12-byte seat row pointing
into a packed array of 8-byte keys. A 24-byte ordered owner row holds
the key, membership offset and inline user state. The id pool reserves
four bytes per live membership even when the user is inline. The
56-byte world header carries the prefixes and work counters. These
are representation costs. The adapter lends initialized slack and
holds another eight bytes per scratch key, plus allocation overhead.
A demotion now releases a logical range within the pool. The backing
can remain warm. No Rust Index of nested vectors or per-owner vector
is involved. Empty records and absent seats give distinct answers.

[observed] K now merges membership changes, promotes, demotes,
moves packed suffixes and counts work in one call. A tight loan
preflight counts actual additions. Tests cover retry before edits,
unchanged full tables, middle inserts, stale records, the last ViewId
and detach. A first sweep exposed a nonterminating mutation of the
delta loop. I stopped that worker, added a zero-progress check and
discarded the run. After additional guard probes the fresh world
sample rejected all 40 edits with no timeout. The views sample
refused 39. Its equality survivor is unchanged.

[observed] The comparison compiles the original GeometryViews and
WorldUsers bodies and the original key declarations. Only the frame
input type and counters are fixtures. A fixed seed drives one million
updates or detachments, including empty records and fault switches,
and checks saved draws and scope membership. An initial comparison
found zero visits in optimized Rust because it omits debug counters.
The separate debug driver repeats the million with counters enabled
and overflow checking disabled. The release comparison uses the
opposite settings. Both compare state. The debug run also compares
all four counters. One million generated index trials remain separate.

[inferred] Compact ranges remove per-geometry allocations but a
reverse-ordered series of insertions can still move a quadratic
number of words. The Rust work counters measure semantic visits,
not these shifts. The new combined prefixes each cover at most
u32::MAX rows. They do not prove parity beyond that address space.
Use paged backing before considering extreme cases. The renderer
still owns seat enumeration, public scope publication and Mirror.

## Layer transfers and frame publication

K now returns the source and destination byte windows, step size
and rows per loan. The host borrows those slices. This keeps a u64
offset even though a slice length is a u32. The transfer driver
compared a million copies and a million UTF-8 equalities. Epoch
rollovers ran with both checked and wrapping arithmetic. Upload state
is 80 bytes, a window 40 and the close result 16 on the native ABI.
Each retained queue slot uses 36 bytes. The original 512-byte test
fixture failed at byte 515 and was enlarged to 640. A missing driver
argument gave E0061 and was corrected before recording the results.

The adapter still has to call the producer and publish a typed
command. The K return probes compare each decision to the original
Rust observation and deliberately hide a bad K answer with that
observation. The check caught every substitution. The first combined
run was interrupted. A fresh combined run after merging the storage
changes passed both suites and the controls for all 30 exports.

## Shared geometry ownership

Each indexed geometry gets a private loan with a four-row RcReach
prefix. Later distinct keys enter the existing AVL. The prefix never
grows, so its search has a fixed upper bound and the descending
insertion tests still count work. Counters charge every possible
inline comparison and shift. We checked zero-length tails, invalid
ids, exact and short loans, repeated lookup and clearing both parts.
In a million generated Rust comparisons 168,236 were hits and 7,846
steps rewrote an index. A million registration catalogs also matched.
The catalog copies the real slot headers into a temporary arena to
call rc_registration_find. It checks all owners before expansion.

The native cache driver rotates shipping Geometry::reach, the
adapter including K calls and a Rust control using four sorted
inline entries and KeyMap overflow. All use the same packed Mirror
and 65,536 descending queries per trial. After three warmups, take
21 paired ratios and resample their medians 10,000 times with seed
439. This is a local cache baseline. It excludes renderer scheduling
and creation of the original geometry. See reach-before-dispatch.csv.

| Keys | K time versus stock, 95% interval | K time versus inline Rust, 95% interval |
|---:|---:|---:|
| 4 | +161.2% [+160.2%, +161.4%] | +213.3% [+213.0%, +213.4%] |
| 4,096 | +13.5% [+9.0%, +30.8%] | +17.3% [+12.3%, +28.6%] |

Stock's release KeyMap header uses 112 bytes. Both inline versions
use 184 bytes. K reserved no node buffer with four keys and 196,608
bytes with 4,096. Rust's private dynamic allocations were not measured.
The K advantage of fewer AVL descents did not pay for a cross-language
call on each hit. Profile batches of lookups separately. Retain Rust.

### RFC candidate for shared reads of an edited record slice

Allow a synchronous read-only loan of an edited record slice when
the borrower cannot store it or call back into an editor. Reject
simultaneous mutation while the read is live. Test overlapping
borrows and escaping references before measuring the cost of a
combined cache call. The current split keeps exclusive ownership
in Rust across lookup and fill. See repro/reach-read.lsrk.

## Published layer dispatch

The assets integration join uses the published rc_layer_install and
rc_writer_append. The original ABI stays fixed. An existing hook
receives no replacement on a later plain declaration. The writer
records the upload only in the provisional job until the copy and
typed command succeed. The terminal u32 count and u64 charge are
tested together. Hooks, writer and routing share a 40-edit sweep.

Each lookup receives the committed count from SlotRoutes::next,
the registration headers, array counts and one byte per K name
comparison. The shared guard rejects wrong owner or renderer
before returning an array. K also refuses mismatched prefixes,
invalid match bytes and ambiguous names. The comparison vector costs
one byte per array plus 20 bytes of input per slot for the header
and count before allocator capacity. The registration guard builds
an additional temporary K arena with 16 bytes per slot. Measure the
cost of this extra work with the Pool fixture. A retained index
under a single shared registration owner would avoid these copies.

The host remains responsible for typed commands, external handles,
the actual producer loan and invoking the selected function. Device
generation cannot replace the independent renderer write epoch.
The registry's deadline and arrival callbacks do not convey a
borrow of pixels. Keep the row partial and the Rust path shipping.


## Paired rerun with the published providers

All rows use the same protocol and seeds as the earlier trials.
The percentages are paired median time changes and bootstrap 95%
intervals. The three times are independent medians in microseconds.
The final upload control repeats shipping Rust. It measures noise
and provides no separate equivalent implementation of the new
registration snapshot.

| Workload | Stock | K | Control | K vs stock | K vs optimized control or stock repeat vs stock |
|---|---:|---:|---:|---:|---:|
| Pack | 9,162 | 5,313 | 244 | −45.7% [−57.7%, −42.0%] | +1,817.9% [+1,447.1%, +1,854.3%] |
| Four keys | 331 | 880 | 272 | +162.2% [+155.6%, +171.1%] | +221.8% [+213.1%, +233.5%] |
| 4,096 keys | 1,549 | 2,354 | 1,800 | +53.6% [+49.5%, +54.8%] | +31.7% [+30.9%, +50.6%] |
| Mip upload | 267 | 579 | 272 | +120.1% [+102.2%, +134.0%] | +3.0% [−1.1%, +16.3%] |

The new samples are packing-current.csv, reach-current.csv and
upload-current.csv. Each retains the digest and order for 21 triples.
The queue capacities, cache headers and K node capacities matched
the earlier runs. Each upload still published 16 bytes from 168
retained producer bytes. This benchmark includes the temporary
match, count, header and registration arena allocations. A separate
profile should distinguish those costs from repeated ABI calls.
A slower integrated result alone cannot establish their relative
contributions. Keep Rust for all three workloads.

The final generated comparison also draws a route on every step.
This changes the seeded sequence to 170,398 cache hits and 7,859
rewrites in a million cases. It agreed with shipping range results
and the reference dense catalog on each step.
