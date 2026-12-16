# Render storage study

**Type:** Research

**Status:** Draft

**Systems:** Exact3, Language, Compiler, Interop

**Author:** Codex

**Date:** 2026-12-15

## Mirror publication

[observed] A new mirror validates a nonempty multiple of four. Fixed
geometry may instead use a two-byte stride. Reserve, gap fill, writes,
marking, replay after device loss, sorting and clipping are K decisions.
The scratch adapter owns the physical backing and transports a writer
or upload callback. A writer publishes its mark on successful return.
The merged, unclipped ranges remain live until the uploader returns.
Short loans refuse before publication. The u32 loan limit prevents
representing a single buffer of four GiB or more.

[observed] The oracle uses the exact module with an appended read-only
accessor for pending intervals. It compares 90 operations with every
visible byte, mark charge and sorted upload interval, 13 direct marks,
one 4,096-run merge and 14 capacity boundaries. The first overlap
mutation survived because the trace lacked direct adjacent appends.
Adding left and right adjacency caught it. All 33 changes failed.
Separating update and comparison functions cleared a Wasm cutpoint
failure. The storage-only production release had 94/94 Lean sites.
The five tests passed in three arms and on Wasm. Their test-only Wasm
build retained runtime bounds checks, with 209/247 sites approved.

[inferred] The packed u64 is both sort key and entire value. Equal
intervals are indistinguishable. In-place heapsort avoids a second
buffer of key and payload pairs and calls no provider sort function.
For u32 factors widened to u64 a product cannot overflow. The narrow
result is checked by division before multiplication. These operations
use explicit modular syntax for exact wide arithmetic on Wasm. This
is easy to misread. Prefer the upstream checked multiply lowering once
available. Keep the clip operation separate from draining so that an
unwind followed by growth can retry the full extent.

## Contiguous write baseline

[observed] The [raw pairs](oracle/mirror.csv) cover 500 frames with 256
adjacent order records each. Each arm charges 1,024 bytes per frame
and consumes the same output. Timed samples include initial allocation
and final drop. K requests the data span and the adapter supplies the
memory. The direct K and compact Rust arms use fixed backing. The
Rust compact comparison specializes the single contiguous dirty run
and skips generic gap and sorting cases. The stock implementation and
adapter use the complete interface. A checksum is weaker than the
full byte comparisons in the differential suite.

| Arm | Median ns | Paired median vs stock, 95% bootstrap range |
|---|---:|---:|
| Shipping | 261,166 | Reference |
| Compact Rust | 95,000 | Specialized reference |
| Direct K | 980,459 | +273.92% [+256.43%, +277.32%] |
| K through adapter | 1,224,084 | +363.49% [+348.85%, +366.76%] |
| Duplicate stock | 262,042 | +0.05% [−0.05%, +0.60%] |

[observed] Versus compact Rust, K cost +930.64% [+909.83%, +931.62%].
There were 21 rotated rounds after three warmups, 10,000 resamples
with seed 401. The stock object occupied 120 bytes, the K descriptor
40 bytes and the adapter object including it 112 bytes. Both paths
retain the 1,024 bytes, fill and dirty backing separately. The direct
K arm reserves 16 bytes of dirty words. The initial run overlapped a
different test job on a shared host.

[inferred] Keep shipping Rust. Run contiguous writes in K when the
chunk writer joins, then profile and repeat the integrated comparison.
The lane brief prohibits review, leaving Astra 6.3, Fable and Neon open.

## Query boundaries

[observed] K selects directory probes, full-chunk shortcuts, physical
spans and successive prefixes over immutable Rust rows. The initial
67 vectors matched including exact work counts. The mutation of the
exclusive upper bound from >= to > survived. Added queries ending at
zero and exactly at the second chunk's first key for both forced and
ordinary searches. Run the full three-arm and mutation suite again.

[observed] All 83 queries and all 75 storage mutations passed after
the boundary additions. One new checker incorrectly refused an empty
suffix at directory end. The plan may start at the directory length.
The 4,000-edit trace now agrees on slot order, observer touches,
positions, work, write lengths, bytes, high water and physical spans.

## Ordered list with the mirror

[observed] oracle/order.csv is the release run from ./check.sh bench.
The five rotating arms have three warmups and 21 retained samples.
All checksums match. The section arm holds the Rust mirror fixed.
The integrated arm also uses the K mirror. The batched comparator
changes just the shipping writer to publish a whole suffix at once.
There are 1,800 inserts, 400 rekeys and 1,800 removals each round,
with a drain and an order query every nineteenth operation. Seeded
extra rewrites are disabled for timing.

| Comparison | Median paired elapsed change | 95% bootstrap interval |
|---|---:|---:|
| K section vs shipping | −15.29% | −22.39 to −9.62% |
| K section vs batched Rust | +60.46% | +59.14 to +65.89% |
| Integrated vs shipping | −12.32% | −21.16 to −4.82% |
| Integrated vs batched Rust | +62.57% | +58.13 to +71.89% |
| Shipping control vs shipping | +1.48% | −2.73 to +4.59% |

[observed] Bootstrap seed 401, 10,000 draws. Timings overlap a suite
run on the shared host. List plus chunk allocator is 128 bytes for
both Rust arms and 64 for both K bridges. All use 48-byte entries
and separate vector backing. The K path adds one byte per allocated
chunk to the live map and a 2,048-byte temporary for contiguous
publication, plus the 120-byte edit plan. These are layout costs,
not peak RSS. No peak allocator measurement yet.

[inferred] The apparent win over shipping depends on batching, which
Rust can also do. Retain Rust. Profile boundary calls and compare
again with batched Rust after the integrated changes.

## Rerun after eliding empty drains

[observed] Raw samples in oracle/mirror-after.csv and order-after.csv
use the same estimator. List section vs shipping −15.54% [−16.70%,
−14.78%], vs batched +63.08% [+59.83%, +64.63%]. Integrated vs
shipping −14.40% [−14.88%, −13.08%], vs batched +65.46% [+62.98%,
+66.98%]. The Rust control differed by +1.45% [+0.92%, +1.82%].
Mirror section vs shipping +168.15% [+163.64%, +272.00%], vs compact
+668.18% [+660.55%, +939.55%]. Integrated vs shipping +274.01%
[+227.91%, +367.41%], vs compact +869.60% [+846.21%, +1,190.54%].
Control +0.09% [−0.06%, +0.14%]. The workloads publish real bytes
and so exercise the nonempty path. Retain the optimized Rust alternatives
as comparators. Neither integrated path clears both baselines.

## Run allocation and settlement

[observed] The Rust oracle now includes every ticks() pair from the GPU
test. In the gaming workspace the 512-frame lifecycle digest exercised
pending reads, first writes, duplicate owner references, erasure, seeded
stale settlement, named ranges and four stale fields. All matched after
the activation fix. The first full integration failed because the
lower-level release asserted when the seeded producer bypassed its
ownership check. Strict rc_runs_give still rejects the duplicate.
rc_slots_release distinguishes an already reclaimed tail. The producer
remains responsible for its diagnostic. Both lifetime tests and both
pose readbacks passed in the succeeding integration.

[observed] ./check.sh bench exercises 512 separated holes with eight
allocation rounds, then 128 moving frames including 32-slot runs near a
page boundary, settlement, two fresh poses per frame and drain. The
fourth arm combines pose K with the K mirror. The second Rust arm uses
packed holes and vector shifts. The allocator-only workload uses the
same K allocator in both K arms. The order of five arms rotates. All
checksums matched. Use the same 21 retained rounds, seed 401 and
10,000-draw paired median bootstrap as the list experiment.

| Trial | K vs stock | K vs packed Rust | Integrated vs stock | Integrated vs packed Rust | Rust control |
|---|---:|---:|---:|---:|---:|
| Fragmented | −61.67 [−62.24, −61.12] | +27.05 [26.45, 27.76] | −62.45 [−62.78, −61.89] | +24.52 [21.36, 26.06] | +0.15 [−0.06, 0.30] |
| Settlement | +24.53 [18.65, 29.25] | +27.44 [24.63, 28.68] | +275.11 [267.37, 285.21] | +284.95 [273.05, 290.29] | +3.37 [−2.78, 5.82] |
| Fragmented rerun | −62.86 [−75.08, −60.58] | +20.58 [−18.98, 25.93] | −49.72 [−58.71, −7.08] | +50.74 [16.40, 437.96] | +16.05 [−7.18, 127.24] |
| Settlement rerun | +28.53 [28.01, 29.92] | +29.58 [27.08, 30.16] | +203.55 [196.82, 212.24] | +203.19 [199.67, 212.63] | +5.06 [2.53, 5.60] |

[observed] All values are percentage changes. Raw samples are in
oracle/fragmented.csv and oracle/settlement.csv, with -after for the
reruns. The stock and packed allocators occupy 120 and 32 bytes.
The K bridge occupies 40 bytes plus eight per reserved hole. Poses
occupies 1,592 bytes in both Rust arms, 1,536 with K pose decisions
and 1,504 with both K parts. Touched pages keep 512 bytes of bits and
a two-byte count plus directory storage. Backing vectors, directory
nodes and allocator overhead are additional. No peak heap trace.

[inferred] The large integrated cost motivated replacing division
per fill byte with a seeded stride and copying from one stride behind.
The reruns still regress on settlement and the shared-host allocator
control is noisy. No parity claim. Keep shipping Rust.

## Indexed poses and full walks

[observed] The original two sparse maps and the scoped owner map of
poses.rs no longer take part in the adapter. The game-data AVL edits
six u64 words per node. A free node carries its own reusable payload
id, even if erase moved a successor. The separate payload array keeps
Rust values in their original representation. The digest of an owner
locates a bucket only. Both 3a11bd1ce0500d57 and 14df5da7bfbd72f5 at
world scope (2,3) hash to 2736510987. The 32-cycle reference trace
acquires, looks up and releases these names in three scopes along
with an entity. The last-user removal swaps the tail into the released
place or removes the bucket entirely. All 32 cycles matched. The
page and held-range index matched 196 KeyMap operations including
repeated erase, replacement, first entry and payload reuse.

[observed] Percent changes below are paired medians, with 95% intervals
from 10,000 resamples of the 21 pairs, seed 401. Each rotation checks
the entire digest. The five CSV files preserve timings in nanoseconds.
Three warmups preceded recording. The mirror and order controls are
the earlier compact buffer and batched write arms. The owner workload
uses 512 names, two references per name and permuted releases over
six rounds. The comparable Rust owner arm uses the same hash, a KeyMap
of collision vectors, full equality and swap removal. It uses Rust
storage and allocation, so this is an algorithm comparison and cannot
isolate K code generation.

| Workload | K section vs shipping | K section vs comparable Rust | Integrated vs shipping | Integrated vs comparable Rust |
|---|---:|---:|---:|---:|
| [Mirror](oracle/mirror-index.csv) | +369.03 [361.61,371.57] | +1199.91 [1193.74,1200.70] | +455.04 [450.77,458.96] | +1434.87 [1432.81,1438.49] |
| [Order](oracle/order-index.csv) | −22.41 [−23.51,−21.56] | +59.18 [58.13,61.32] | −21.30 [−22.58,−20.63] | +62.97 [60.11,65.16] |
| [Fragmentation](oracle/fragmented-index.csv) | −62.44 [−62.56,−61.98] | +25.41 [22.27,26.30] | −62.64 [−62.81,−62.28] | +25.57 [22.68,26.01] |
| [Settlement](oracle/settlement-index.csv) | +51.33 [50.68,52.29] | +51.59 [50.38,53.17] | +226.11 [220.91,228.91] | +229.41 [225.48,230.49] |
| [Owners](oracle/owners-index.csv) | +32.43 [31.48,33.26] | +3.07 [2.62,3.88] | +30.42 [29.82,31.04] | +1.69 [0.92,2.60] |

[observed] The duplicate shipping control shifted by +11.19% for
owners, exceeding both gaps to comparable Rust. Neither comparison
establishes parity. The integrated Poses header was 1,568 bytes
against 1,592 for shipping and compact Rust and 1,600 for K with
stock mirrors. The K directory needs 48 node bytes per high-water
row plus a payload slot and any bucket vector capacity. List and
Chunks together remain 64 bytes vs 128 in shipping. Each entry
uses 48 bytes. These counts exclude allocator metadata and slack.

[inferred] Repeated lookup and per-key crossing can be reduced by
returning a checked, short-lived payload id with the first lookup.
A single loan per page could combine find, update and deletion. The
loan would need to end before any backing grows. Avoid replacing the
exact owner comparison with digest equality. The colliding pair is
a counterexample. Rust remains the default for every workload.

## Page ownership and boundary call profile

[observed] The contiguous page loan holds a population and 64 bitmap
words next to a separate directory loan. The growth refusal leaves
both loans unchanged. Range edits and entity disposal now update all
four observable counts in K. Nineteen saved operations cover a missing
deletion, world reset, instance survival, a full page, a high address
and multiple page crossings. The 2,048-step native digest also agrees.
Reusing a freed page requires clearing every word. K calls through the
game-data directory to control payload reuse. The comparison still
uses caller-supplied physical buffers.

[observed] The first instrumented build tripped the zero-call assertion
on the compact mirror control. It issued one rc_mirror_new and one
rc_mirror_prepare before the timed loop. Both calls were eliminated
from the Rust arm. The original compact comparisons above include
this setup. The results below supersede those measurements. All
subsequent Rust arms recorded zero calls and matching digests. No
instrumented binary supplied a timing.

[observed] [Initial calls](oracle/profile-before.csv) showed 258,003
boundary calls in the integrated mirror and 141,324 for instance keys.
Reusing already published subranges and keeping the K-selected bucket
address through one exclusive lookup reduced those counts to 130,003
and 125,964 [respectively](oracle/profile-after.csv). K validates every
write. The address is private to one transaction and expires before
the next structural edit. The [first mirror run](oracle/mirror-sparse.csv)
cost +484.37% over shipping and the [rerun](oracle/mirror-loans.csv)
cost +394.52%. The [owner run](oracle/owners-sparse.csv) cost +35.79%
and the [rerun](oracle/owners-loans.csv) cost +18.30%. The other
paired files use the same sparse and loans suffixes. Cross-run shifts
include machine load. They do not measure the isolated speedup.

[observed] The final pass moved scope packing, inverse packing, copy
loan selection, rotation queries and single-to-run dispatch into K.
This adds boundary calls, especially when comparing owner keys.
The Rust comparison uses the original view packing and a Rust
KeyMap of buckets for scoped rows, retaining exact equality. The shipping
arm uses the original ordered directory. Scope round trips include
16 cases covering world, zero, maximum and malformed packed values.

| Workload | K section vs shipping | K section vs comparable Rust | Integrated vs shipping | Integrated vs comparable Rust |
|---|---:|---:|---:|---:|
| [Mirror](oracle/mirror-routing.csv) | +368.24 [362.69,372.58] | +1193.90 [1191.72,1200.62] | +397.21 [392.39,403.84] | +1277.34 [1269.97,1281.84] |
| [Order](oracle/order-routing.csv) | −20.72 [−24.76,−17.38] | +57.27 [53.92,59.33] | −20.99 [−23.92,−11.00] | +60.61 [46.00,66.09] |
| [Fragmentation](oracle/fragmented-routing.csv) | −61.75 [−62.25,−60.09] | +29.50 [27.87,30.91] | −61.59 [−63.12,−59.81] | +28.97 [25.21,32.78] |
| [Settlement](oracle/settlement-routing.csv) | +71.59 [70.29,75.16] | +74.57 [68.31,75.98] | +236.16 [227.22,246.27] | +241.19 [226.72,246.88] |
| [Owners](oracle/owners-routing.csv) | +16.43 [7.36,23.46] | −5.03 [−11.55,−3.69] | +18.36 [12.59,19.97] | −7.24 [−10.45,−6.26] |

[observed] Same 21 paired samples and bootstrap procedure as above.
The [final profile](oracle/profile-routing.csv) uses a fresh process
per arm. Each peak includes the executable, allocator and counter
array. It is one observation in bytes. The profile counts only
calls from the Rust binding into K.

| Workload | Shipping peak | Comparable peak | Section peak | Integrated peak | Integrated calls |
|---|---:|---:|---:|---:|---:|
| Mirror | 2,572,288 | 2,555,904 | 2,588,672 | 2,588,672 | 130,003 |
| Order | 3,014,656 | 3,014,656 | 3,014,656 | 2,949,120 | 286,549 |
| Fragmentation | 2,703,360 | 2,654,208 | 2,654,208 | 2,654,208 | 9,216 |
| Settlement | 3,293,184 | 3,293,184 | 3,227,648 | 3,260,416 | 11,742 |
| Owners | 2,981,888 | 2,965,504 | 2,981,888 | 2,949,120 | 159,756 |

[inferred] The owner comparison shifts with the directory algorithm.
Its duplicate shipping control differs by +7.01% [−1.69,9.40].
The gap to the matched directory alone does not justify adoption.
One operation per chunk could reduce order probes once the records
owner supplies stable handles. A single K operation could combine
scope packing with owner comparison. A callback still requires an
explicit handoff. Keep that loan short and preserve failure order.

## Continuation from the lead

[observed] The original joined implementation passed 46 three-arm and
Wasm cases here. The first continuation replaces Rust's construction
of held tokens with rc_pose_issue. The unmodified allocator supplied
three exact grant vectors. The 48-case smoke run included the highest
representable exclusive end, zero successor, zero length and overflow.
The caller still advances the generation before asking for a run.
The comparison covers native churn, including the four stale variants.
There is no new external library. The lead supplies game-data and math.

## Notification lifetime

[observed] Slot reuse is independent of notification delivery. An
18-operation Rust trace releases the final user before a drain, reuses
the same physical slot, then acquires the old name again. The K queue
preserves the first and new deliveries in order. With the new tests
the 50-case smoke run passed in three arms and on Wasm. The earlier
owner digest still compares all 32 rounds. A single link serves either
the free list or the FIFO, never both. Only a drained, unused row may
be reclaimed. The adapter retains the exact external Rc value at the
K-selected id until that release.

## Order edits

[observed] K now edits the live directory, stack of reusable owner
indices and the actual RcOrderEntry loans. The adapter can retain an
Entry slice for bucket and touch without retaining pointers inside K.
The 4,000-operation native comparison still agrees. Nine additional
oracle steps compare every slot, owner, part and sort value. The
first automatic sweep missed a boundary when a chunk was exactly
full. Two 513-row Wasm loans check both sides of that boundary. The
55-case smoke run passed in three arms and on Wasm.

[inferred] Rebuilding an observer projection at every edit can cost
more than moving a suffix in place. Measure that bridge separately.
The spontaneous alternatives of moving Rust Rc bytes through the ABI
or ordering by payload address would violate the ownership contract.

## Timing with K rows and retained claims

[observed] These runs supersede the routing samples for this revision.
The same five workloads ran with three warmups, 21 rotating rounds and
equal checksums across five arms. Each percentage is a median of paired
elapsed changes with a 95% bootstrap interval from 10,000 resamples,
seed 401. Run `python3 oracle/summary.py` to reproduce the summaries.
The section arm uses the original Rust mirror on the list and pose paths.
Comparable Rust uses the contiguous mirror specialization, batched list
writes or the compact run and key directories. The duplicate control is
another call to shipping Rust in the same round.

| Raw samples | Shipping ns | Comparable ns | Section ns | Integrated ns | Control ns |
|---|---:|---:|---:|---:|---:|
| [Mirror](oracle/mirror-claims.csv) | 895694 | 302033 | 4061006 | 4308807 | 900352 |
| [Order](oracle/order-claims.csv) | 6122921 | 2151419 | 8149222 | 8294249 | 6116260 |
| [Fragmented](oracle/fragmented-claims.csv) | 1330317 | 255704 | 418168 | 418178 | 1331739 |
| [Settlement](oracle/settlement-claims.csv) | 433290 | 409975 | 583355 | 1070096 | 702034 |
| [Owners](oracle/owners-claims.csv) | 4088306 | 4488186 | 5952845 | 5775058 | 4114466 |

| Workload | Section vs comparable | Integrated vs shipping | Integrated vs comparable | Control vs shipping |
|---|---:|---:|---:|---:|
| Mirror | +1251.21 [1245.14,1255.57] | +379.87 [378.52,381.52] | +1327.19 [1319.59,1331.75] | +0.25 [0.06,0.44] |
| Order | +264.33 [248.98,289.35] | +37.59 [33.15,63.19] | +277.59 [256.36,295.09] | −0.37 [−5.13,1.65] |
| Fragmented | +66.32 [62.87,76.49] | −68.20 [−69.52,−67.67] | +65.61 [62.07,70.60] | +2.01 [−0.88,3.70] |
| Settlement | +54.60 [43.65,58.94] | +136.10 [117.48,170.12] | +159.59 [139.64,178.89] | +60.95 [53.36,73.08] |
| Owners | +32.05 [31.78,34.08] | +41.30 [39.99,43.35] | +28.88 [27.60,30.16] | +0.75 [−0.04,1.24] |

[observed] The first Linux wait4 sample returned the same 15,728,640
bytes in all 20 processes, consistent with inheriting the Python
launcher peak. The [replacement profile](oracle/profile-claims.csv)
reads VmHWM inside each instrumented process after the workload. Peaks
include the allocator, runtime and bindings. The Rust arms made zero
binding calls. All 20 digests agree with the timing runs for their trace.

| Workload | Shipping B | Comparable B | Section B | Integrated B | Integrated calls |
|---|---:|---:|---:|---:|---:|
| Mirror | 2277376 | 2273280 | 2285568 | 2273280 | 130003 |
| Order | 2576384 | 2580480 | 2535424 | 2539520 | 294968 |
| Fragmented | 2506752 | 2445312 | 2461696 | 2441216 | 9216 |
| Settlement | 2465792 | 2473984 | 2482176 | 2461696 | 11742 |
| Owners | 2580480 | 2592768 | 2629632 | 2605056 | 178188 |

[observed] List plus Chunks grows from 128 to 168 bytes. Per physical
chunk the adapter retains up to 512 Rust entries of 48 bytes and adds
512 K rows of 24 bytes, plus a separate payload vector, free ids and
directory. Shipping and integrated Poses headers are 1592 and 1616
bytes. Runs falls from 120 to 40. The mirror descriptor is 40 bytes
within the 112-byte bridge, versus 120 for shipping.

[inferred] Keep shipping Rust. Even the faster fragmented path loses
to the compact Rust version. The order projection and retained claims
add work, and the many small mirror calls remain costly. The settlement
control differs by about 61% on this shared machine. These samples
cannot separate allocator reuse, scheduling and implementation effects.
A single peak per arm also cannot establish a memory improvement.

## Current verification and misses

[observed] The lead's game-data index and game-math pose definitions
remain the only providers in the storage production build. The separate
retention test stages the published game-core and instance_rows modules.
For 36 Rust pairs with equal sort and two instance keys it holds each
claim, drops the source, compares scope and canonical bytes, releases
both and checks zero pool usage. Both K comparators agree with Rust.
No look id participates. Arena parameters still yield C-only bindings.
The observer, Users and encoder limitations are in [BLOCKERS.md](BLOCKERS.md).

[observed] At 3214567e the production build has 782/871 Lean sites
approved on both targets. The 89 residuals include 78 in providers,
four in rc_owner_retire, three each in rc_owner_drain and rc_order_rows,
and one in rc_owner_bind. These sites retain dynamic checks. The
test-only Wasm joins report 1780/1967 for storage and 116/153 for the
retained contract. Verification covers portable K under the entry
assumptions. It does not certify the Rust projections or native code.

[observed] There are 876 rows across 19 direct vector files, plus five
native stream summaries. The differential run compares the entire
adapted trace before the K replays. All 55 storage tests and 36
provider tests pass under native O3, ASan/UBSan, Pilot and Wasm.
The 170 selected changes each produced a failing Wasm assertion, with
46 distinct positive controls. The 17-file automated sweep tried 667
changes and refused 605. [The other 62](mutation-survivors.tsv) have
individual equivalence arguments. The dirty count boundary assumes
only the published prefix is observable. No allocation of a 32 GiB
loan was attempted. The automated sweep samples up to 40 edits per
file and tests reachable functions on Wasm. Its results do not prove
that all possible changes are detected.

[observed] On Linux both original Cargo suites exit 101 with the
four matching SwiftShader diagnostics recorded in BLOCKERS.md. The
stock comparison gate requires matching package counts, names and
diagnostics and all 33 storage cases to pass. Two pose endpoint
readbacks actually ran. A binding bypass returns an error before a
K call in a fresh test process. This tests that the call is required.
The value comparisons and seeded wrong answers test the semantics.

## Update 7 baseline after steering

[observed] The merged compiler was already 3214567e. The whole unchanged
group check ran again before editing. Both builds retained 782/871
approvals, 55 storage and 36 key tests passed in all four configurations,
and the 75 adapter witnesses reproduced. Stock and overlay each had
732 passes, four matching pixel failures and ten ignores. The versioned
sweep inputs matched. A separate 4096-case scratch probe of the baseline
found six admission and six interpolation differences. The first used
positive infinity for translation x. Rust produced 0xffc00000 for
invalid arithmetic and K canonicalized the NaN to 0x7fc00000.

## Scoped payloads and held ranges

[observed] The pose adapter previously kept a generic Rust payload
vector per AVL bucket and a second map for held tokens. K now maintains
a sorted digest directory of live ids, uses a lower bound and compares
scope and all canonical bytes on collisions. It edits typed key rows,
retained byte loans, users, pending releases and the queue. Conversion
to an external Owner happens on delivery. The identity contract in
game/core/src/looks.rs is derived value equality. The reconstructed
instance has equal canonical bytes and may have a different Rc address.
The held range table is a Slice of the shared RcPoseRange record.
K installs, looks up, compares and clears the token. Only the opaque
records::Users object is supplied by the consumer at that index.

[observed] A generated native oracle now checks one million cases per
entry. It compiles the original private modules again without the
adapter. Case i chooses a length from zero through 68, including all
partial words and trailing bytes. The seed is 0x9e3779b9. Ordering
covers entity and instance cases, scope differences, prefixes, equal
bytes with different record slots, and last-byte differences. The
probe compares raw encoded bytes and all ten decoded, admitted and
interpolated words. Each of the 21 interpolation inputs receives each
special value separately. The first implementation quieted a signaling
scale NaN. Rust preserved 0xff87a777 in the scale, so K preserves it
there. Arithmetic NaNs use the target sign for invalid operations or
the input payload for propagation. No cross-target claim is made for
simultaneous conflicting NaN payloads. Pose code has no f32 min/max
tie decision. The game workspace checks overflow even in release.
No private base snapshot or platform math routine was introduced.

[observed] The original 16 unchanged automated subsets matched their
recorded hashes. The changed endpoint file plus catalog and held tables
used kmutate with at most 40 changes and two jobs per file. A fast
Wasm run precedes the native three-arm fallback. New tests distinguish
short grants, non-first lookups, metadata clear on removal and invalid
collision positions. The held table refused all 40, the catalog 39 and
the endpoint 35. The other six have individual equivalence arguments.
The selected seed results were indexed from the verified pre-change
run. The first refresh reran 19 changed inputs, including 11 new seeds.
The stage uses the original vector replay for unchanged files and the
expanded replay for the changed functions. Every stored input hash
includes its compiler pin and the reachable K provider definitions.

[observed] The first full run with changed successful results stopped
at `AssertionError: ['rc_pose_cover']`. Suppressing allocation for
identity rows left the tested frame unchanged. The native generation
trace compares the same instrumented library with the unmodified
private module. Forcing the cover mask to zero changes
`stream 3955202841 1607946775` to `stream 1717212697 2429577806`.
The gate requires this difference as well as equality on the clean
run. It still requires a bypass witness from the original Rust tests
for every binding, including cover.

## Order publication and owner loans

[observed] The pose run at 677b2ab74c passed 62 storage tests and 36
shared tests in each configuration, with 840/941 Lean sites approved
and 102 residual diagnostics. It verified 181 seeds across 51 controls,
and 747 sampled changes with 686 refusals. Each of the 75 referenced
bindings had a suppressed call and an independently changed result.

[observed] The order directory already selected physical chunks. Rust
still supplied their lengths from the observer projection and buffered
a separate 512-slot array for the mirror. K now publishes lengths in a
physical size table as it edits both disjoint RcOrderEntry slices. It
also selects the retired payload id, stores owner tags and canonical
bytes, and extracts and encodes the suffix. The Rust observer borrows
a projection. In a test build the private span fixture can construct
chunks without a live directory. The adapter then imports or reads its
initial rows directly. Production reads keys, slots and sizes from the
K loans. All 40 sampled changes to publication.lsrk were refused after
testing empty suffixes, the full 512 entries and the first excess row.

### Catalog measurements

[observed] Five sets of 21 paired rounds at the same pin. Times are
median ns for shipping Rust, matched Rust, section K, integrated K and
duplicate shipping Rust. Changes are medians of paired percentages.
The brackets cover the 2.5th and 97.5th percentiles over 10,000 median
resamples with seed 401. Use `python3 oracle/summary.py catalog` on
the five *-catalog.csv files and [memory samples](oracle/profile-catalog.csv).

| Workload | Stock | Matched | Section | Integrated | Duplicate | Integrated vs stock % | Integrated vs matched % |
|---|---:|---:|---:|---:|---:|---:|---:|
| Mirror | 728774 | 287712 | 3622408 | 3774436 | 731618 | +417.58 [416.40,421.26] | +1217.72 [1202.88,1220.24] |
| Order | 5819124 | 2220784 | 9317526 | 9750545 | 5862440 | +60.84 [57.58,65.58] | +322.31 [289.86,336.82] |
| Fragmented | 1315785 | 264968 | 518328 | 511728 | 1317668 | −61.18 [−61.87,−60.70] | +90.62 [89.74,94.56] |
| Settlement | 326621 | 321062 | 516486 | 1010406 | 523405 | +210.18 [166.98,215.70] | +215.85 [199.88,217.94] |
| Owners | 4058281 | 4267515 | 4134657 | 4267206 | 4164982 | +3.69 [3.31,4.20] | −2.67 [−3.15,−2.38] |

| Workload | Stock peak B | Matched peak B | Section peak B | Integrated peak B | Integrated calls |
|---|---:|---:|---:|---:|---:|
| Mirror | 2289664 | 2285568 | 2285568 | 2281472 | 130003 |
| Order | 2596864 | 2580480 | 2670592 | 2662400 | 299102 |
| Fragmented | 2486272 | 2457600 | 2482176 | 2465792 | 9216 |
| Settlement | 2482176 | 2482176 | 2482176 | 2453504 | 11741 |
| Owners | 2580480 | 2576384 | 2609152 | 2588672 | 138251 |

[observed] List plus Chunks rises from 128 to 216 bytes, Entry is 48.
Runs and Poses are (120,1592), (32,1592), (40,1600) and (40,1568).
Mirror is 120 stock and 112 adapted with a 40-byte K descriptor.
The duplicate settlement control differs by +62.03%. Its timings are
noisy. Keep shipping Rust. Further work should measure the cost of the
observer projection once consumers can borrow K rows directly.

## Wide backing loans

[observed] The order run at 888a341bd6 passed 64 storage and 36
shared tests per configuration. It approved 847/954 sites with 108
residual diagnostics. There were 186 selected changes across 52
controls and 726 refusals in 787 samples. Both suites matched the
stock results and both runtime controls fired for 75 bindings.

[observed] A four-byte stride and 1073741824 elements previously
exceeded the compact ABI. The native path now takes a K descriptor
with a u64 byte extent. K returns the write interval, the extent of
fill initialization and a dirty ticket. For each K loan it calculates
the next cursor, the source subrange and the starting phase within
the repeated fill. The writer receives the entire contiguous slice.
K marks only a successful write. The caller retains the growth and
partial byte changes on panic. The original Rust code checks a bad
single length before growth and panics on a mismatched slice during
the copy. The differential probe checks both cases and an unwinding
writer. It also checks fixed geometry ending partway through a row.

[observed] On this 64-bit Linux host, the optional large probe allocated
a lazy zero vector of 4294967304 bytes for stock and then one for the
adapter. Each touched just the boundary pages. The eight-byte write
straddled byte 4294967296. The writer then ran once with a charge of
eight. The merged upload began at element 1073741823 with bytes
`3 4 5 6 7 8 9 10 0 0 11 0`. Truncation retained 4294967300 bytes.
A K-only case checks an exact 4294967296-byte charge. Small transfer
caps of one through twelve exercise real repeated-fill boundaries.
The first large probe printed its result to stderr. The harness
merges stdout and stderr, so parsing a single integer count failed.
It now records the separate boundary result and requires one count.

[observed] The owner digest uses the first ABI loan as the bucket key.
Collisions still require a full K comparison. The chunked key probe
uses a seven-byte cap and includes unequal tails, prefixes ending on a
boundary, coincident sort keys and part numbers that might otherwise
decide too early. The order and pose carriers share the same source.
The host allocates backing and advances the loans. K fills them and
compares the values. The large real allocation test covers the mirror.
Owner keys were exercised with small loans and ordinary allocations.

[observed] The focused sweep first exposed an untested empty dirty
ticket. After adding equal endpoints, a real insert and a short run
loan, 38 of the 40 window changes were refused. Equality of an already
set fill frontier and a zero stride inside a positive-growth branch
are the two equivalent survivors. The other twenty sweep subsets
retained their input digests. Eleven additional independent seeds
cover charge, lengths, byte bounds, fill, phase and copy.

### Window measurements

[observed] These 21 paired rounds per workload use the same release
compiler, checksums, units and bootstrap protocol as the catalog
series. The mirror section uses the compact K interface. Integrated
uses the actual wide mirror, shared key carrier and order publication.
Use `python3 oracle/summary.py windows` with the five *-windows.csv
files and [per-function counts](oracle/profile-windows.csv).

| Workload | Stock | Matched | Section | Integrated | Duplicate | Integrated vs stock % | Integrated vs matched % |
|---|---:|---:|---:|---:|---:|---:|---:|
| Mirror | 688874 | 299169 | 3491361 | 6553878 | 695074 | +830.81 [816.97,860.16] | +2067.89 [2009.66,2140.27] |
| Order | 6055761 | 2201545 | 10353592 | 10524128 | 6079456 | +74.83 [73.06,75.73] | +377.55 [373.88,381.56] |
| Fragmented | 1182465 | 240882 | 392429 | 396786 | 1185549 | −66.95 [−67.33,−66.18] | +63.87 [59.82,65.44] |
| Settlement | 301933 | 307261 | 485820 | 1101754 | 487052 | +259.62 [234.57,278.38] | +252.69 [243.43,288.13] |
| Owners | 3075317 | 3834777 | 3247685 | 2912482 | 2778792 | +4.63 [−1.53,6.91] | −7.82 [−9.70,−6.36] |

| Workload | Stock peak B | Matched peak B | Section peak B | Integrated peak B | Integrated calls |
|---|---:|---:|---:|---:|---:|
| Mirror | 2285568 | 2285568 | 2285568 | 2285568 | 642006 |
| Order | 2592768 | 2596864 | 2666496 | 2662400 | 294980 |
| Fragmented | 2437120 | 2490368 | 2457600 | 2478080 | 9216 |
| Settlement | 2490368 | 2473984 | 2486272 | 2469888 | 14430 |
| Owners | 2588672 | 2613248 | 2617344 | 2588672 | 138255 |

[observed] The object sizes are unchanged from the catalog series.
The mirror workload makes 128000 individual sets. The integrated
measurement counts 128000 size checks, 128001 window calls, 128002
piece requests, 128002 transfers and 128000 dirty commits. A later
trial could fuse the common one-piece case and retain the wide loan
protocol for cross-boundary callbacks. The settlement duplicate
differs by +60.85%. Owners vs stock has a paired interval spanning
zero. Fragmentation beats shipping Rust but loses to matched Rust.
Keep shipping Rust.

[observed] At 2eb275736a the direct production join emitted both a
native archive and a Wasm module. Its source SHA-256 was
`dccf127e1dc881d4bcbb5efd5d0c59a2334da2bb11eca5803a3f7f94a59ad060`.
Both targets had 2390 of 3196 Lean sites approved, with 808 diagnostics.
The parent import stage matched base text.lsrk to snapshot 007 and
passed all 98 schema tests. It still stopped on the shared Wasm
memmove link. The independent manifest check still stopped at
values/faults.rs. See BLOCKERS.md for the two diagnostics.

[observed] The final native and Wasm builds have 870/992 approved
sites. The native verification report contains 124 residual diagnostics,
including loop cutpoints. Each of the 67 storage and 36 retained-key
cases passed on native O3, ASan/UBSan, Pilot and Wasm. The generated
stream completed 1000000 iterations for each of the 14 operations.
The check verified 197 selected changes across 55 controls and 764
refusals in 827 samples. The 63 survivors have individual arguments.
For the 87 inventoried call sites there were 72 distinct bindings.
All 72 failed an original positive test on bypass. Changing successful
results was detected for 71 by original tests and for rc_pose_cover by
the separate generation trace. Stock and adapted Cargo runs each
exited 101 with 732 passes, four matching failures and ten ignored.
The 33 assigned cases all passed. Both pose endpoint readbacks ran.
The final integration merge at 6af607bf61 changed no renderer inputs.
