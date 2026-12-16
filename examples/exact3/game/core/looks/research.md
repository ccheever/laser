# Looks port observations

The first join includes the lead's base and motion sampling. Private
declarations, sums, and calls returning records still require a join at
dc92ac9b. Borrowed word slices also work on wasm32. The restart observer
uses 16 u64 words including one output word. Each operation inspects at
most three entries. Rust's lazy observer uses an optional box. No storage
address crosses a call. Rust supplies Tick and the unmodified private
module for the oracle. The first replay covers eight traces with 500
records, four of which precede activation.

The baseline workload will alternate optimized Rust and K restore
sequences with the same ticks, start and query serials. Time each batch
including ABI calls, compare every checksum and retain raw times and
state sizes. This measures a hot observer on a shared machine.

The publication index owns sorted descriptors and packs names in a byte
loan. The UTF-8 check comes from the lead's vendored game/data/text.lsrk.
The byte moves cost more than moving Rust static pointers. Counters
measure descriptor shifts and comparisons, as in Rust. Seeded linear
search and withdrawal rebuild exercise both costs. The publication
limit walker uses a local preorder view of the build declaration. The
game-data save schema omits capacity, so it alone cannot drive this
check. Field names remain in the declaration, with K reporting the
failed node. Canonical encoding, decoder calls and formatting in the
adapter remain Rust.

The first observer benchmark (pair 0 cold, other pairs alternating order)
returned checksum 1250025000 in both paths. Rust used a 16-byte observer
and 112-byte payload, K a 128-byte loan. No allocator overhead or
transient stack space was measured. Times in nanoseconds follow.

```csv
pair,rust_ns,k_ns
0,1980989,2245006
1,1711874,2048320
2,1866827,1882471
3,1926347,2128841
4,1488247,2003312
5,1811464,1743121
6,1860027,1828940
7,1667948,1704403
```

The row port uses a local sorted slot index because game/store's
indexed.rs and bands.rs are untouched at the join. It scans staged
claims for duplicates and shifts the sorted order on membership edits.
Neither the large spare-index cost law nor the generic Rust LookValue
trait is covered by this representation. In the Rust bridge each
generic Lerp implementation still mixes its own fields. K owns phase,
deadline, fraction selection and scalar interpolation in the replay.
The adapter forwards sampling fractions, deadlines, easing, ordinal
decoding, hint validation, removal and log decisions. It does not install
the K row store into Rust Frames. The self-contained K row replay reads
the original Hinted game's edits, not captured row locations.

The publication replay harvests the original Hud game, declaration
changes, shape mismatches and score debug output. Hinted supplies the
two original entities, three instance names and removal/reuse sequence.
A mutation relaxing the ordered ordinal tail length passed five initial
vectors. A one-byte-short and an exact-length vector now catch it.
The private proof fixture originally failed the Wasm Lean cutpoint
gate in test_gc_looks_proof. Splitting the swap loop from each seed
cleared the gate. The production library and the replay both build
with Lean. The check compares failure and value data separately.

## Integration on 378c10b8

The group check includes base, motion, content and looks once each.
The content directory resolves typed bake slots. Its slot number is
local to a bake and cannot identify an arbitrary value or shape in the
live projection. Nested records and sums still require the ordered join.
There were no duplicated plain declarations to replace by imports.

The production join passed both Lean gates. The combined core build
approved 3,935 of 7,202 sites per target, with 3,267 runtime checks.
The looks check including dependencies approved 1,260 of 2,406 per
target with 1,146 remaining. The shared compiler pin changed during an
earlier adapter run. The check now records the executable digest and
pin before building and compares them again before writing evidence.
The reference used Rust 1.100.1.

The adapter builds a scratch overlay. The original tests are retained,
including the inline restart tests. Native K owns all observer transitions
and all name index operations. Rust lends growable storage, performs
trait dispatch, translates status codes and holds the observer box.
The 887 passing core tests and 261 passing session tests exercise this
mixed implementation. Core had 19 ignored tests. The optional render
consumer on the earlier pin had 17 failures. Every failure reported
"No suitable graphics adapter found". The suite containing those tests
reported 398 passes and five ignored. No tests were removed to give
these results.

The original private tests produce 18 console records from 20 cases.
Frame counters are retained in the oracle only. The clone test needs
an immediate index edit without a new present. Its first fixture used
extra commits. It now applies each storage edit before advancing the
serial once, copies the previous value while hidden, then compares hole
reuse against a second store. The Counted fixture specializes the two
field spans to u32 arrays and records copies in the diagnostic seed.
The Rust retirement subprocess observes destructor unwinding, weak
references and a seeded bulk release. The K retry loop only observes
claim order, progress and absence of duplicate releases.

## Timing and memory interpretation

For pairs 1 through 7 in the first observer run, the median elapsed
time was 1,811,464 ns in Rust and 1,882,471 ns in K. The median of
the paired K minus Rust differences was 36,455 ns. The range of
paired differences includes both signs. The workload includes five
calls across the K ABI per iteration, while the optimized Rust harness
calls the original observer module directly. Both use the same public
Tick and checksum. The K library was built in release mode and Rust
with -O and overflow checks. Timing excludes the builds. This small
sample has no independent noise control and does not establish parity.
It also excludes frame and rendering costs. Rust remains in place.

## Updated join

At 57ddbe47c, adding Content alone left unresolved calls. Its standalone
build now includes Delivery, Schema and World. The group production
build uses that order with Motion before World. Delivery includes the
three paths in base/data.join already. Both targets approved 2,491 of
4,712 sites, with 2,221 residual per target. To bound replay cost the
differential uses the same looks files together with base and Motion's
sampling implementation. The integrated Rust adapter uses the full
production archive. No platform math library functions are called by
the added looks sources.

## Private cleanup and the mutation audit

The final cleanup specialization uses little-endian u32 instance keys,
one allocation per key per declaration, two values of N (2 and 16)
and both removal paths. Interrupted staging transfers a separate loan
and cursor. Old rows depart before the first retry. A failed destructor
consumes one claim, including the last claim, and the next cleanup call
finishes the run. The bulk release seed loses the tail. The differential
tests compare the 2, 16, 4 and 32 failure counts from the Rust children
and require the bulk seed to fail. The Rust children still supply the
actual panic, process exit and Weak semantics. K models each failed
destructor by a status and tracks exactly one release per allocation.
This tests the inputs of the private cases without claiming that the
generic frame or the Rust unwind runtime has been replaced.

The added fixture passed three-arm execution but the first Wasm build
reported `LEAN_CUTPOINT_FAIL` for gc_looks_test_cleanup. Giving each
loop its own helper resolved this. The additional fixture verifies
948 of 1,519 sites and the main replay 2,175 of 2,717. All 38 additional
and 93 main results passed on Wasm.

The independent kmutate run tried 40 changes in each of the nine K
files. The first runner omitted a private helper in four isolated joins.
After fixing their unchanged builds, the scan exposed missing tests for
tied restore serials, spare name storage, nested limits, stale instance
keys, busy clones, extra replacements and log flags. The extra tests
exercise short storage, malformed declarations, before visibility,
slot epochs, release order, counters and the seeded faults. See
[mutation-survivors.tsv](mutation-survivors.tsv) for changes that do
not affect reachable results. The sample is bounded and cannot establish
exhaustive branch coverage.

## Compiler 2f0700f0 and merge 9a723f226

The earlier combined build on 57ddbe47c stopped at tree/batch.lsrk:114
with `LSR0105 type mismatch: expected u64, found GcPoseCount`. Tree now
handles the record. The 140-source core production join built native64
and Wasm with 4,870 of 8,962 sites approved per target. The remaining
4,092 checks stay in the generated code. The group join including
updated Motion and World passed with 2,528 of 4,768 approved on each
target, leaving 2,240. The replay still uses exactly the Motion sampling
body in the checkout. The reference vectors agreed on every track word.
The new compiler allows cross-module calls with plain integer records.
Nested GcOwner and floating-point GcTrack still use the ordered join.

The independent 40-per-file scan was run with 378c10b8. Its survivors
were exercised again with focused tests after extending the suite.
The nine documented equivalent edits include comparing equal ticks,
checking an empty range, and expiring zero log entries. The separate
seeded changes in the normal group check must each fail a K test.
The check runs one mutation at a time alongside the Rust overlay with
separate test programs. Only the scratch directory and immutable K
library are shared.

The observer benchmark was repeated against this production archive
with the same benchmark driver. Each checksum matched. Both paths had
samples above 9 ms on the shared machine, compared with about 1.5 ms
in the faster samples. These timing outliers rule out a useful speed
claim. Storage stayed at 128 bytes for the K loan and 16 bytes plus
112 active bytes for Rust. Raw nanoseconds follow.

```csv
pair,rust_ns,k_ns
0,13764502,1601484
1,11029125,1623918
2,1393562,14757123
3,10829246,1642906
4,1514954,10214694
5,9860382,1617809
6,1611158,11807244
7,1516566,1627533
```

Repeating the Track scan after the floating-point compiler update gave
39 refusals, one equivalent mutation and no timeout. The survivor is
the before-start branch on line 76, as recorded in the ledger.

## Steering audit on 2f0700f0

No production source in the group uses eq_at, Slice[i64] or a large local
array. The only production FixedArray is the 20-byte decimal scratch.
The joined declaration and reference checks passed. The two typed phase
scales and literal endpoints in tracks.lsrk ran on all targets. The
sample request preserves both endpoints exactly, calling the appropriate
field operation only on interior samples. The K specialization supports
float words and packed colour words. The 35 new reference records cover
seven positions on each of five curves. K also decides the duration
and finite-value refusals for the runtime adapter. The game still owns
the finite predicate and generic Lerp implementation.

The packed and host-backed projection tables share one K edit transition.
The host supplies separate birth storage and the last row's static name.
K searches, inserts, replaces, withdraws, repairs a moved slot and
chooses birth and action. The host applies that action to the corresponding
Rust handles. A failed operation on a detached K projection abandons that
candidate. The adapter does not replace arbitrary Data implementations.

A million generated cases per byte entry exposed an empty field name
inside two nested enum fields. Case 497 returned a malformed refusal
with path `item.item` where the Rust oracle returned `item.item.`.
The K node was correct. The Rust bridge had conflated anonymous sequence
children and named fields of length zero. It now uses the parent kind
to append a path component, including an empty field. The expanded run
passed, with 433,341 accepted and 566,659 refused payloads. No platform
math or generated Unicode property table was needed. Names compare raw
validated UTF-8 bytes.

The ProbeScene replay visits the first two Seen entities and a Fragile
third entity, injecting the clone failure before its instance is
installed. A stale birth collides with the next scope only under the
publication-serial seed. All four incremental counters are exercised
with both saturation and checked overflow using the original clean
deltas. The replay compares values, previous values, changes, slots
and pending break publication. Rust exercises the full read graph.
The first Wasm proof failed on the two-declaration retry loop. Listing
the two declarations separately yielded 2,316 of 2,886 approved sites
for the main tests and 1,083 of 1,712 for the fixtures. Both ran in Wasm.

Held uses a local specialization of game/store Indexed, Bands and
PreparedMap and the frame scope users in oracle/spare.lsrk. Only the
fixture's key ranges are represented. Each band retains current size,
high water mark, spare size and pending work. An individual row index
contracts at each removal, while a group's users contract once per
batch. The strict one-quarter threshold makes the last partial band's
extra spawn observable in the later contraction. The seed postpones
settling and charges 1,232 entries on the next spawn. All 84 records
include adds, removals and replay counts at 1,000, 8,000 and 64,000
held entities. The ignored timing case supplies three warmups and nine
spawn/despawn pairs per size. Only work and results are compared.
This specialization does not implement a general ordered map.

The renewed kmutate run on both complete sources rejected all 40 name
faults and 38 of 40 restart faults. Both survivors have explanations
in the ledger. The independent sampling of the other files described
above predates the new track and projection work.

The production group verified 2,536 of 4,788 sites on each target.
The 2,252 residual checks remain active. The observer benchmark on this
archive agreed on all eight checksums at 50,000 restores. The K loan
was 128 bytes and the Rust observer plus state occupied 16 + 112 bytes.
Shared-machine variability prevents a speed conclusion. Times in ns follow.

```csv
pair,rust_ns,k_ns
0,13988929,1500282
1,14500727,1647483
2,13642469,1515996
3,11720754,1489285
4,5820086,1659070
5,10925099,13646835
6,1579291,10585099
7,10577558,1663086
```

## Frames handoff at aa1a78cb3

The newer World and Content sources raised the Looks join to 2,598
approved out of 4,887 sites on native64 and wasm32. The 2,289 residual
checks remain. Frames now owns the immutable token pool and the active
and candidate dependency banks. The Looks test join uses the Reads
recorder and Frames, omitting only the unrelated key encoder. The
counter replay calls gc_frames_charge. A separate refusal test exhausts
the publication log after interning the replacement. The old row and
dependency bank survive, and the extra claim is released. Retrying
installs the pending break, dependencies and before value together.
The main replay now verifies 2,544 of 3,268 sites. This supersedes the
earlier partial fixture integration.

The first run of the bypass harness failed to compile because the
generated ABI wrappers live in the child module ffi. A qualified
reference to the parent selector fixes the missing symbol. While that
failed run drained, its old mutation driver also reported
`assert old in scene` after the source moved to gc_frames_charge.
The new guard mutation targets the checked comparison directly.

The 170-source combined library passed on both targets at aa1a78cb3,
with 5,943 of 10,804 sites approved and 4,861 residual. The group
fixture replay including the Frames handoff verified 1,335 of 2,125
sites. Its 49 cases and the 138 main cases also passed on Wasm.
The merged observer benchmark preserved the checksum and state sizes
in all eight pairs. The timings still vary in both directions.

```csv
pair,rust_ns,k_ns
0,1478680,1524128
1,1391519,8303475
2,11462246,3411632
3,7390093,3063399
4,1418920,4821558
5,7440729,1588164
6,5731935,5983963
7,8281421,1559301
```

The name directory uses three words per live descriptor and six
when the withdrawal-rebuild seed needs spare space. The additional
arithmetic checks request exactly 1,431,655,763 or 715,827,881
descriptors, then one more, without allocating that many. The counter
checks charge one comparison and shift at u64::MAX minus one, then
reject another charge without losing either entry. These assertions
extend the same two fixture cases and run in the focused mutation join.

## Integrated controls

The pinned run passed 887 core cases with 19 ignored and 261 session
cases with none ignored. All 56 targeted faults failed the K checks.
The check also ran the original assertions with each of 18 generated
bindings skipped in isolation. All 16 core and both session controls
failed as required. Skipping hint validation charged 2,016 lookup steps
at 1,000 entities. Skipping birth selection charged 1,016. Both violate
the stock one-step-per-entity bound. This establishes reliance on each
forwarding entry within the mixed implementation. It does not establish
a general type producer for either partial source.

The final name-work scan rejected 40 of 40 mutations including the
new threshold assertions. The generated group ledger accepted the
receipt and contained exactly one row for each of the eleven paths.
The lead remains responsible for publishing the combined receipt.

## Independent rerun from an archive

I extracted e789a238e with git archive and ran the group driver from the
root of that checkout. Its output directory is outside the archive. I
also ran the production build without RUST_TREE, EXACT3_BASE, EXACT3_PIN
or KPORT. The two builds gave byte-identical K joins, native archives
and Wasm modules. Both targets approved 2,601 of 4,895 sites, retaining
2,294 checks each. Linux x86-64 was the available host. No macOS run
is claimed. The group ledger now uses newline counts and the driver
compares every one of them with the current Rust input.

The former observer adapter asserted a zero status for both absent
restore history and a full pending log. These now reconstruct the two
distinct Rust panics. The name projection passes an empty slice to K
for absent work. A seed into absent work returns a refusal. Earlier work
accounting preflighted the combined shift and rebuild charge. The Rust
table increments each comparison as it happens, then charges shifts,
removes the entry and charges a diagnostic rebuild last. A rebuild
overflow therefore leaves the removal visible. The K table now preserves
that order. The new comparison catches both Rust and adapter panics and
reads the surviving counters and entries. It also checks the absent
projection and both restart failures.

A slot above u32::MAX in the name directory could alias a low projection
slot. The projection now compares against live before narrowing for both
statement and withdrawal. The new vectors use slot 1 with live 1, the
sentinel and 2^32. Additional cases exercise owner reconstruction, change
and publication accessors, exact track endpoint requests, the inactive
interpolation weight, printable names, short debug buffers, stale spans
and storage at the rebuild threshold.

The full check from e789a238e passed 138 main cases, 54 fixture cases,
56 targeted fault controls, 887 core tests with 19 ignored, 261 session
tests and all 18 individual adapter bypass controls. The additional
fixture run used `./check.sh test` from a second git archive at
97dd5be15 with LANE, LANE_ROOT, KPORT and EXACT3_BASE unset. It passed
138 main and 58 fixture cases including Wasm, reran the six fixture
mutations, the generator and all seven panic comparisons. I used the
second replay.json fixture object in the full evidence after comparing
the compiler pin and binary hash, the complete production join, native
archive, Wasm library, main K tests and Rust recordings. All were
identical. Hashes of the extracted files and their modes were unchanged
across each invocation. The committed coverage.csv uses wc -l, giving
339 lines at rung 3 and 2,804 at rung 2. PLAN adds eleven final empty
strings when generating the aggregate.

## Mutation follow-up

I ran kmutate on each production file in join with the default seed
and 40 faults per file. Each command tested a copied implementation
joined with its dependencies and the relevant committed vectors through
laser test. The first run reported unresolved changes in tracks.lsrk
at 116, 117 and 127 and in publish.lsrk at 125, 166 and 196. Endpoint
dispatch needed direct assertions even when an interpolator gave the
same result. The packed publication birth and the absent withdrawal
needed checks on the returned action and storage. The new cases refused
those five faults. Returning the u32 sentinel at equality in the slot
check is equivalent, as documented in mutation-survivors.tsv.

The final scans rejected 38 restart, 40 name, 38 limit, 39 track,
39 decision, 38 row, 39 transaction, 39 publication and 40 proof
mutations. This is 350 of 360 with ten equivalent survivors and no
timeouts. Counts use the replacement 40-fault passes for tracks and
publish. I checked the scanned source and boundary inputs against the
checkout and matched every surviving edit with the TSV. The two final
publication assertions extend an existing case. The 58-case fixture
rerun passed native, ASan/UBSan, Pilot, Wasm and all six fixture fault
controls. Its serialized receipt matches the archived replay.

The combined 170-source join passed on both targets with 5,946 of
10,812 sites approved and 4,866 remaining. The group ledger generator
accepted the current evidence and all eleven owned paths exactly once.

## Independent audit follow-up

The pre-fix inputs at 3450a6a8f exposed the wrong history and phase
answers and the reserve panic. The nonmonotone test failed on all three
execution arms. After correcting that result I changed the floor guard
to strict comparison in scratch. Of four observer cases, the capacity
case failed. I then checked both inputs against Rust through Observer.
See [AUDIT-RESPONSE](AUDIT-RESPONSE.md) for all nine independent edits.

The key difference between the two directory implementations is
ownership of text. A packed projection owns its copy. Its u32 loans
bound the count and total bytes, and insertion can shift all following
bytes. The native directory borrows each static string. The K search
state takes eight u64 words. On a 64-bit host a descriptor takes 24
bytes. A move copies the suffix of descriptors and never reads the
characters of unrelated names. A key longer than one K slice is lent
in windows. The offset advances without charging another probe.
Reserve checks the number of descriptors against the host allocation
limit before requesting storage. Tests of the large bounds use virtual
positions and short windows without multi-gigabyte allocations.

A debug sample first forms a 16-bit fixed point time. A nonpositive
phase casts to zero. A very large phase saturates at u64::MAX. No
addition can overflow at zero elapsed. For elapsed ticks from 1 to
u32::MAX, any phase near 2^48 is integral in f32. Its sum with elapsed
is exact in f64 near the boundary. This makes the comparison against
2^48 exact at the crossing. Mode 4 is reserved for release builds.
The native request and the private scalar reader both report overflow.

A Held map takes six u32 header words and two bitmaps. At 64,000
keys the harness reserves two 4,008-word maps, eight words for the
singleton and 251 bands of 22 words. This is 13,546 words or 54,184
bytes. The allocation includes the possible next spawn. Tests compare
the observed logical replay counts. The use of bitmaps means a dense
settlement copies words, while the work counter charges live members.
This is a fixed extent membership specialization. The measured Rust
latencies and physical memory of a generic store do not transfer to it.

The final per-file kmutate passes rejected 38 restart, 40 packed name,
39 wide directory, 38 limit, 40 track, 39 decision, 38 row,
39 transaction, 39 projection, 40 proof and 36 spare mutations.
The directory scan initially reported one survivor and the spare scan
four. The equality paths and settlement invariant are documented in
mutation-survivors.tsv. I compared the actual source passed to each
scan with the checked-in source and checked the surviving edits by
file, line and both spellings. The eleven samples span compiler updates
3 and 4. A replacement track scan after propagating the scalar overflow
flag replaces an earlier 39 of 40 sample. The earlier equivalent entry
remains documented.

## Verification on compiler 9d7587d8

The native64 and wasm32 builds each approve 2,909 of 5,465 sites.
The 2,556 residual checks stay enabled. Filtering by the 136 functions
declared in Looks gives 536 retained sites per target, up from 440 in
the previous group archive. There are 288 arithmetic checks, 235 bounds
checks, nine slice checks, two division checks and two call preconditions.
The two division sites both halve a search size with the constant 2.
The call sites in gc_looks_sample forward to the request and field
helpers. The wide directory accounts for 31 retained sites. Membership
accounts for 62, including bank offsets and bitmap masks.

The 188-source combined core build also passed both targets with
6,463 of 11,696 sites approved and 5,233 retained. I compared the
separate group build with RUST_TREE, EXACT3_BASE, EXACT3_PIN and KPORT
unset to the full group build. The joined K, native archive and Wasm
module matched byte for byte. The compiler reproducers for game value
operations and Data dispatch still fail at the same lines as before.

The separate observer benchmark on this compiler ran eight alternating
pairs of 50,000 restores. Every checksum was 1,250,025,000. The median
Rust time was 1.558 ms and K took 1.664 ms. The Rust observer uses
16 bytes plus a lazy 112-byte state. K takes one 128-byte loan. The
run is a shared-host baseline. It excludes general frame costs.

| Pair | Rust ns | K ns |
|---|---:|---:|
| 0 | 1540663 | 1692500 |
| 1 | 1531058 | 1725701 |
| 2 | 1563808 | 1667012 |
| 3 | 1560462 | 1644979 |
| 4 | 1557869 | 1640713 |
| 5 | 1604759 | 1708986 |
| 6 | 1558280 | 1641945 |
| 7 | 1552300 | 1660773 |

The full check used one clean git archive of 6ceb72125. It ran with
RUST_TREE set and LANE, LANE_ROOT, KPORT and EXACT3_BASE unset.
The file paths, modes and contents hashed identically before and
afterward. The committed receipt is that run's complete evidence.
The 138 main and 71 fixture cases passed native -O3, ASan/UBSan,
Pilot and Wasm. The generated differential compared nine million
operations. Ten panic results matched. Of 63 targeted controls,
61 change production K and two check ProbeScene's fault switches.
The latter are separate from the two changes to the production
increment and birth logic. All nine independent audit edits were
also refused by name on the final sources.

The original core tests passed 887 cases with 19 ignored. The session
consumer passed 261 with none ignored. All 16 core and two session
binding bypasses failed their original tests. A separate inventory
check verified all 11 paths against GROUPS.tsv, the lead's inventory,
the pinned Rust sources and the port-wide CSVs. The lead's aggregate
validator stopped on Delivery's Update 3 receipt as described in
NOTES.md. No sibling files or validator changes are included here.

## Final audit at 49a000de2

The new review verified all claims. Its clean run had 2,933 approvals
out of 5,502 sites per target. The last group archive had been joined
against earlier siblings. The current build adds a shared native log
search and checked serial arithmetic. Its two targets each approve
2,938 of 5,511 sites with 2,573 checks retained. In the 139 Looks
functions, the verifier leaves 540 sites active. The four additional
sites concern midpoint arithmetic and advancing past a probe.
Midpoints use first + (end - first) / 2 after checking the range.
A resumed range is nonempty, so the successor of its midpoint is at
most end. K tests use the last valid u64 position and reject a
reversed range and resumption of an empty range.

The log probe now decides the first entry after a reader's serial or
the first one retained at presentation begin. Looks and publication
rows have different Rust types. The adapter lends the serial at the
requested position and applies the returned cut. No extra serial
array is built. The differential generator checks one million sorted
logs, including duplicate serials, empty logs and upper-range values.
It compares both partitions with Rust's partition_point as used by
both original implementations. It checks cursor and increment results
on the same iterations. These four comparisons use a second generator
so the old nine input streams and their counts stay reproducible.

The overflow witness at a8dbc66a4 passed in the Rust reference.
The old adapter exited 101 because it returned false instead of
panicking for since = u64::MAX - 1. The check now runs both that
input and u64::MAX, plus the last valid cursor u64::MAX - 2. A
cleared reader returns early even when adding two would overflow.
The game workspace checks overflow in all profiles. The separate
fixed-point phase calculation remains debug-only.

The wide-name comparison reserves a zero-filled UTF-8 string and
writes only the suffix. This avoids populating a four-GiB vector
with nonzero characters. Linux reported a 1,536 KiB maximum resident
set for the isolated comparison and 1,048,670 minor faults. This
measurement is specific to the host's lazy zero pages. The test
still needs more than four GiB of virtual address space. The native
comparison uses the unmodified adapter, including its u32::MAX window
and the generated ABI length conversion. A successful lookup and two
different misses have identical first windows. The continuation must
distinguish the three outcomes without charging a second probe.

The updated observer benchmark ran eight alternating pairs of 50,000
restores and each checksum was 1,250,025,000. The Rust observer and
active state total 16 + 112 bytes. K borrows 128 bytes. Rust's median
was 1.589 ms and K's was 4.272 ms. Both paths show large outliers
on this shared host. The benchmark exercises the observer alone.

| Pair | Rust ns | K ns |
|---|---:|---:|
| 0 | 1443677 | 3760737 |
| 1 | 1698800 | 5214809 |
| 2 | 1436357 | 7274021 |
| 3 | 1387543 | 1734644 |
| 4 | 7417516 | 4782280 |
| 5 | 4418674 | 1871319 |
| 6 | 1479611 | 4851573 |
| 7 | 4423081 | 1866171 |

The separate mutation pass on compiler 9d7587d8 used 40 edits per
file and seed 1. I ran disjoint file lists through oracle/scan.py,
then regenerated the final results for log_window after removing an
unused wrapping mode. Each unchanged copy had to pass before seeding.
The scan started with previously harvested main cases. I compared
their test bodies and vectors byte for byte with this run's fresh
harvest. The report collector rebuilt each dependency and case join,
verified it against the actual scan input, and compared the production
source with the scanned copy. I also compared each TSV source line
with the checkout. The report excludes durations and retains hashes
of the ordered results. Each of the 14 surviving edits matches an
explanation. There were no timeouts. The 11 earlier files reproduced
their prior 426 of 440 result and log_window refused all 40.

The combined 190-source library passed both native64 and wasm32 on
49a000de2 plus the Looks changes. Each target approved 6,552 of 11,869
sites, leaving 5,317 checks. The group build without RUST_TREE,
EXACT3_BASE, EXACT3_PIN or KPORT yielded the same K, static library
and Wasm bytes as the full archive.

The final group check used one clean archive of 5bf3ad863 with
LANE, LANE_ROOT, KPORT and EXACT3_BASE unset. Before and after hashes
of the extracted paths, modes and contents were identical. The driver
regenerated 810 primary records, 18 private records from 20 tests,
84 spare observations and the two mismatch diagnostics. All 138 main
and 77 fixture cases passed native -O3, ASan/UBSan, Pilot and Wasm.
The 12 panic comparisons and 13 million generated comparisons agreed.
Of 82 targeted controls, 80 change production and two test ProbeScene
fixture switches. Every control failed its target as expected.

The Rust overlay passed 887 core tests with 19 ignored and 261
session tests with none ignored. All 18 core and two session bypasses
failed their selected tests. The individual aggregate ledger on this
integration revision accepts the complete Looks ledger, including
the two partial files and the seven replayed test files. The earlier
Delivery pin failure is resolved. No file outside Looks was changed
by this group in the repository.

## Update 6 at b6a8643bd

The unchanged baseline on compiler 335a4d4504eec71fe52b2eec6c4cfcbad0c7b039
is in commit 09fce6f742. Its 3,146 approvals out of 5,948 sites on
each target include dependencies. It passed the 138 main and 77
fixture replays, 13 million generated comparisons, twelve panic
comparisons, 82 targeted controls and twenty binding bypasses. The
original suites passed 887 Core tests with 19 ignored and 261 Session
tests with none ignored. The check now ties the shared executable to
compiler-pin and fingerprints the Lean checker too. K_PIN=stale
failed before compilation with "stale compiler revision for shared
installation". A separate compiler installation can use its own pin.

### Live rows

In [lifecycle.lsrk](lifecycle.lsrk), the K row contains the birth,
last change and scope. The emitted bindings replace those fields in
the integrated Row. A Deref in the scratch adapter lets the original
fault injection mutate the same changed field. One K operation stamps
claims and another reads them by epoch. The right adjacent owner has
priority even with an empty scope. K chooses the buffer operation
and commits the next metadata with an exchange request. All 32 buffer
and 128 commit flag combinations have K assertions. An additional
unoptimized local run passed all 186 Core unit tests after this change.
The named operation feature cannot store a different game implementation
in each erased row. The open type remains a real boundary, illustrated
by [the rejected field](repro/looks-value.lsrk). A per-game producer
would also have to handle clone and release side effects and unwind
ordering. The integrated Indexed store remains Rust work.

The main production build uses PLAN's common join. A separate two-module
test imports all three public records directly, including the nested
scope. An editable local record array and views of a record arena gave
LSR0107. The test edits a record before storing it in a fixed array.
The ABI also supports read-only record slices from the caller. The
adapter still supplies capacity. Its source grew to include explicit
payload moves and the Python routing needed to keep every test intact.

### Publication

[declaration.lsrk](declaration.lsrk) compares preorder nodes, tags,
IDs and the exact field and type name bytes. Serializing only a wire
shape loses names. The comparison ignores capacities, retired tags,
the planned bit and the default encoder as Rust does. The same row
loan builds the field path. The path builder retains the dot before a
nested empty field. Pending sets and withdrawals now use K descriptors,
a retained-name counter and a u64 consumption cursor with bounded
read windows. Action 3 invalidates the batch. The Rust bridge retains
the static names and Rc values and executes the typed transfers.

The reader comparison uses the unmodified Hud game and a custom
decoder that needs 17 bytes for a 16-byte publication. One in four
inputs deliberately matches its declaration. Other inputs draw from
the generated schema stream. The comparison checks all error bytes
against the original read_publication. The error wrapper comes from K,
while the type's Debug and decoder's Display still come from Rust.
The arbitrary return type in [the decoder](repro/publish-data.lsrk)
is still unsupported. This keeps publish.rs partial. No test establishes
support for an individual declaration larger than u32 slice extents.

### Mutations and misses

The per-file audit in [mutation-scan.json](mutation-scan.json) carries
forward 427 refusals and 13 equivalent edits for eleven unchanged files
from 9d7587d8. The collector compared the hashes of all eleven sources,
their actual test joins and the primary vectors. It checks survivor
identities against the TSV. The three changed files ran on 335a4d45.
The first declaration pass missed the root member flag. A nonempty
root name now exposes that fault. The first publication pass missed
the priority of invalid state over a full log and a forced move from
an unused descriptor after an absent withdrawal. Both are now checked
in the K replay. The final counts were 40/40 refused for lifecycle,
39/40 for declaration and 39/40 for publish. The two remaining edits
are equivalent, as explained in [the TSV](mutation-survivors.tsv).
No sample timed out. The mixed-pin total is 545 refused and 15
equivalent out of 560.

### Observer baseline

Eight optimized alternating pairs each performed 50,000 restores.
Both paths produced 1,250,025,000. Measured sizes were 112 bytes of
Rust state and 16 bytes for the observer, and 128 bytes in K. The
paired median K minus Rust time was 239,274 ns. This measures the
observer calls only. It excludes allocation overhead, the integrated
frame and the publication buffers. The measurement ran on a shared
machine and makes no claim about whole-game performance.

```csv
pair,rust_ns,k_ns
0,1415215,1735636
1,1560272,1785060
2,1427353,1681064
3,1423236,1748544
4,1508966,1650709
5,1448144,1679862
6,1448054,1653792
7,1427343,1674173
```

### Final check and limitations

The [group evidence](evidence.json) is from the Core archive at
cc4317946b with LANE, LANE_ROOT, KPORT and EXACT3_BASE unset. The
first post-change process at e23f915aa1 was stopped after its
17 million comparisons when the independent sweep exposed two
projection gaps. The rerun includes both new vectors and a further
million reader diagnostics. All 18 million generated comparisons,
twelve refusal comparisons and the wide native case agreed. The
primary vectors and generated test bodies were byte-identical to
those used to collect the mutation samples. The native and Wasm
production builds approved 3,176 of 5,996 sites apiece. The build
without the Rust tree had the same static archive, Wasm and K bytes.

The separate module test passed on three arms. The main 138 cases
and 87 fixture cases passed on all three arms and Wasm. The generated
tests are native comparisons with Rust. Only the replay cases run on
Wasm. The two profiles cover different inputs and are counted separately.

The unmodified parent build failed on its GcProgress probe before
compilation. The isolated declaration referenced an unknown GcStatus
and the probe expected the old diagnostic. The lead has the request
in NOTES.md. Direct Lean verification and release builds of the
unchanged 202-source production join passed on both targets with
6,845 of 12,458 sites approved and 5,613 retained. The Wasm module
was 815,776 bytes. The parent command remains a failed check.

The unoptimized bypass run rejected all ten new omissions. A separate
offline, locked cargo check in release mode passed for Core and
Session with the generated adapter. It checks release-only branches
for compilation. All full suite counts below use the optimized
development profile with debug assertions.

Core passed 887 tests with 19 ignored. Session passed 261 with none
ignored. The driver rejected 28 Core and two Session bypasses. The
82 main and twelve fixture-stage negative controls all failed their
target, including two ProbeScene test switches. The private oracle
produced 18 records from 20 tests. The main and Held streams supplied
810 and 84 records. File hashes for the extracted Core archive were
unchanged after the check. The lead's individual aggregate ledger
accepted all eleven rows with the newline convention. The two
production rows remain partial at rung 2 because arbitrary typed
operations and storage still run in Rust.

## Update 7 and the independent review of 549c1a092f

The clean run used a detached local checkout of
9b6a48c5f768ca884986ef7bbd905b7cf85c9da6. It was invoked outside
looks with the lane variables and EXACT3_BASE unset. RUST_TREE pointed
to the pinned Exact3 sources. The harness writes only to scratch.
For an offline K build, a second invocation also unset RUST_TREE and
EXACT3_PIN. The ordinary, standalone and benchmark builds produced
identical joined source, native archive and Wasm bytes.

| Input or output | SHA-256 |
|---|---|
| Compiler 3214567e49a7c269f30b969994aa3e2fde1541a2 | 186e554daaeb9cffe1b709dc592352acc1be75ccd4596d87d33afccf681a7d35 |
| Lean checker | c52a0e6653b9522effddb5976a53fd4ef0169dc253524d4fca76f24b6ba811ea |
| looks.lsrk | ac62b66a7d92fb1749577388958baadc6a15fa65faee2e9b7f43c6d40d6d23d1 |
| liblooks.a | b2683f624e065a85473580b6bc4fd8da090e9532bd4887e393cba3063cdd9781 |
| looks.wasm | d00eab9ba0e7961b533944460371a00dc7a79c3583c60ab0d6dd01576f2121f6 |

Production verification approved 3,495 of 6,489 sites with 2,994
residual checks on each target. The join now includes the current
Game Data prelude, gd_traverse, shared arguments and seven providers
for look values, lifetimes, declarations and instance keys. The first
trial without shared arguments failed the missing-function assertion
for gc_args_admit, gc_args_copy, gc_args_insert, gc_args_new and
gc_args_preview. Including all shared files also pulled in gd_describe
from outside the standalone subset. Selecting just the required
providers resolved both failures. The lead supplies the full set in
the combined build.

### Probe order and observer provenance

The independent observation about log probes exposed a checked
arithmetic difference at a seeded limit. With 1, 2, 3, 4 and MAX,
expiry at 5 visited index 4 in K and panicked. Rust visited 2, 3,
3 and 2, returning 3. At 6 Rust visits index 4 and panics. The
new test failed before the change, then all five log boundary cases
passed. The generated differential now records each Rust probe
index and checks each K request before comparing the cut.

The M3 audit edit made the new test fail on all three native arms
while five other observer boundary tests passed. The clean six passed.
The original Rust observer and the adapted implementation now agree
also on a panic after third-slot expiry and a successful restore just
above the floor. The shadow-answer control passes ordinary comparisons
and fails the query challenge. In a separate scratch copy the shadow
adapter was installed as the actual candidate. The same driver stopped
with exit 101 from candidate challenge. This tests that a deliberately
correct Rust fallback cannot supply the observer answer undetected.

### Closed look and publication history

A u32 game supplies the same word to an instance and a publication.
The specialization is valid only for this coupled producer and its
single immutable name. The K store owns a scoped canonical key, a
retained declaration, a slot, up to three distinct immutable payloads
and log claims. Equality and plain clone dispatch through the shared
K providers. Replacement moves current to before. A retained equal
declaration hides before. The projection reads the checked value
and holds its own claim over removal until the next log read.
Final retirement checks for outstanding claims before releasing the key.
All arenas are local to the call. A failed call discards the candidate
and the caller must ignore the output. There is no cross-call handle.

The original Rust Sim produces six observations per step in scalar.txt.
The 16 steps include no declaration, repeated values, two consecutive
changes, zero, u32::MAX, withdrawals and reinsertion. A zero payload
quota refuses insertion. A one-slot quota accepts the first value.
A separate K test refuses a short output and a word above u32::MAX.
Generic erasure and type-specific Data and game operations are still
partial. The repro files still fail with the recorded diagnostics.

The first scalar sweep showed that carrying both the log value and
a log claim could mask an omitted clone. Only a withdrawal marker
survives outside the claim now. Skipping the clone and ignoring a
failed prepare both fail the updated sweep. The final samples reject
38 of 40 restart edits, all 40 log edits and 31 of 40 scalar edits.
The remaining 12 sample sets were retained with their own compiler
identities after matching their production, test and vector digests.
Across the fifteen sources 576 of 600 were refused. No sample timed
out. The TSV also keeps equivalences from earlier sweeps.

### Observer baseline

The two optimized implementations alternate order for 50,000 restores.
Every arm checked the same checksum of 1,250,025,000. The measured
state sizes were 112 bytes plus the 16-byte observer in Rust and
128 bytes in K. The timings include generated binding calls and
shared machine scheduling. These samples do not predict frame cost.

| Pair | Rust ns | K ns |
|---:|---:|---:|
| 0 | 1276777 | 3506134 |
| 1 | 3181016 | 3355388 |
| 2 | 1466162 | 6431897 |
| 3 | 4540267 | 1422455 |
| 4 | 1481955 | 2707465 |
| 5 | 1300763 | 6903725 |
| 6 | 1386582 | 1315024 |
| 7 | 1214333 | 4460507 |

Median times were 1,426,372 ns for Rust and 3,430,761 ns for K.
The median paired difference was 1,727,433.5 ns.

### Integrated build

The parent check.sh build passed the transitive record probe and
verified all 244 sources with 7,439 of 13,366 sites approved and
5,927 residual on each target. Its 608,408-byte Wasm module exported
882 public functions. The parent provider check matched its vendored
Base files to snapshot 007 and its current Game Data pair to the
provider. The separate offline npm check passed 22 tests, issue
formatting and 2,305 references across 337 LLP documents.

### Clean checkout results

The run on Rust 1.100.1 and Bun 1.4.5 reproduced 810 primary records,
18 private records from 20 tests, 84 Held observations and 16 scalar
presentations. The graph test passed. The 138 main and 91 fixture
cases passed optimized native, ASan/UBSan, Pilot and Wasm. Fourteen
panic and state comparisons matched. The generated differential
matched 18 million operations, including 433,341 accepted and
566,659 refused payloads. The separate wide name reached 4,294,967,297
bytes with three lookups and four probes.

All 83 main edits including the two fixture switches and all 14
fixture-stage production edits failed their targeted tests. The
original Core suite passed 887 cases with 19 ignored. Session passed
261 with none ignored. All 30 binding bypasses and the observer
answer substitution failed their selected original tests. The
standalone shadow Rust adapter was rejected as required.

The before and after file hashes of the checked Core tree matched
and git status remained clean. The receipt passed the parent pin and
binary digest validator. The individual aggregate ledger accepted
all eleven rows with one owner each. The two open rows still require
game-specific providers as listed in NOTES.md and coverage.csv.

## Shared interfaces at aa4e82d684

The first compilation needed additional dependencies for Content and
World. The group now uses the lead's wire provider, registration, call,
rebuild and argument modules. The join uses shared.with_meter to take
GsPresentWork once. The shared modules are loaded with the same
shared.internal projection as the Core join. The independent K test
programs also use the published definitions.

### Look operations

The closed u32 program now pins its instance key twice for the
declaration and directory. It compares the claims before borrowing the
token. The prepared banks hold the slot and version through settlement.
An unchanged or replaced value keeps that directory entry. Withdrawal
removes it before releasing the slot. The five optional counters are
observable. An early mutation of the copy counter passed while only
lookups and replay counts were exposed. The test now compares all five.

In the live game a generic Track can contain any Copy type implementing
Lerp, including types without a static lifetime. The overlay supplies
conversion methods on the actual built-in implementations. No type
guess based on size or name is needed. It passes disjoint element
slices for interpolation after the original endpoint decision and one
easing operation. The components derive passes a track prefix to the
shared deadline rule. Zero ticks, overflow, absent boxes and empty
track lists have distinct test inputs. A storage bound makes failure
during prefix construction testable. The one-million-case differential
uses the original public math and Track implementations.

### Publication operations

The typed graph accepts leaf tags 0 through 10 and arrays (13 plus
length and leaf). The scratch adapter converts concrete values to bits,
loans exact storage and converts the reader's result back to the
registered type. The K writer owns NaN normalization. K distinguishes
short input, invalid bool and trailing bytes with their original offsets.
The independent Rust differential checks raw input and canonical output
in both directions. The original Hud assertions detect a missing call
and a substituted result independently for encoding and decoding.

These paths do not erase the open game interface. The word buffer
cannot loan an arbitrary game value, manage its aliases or reproduce
an arbitrary destructor. Custom comparison, deadline and interpolation
implementations require game code. The directory lacks the live
Indexed neighbor and failure operations. Shape equality does not imply
the same custom Data decoder. See [the requests](NOTES.md#for-the-lead)
for these two remaining partial rows.

### Verification and attempted faults

The clean run used 6b87f7257b. The Rust-free build and benchmark used
the same library. All three builds produced byte-identical artifacts.

| Artifact | Bytes | SHA-256 |
| --- | ---: | --- |
| looks.lsrk | 601879 | 24d4f2c74f6c6a8cf5237102cef340953da18ccf22368ea2da2d59ebcd891b8f |
| liblooks.a | 362290 | a4648720a31cf6d3c95dc6538105307d62f2d273f3a9922a1a83abd60959789c |
| looks.wasm | 327990 | edc170c8662ddc0c3b392561acc7b7501928dccae291a3ca420590b6be91f657 |

Both target checks approved 4,418 of 8,451 sites. The benchmark ran
eight pairs of 50,000 restores. Median totals were 3,364,566 ns Rust
and 2,523,272.5 ns K. The median paired K minus Rust delta was
+164,842.5 ns on this shared machine. Both states occupied 128 bytes
including the Rust observer. The timing is too variable to rank them.

Only the three changed implementation files were swept. Seed 1 refused
38/40 dispatch, 32/40 scalar and 37/40 codec edits, with no timeouts.
An invalid scalar tag initially survived because the array open event
caught a bad graph independently. A scalar test now detects that fault.
The retained equivalent changes are explained per site in
[the survivor table](mutation-survivors.tsv). Including unchanged
receipts, the report covers 652 refusals and 28 equivalents in 680
attempts. The driver checks source, test and vector digests before reuse.

The aggregate provider check failed before compilation because Core
and Data have different records and test snapshots. Running the lead's
oracle/build.sh independently checked the current sources on both
targets, with 8,870 of 16,124 sites approved and all 903 public
functions exported on Wasm. That result leaves the provider check open.

The clean check used 6b87f7257be457d666dfefebbfe2d90b8094b842.
Its tracked sources were unchanged after the run. The main 138 cases
and 97 fixtures passed on all three arms and Wasm. The import test
also passed on all three arms. The 810 vectors, 20 private tests,
14 panic cases and 22 million generated entry comparisons passed.
All 83 targeted faults and 14 fixture faults were caught. The original
Core suite passed 887 with 19 ignored. Session passed 261 with none
ignored. The suites caught all 39 bypass and answer substitutions,
including both directions of the codec, interpolation and deadlines.
The ledger and offline repository checks passed.

The first focused overlay failed to compile because the array method
was spelled as_mut_flattened. It was corrected to as_flattened_mut.
I stopped the first clean check during the fixture fault tests after
finding the missing invalid scalar assertion. The full result above
is the fresh run with that assertion.

## Shared projection at 9103dc16d5

The two changes are b15caa81e3 for looks.rs and a5622e1795 for
publish.rs. The group imports the lead's projection through the
Core source join. The native owner uses the sibling generated by
projection_provider. Both paths use the same GcProjection roots and
GcProjectionCell arenas. The combined build uses the original
directory decision once. The native owner builder rejected executable
dependencies. A cell slice also failed with LSR1003 on the bool
field. The native bridge transfers a header or cell as nine words
when copying a committed projection between owners.

The current root is readable until the candidate seals. Only matching
removals need a static name before retirement. Sets use their committed
slot. The shared provider expects a sealed name list, while the game
can first publish a static string in a later frame. The bridge registers
each distinct spelling at first use and retains it for the life of
that projection. K reserves one extra name per pending operation and
accepts one new ordinal at a time. This can consume more memory than
the live name set. The shared u32 arena bounds the registration and
the log. K selects the new live and logged payload slots before old
loans are released. A clone copies the committed cells and retains the
corresponding immutable values.

An open game's Indexed operations, key and value loans, custom
comparisons, Lerp, Drop, Data and lazy shape functions still require
game-specific code. An immutable key alone cannot carry the referenced
Publish object across reads. Neither production row advances. See
[the interface requests](NOTES.md#for-the-lead).

### Projection checks

The original and adapted games run 64 presentations with five names,
including an empty string and a multibyte name. They read each saved
clone in reverse order after all presentations. The first version
using present left a skipped prepare undetected. Using present_all
repeats the preparation on the proof clone. Each of the 15 owner
methods now has a skipped call and a separate substituted answer.

The initial binary search mutation could loop indefinitely. The new
loop caps iterations at the log length and exits at the first empty
interval. Four further survivors led to explicit malformed header,
cell and extent cases. Only link.lsrk and projection.lsrk were swept
this round. Each refused 40 of 40 edits with seed 1 and no timeout.
The aggregate has 732 refusals and 28 documented equivalents in 760
trials. The unchanged codec test retains its original subset of graph
declarations. The production join and replay use the full provider.

The aggregate build stopped at
`shared/lerp.lsrk differs from its provider`. Game Math added
signed-zero tie handling. The lead's separate build driver stopped at
`Stale sweep for resourcewire: ['shared/data_codec.lsrk']`.
Neither issue belongs to the Looks group. The direct compilation
below checks the combined sources independently of those gates.

### Production and observer measurements

The clean run used a5622e17956c70559183ade1d0d8c90350e02cad.
Both Looks targets passed Lean verification with 5,197 of 9,759 sites
approved. The Rust-free build, benchmark and clean run agreed byte for
byte on the following artifacts.

| Artifact | Bytes | SHA-256 |
| --- | ---: | --- |
| looks.lsrk | 746096 | e72713006edf4b416e99c31319d6ad4848478016a37816e5c9dd0c13f8d4c6c6 |
| liblooks.a | 415376 | 330cfae8c87516647b5547b60cd4764daa4d274fea9a5b4027ffa5b7c0482273 |
| looks.wasm | 387683 | db231feaf959b9b5c1a3b2c6594d39ecef3aa260fee6318a4fccd998dcade16f |
| projection/session.lsrk | 16052 | c465609a19bad010cc32691d983ae03ca27ac31994a8ed9f594e3bc36e9b80d2 |
| libprojection.a | 15536 | bba1e6e3b7da1b3254beafbe5fc9d19c9ee8724acff8380fd468e3fd6945df30 |

Eight optimized pairs used 50,000 restores per sample. Rust used
112 bytes plus a 16-byte observer and K used 128 bytes. Median total
times were 2,333,693 ns in Rust and 2,481,364.5 ns in K. The median
paired K minus Rust delta was +465,319 ns on the shared machine.
These timings cover restart history only.

| Pair | Rust ns | K ns |
| --- | ---: | ---: |
| 0 | 1536426 | 7548540 |
| 1 | 3106843 | 3800835 |
| 2 | 2735986 | 4507196 |
| 3 | 2305811 | 1780372 |
| 4 | 2361575 | 2228835 |
| 5 | 1690948 | 2733894 |
| 6 | 1864478 | 2101124 |
| 7 | 2423879 | 2052851 |

The direct join of 312 sources passed verification and release builds
on native64 and wasm32. Lean approved 9,583 of 17,297 sites on both.
Wasm exported all 933 public functions. I ran the lead's join.py,
verified each target with --lean, built the static library and Wasm,
checked the latter with wasm_exports.mjs and compared the compiler
and checker hashes before and after the builds.

### Clean checkout results

The input tree was byte-identical before and after the full check.
The Core receipt validator accepted the compiler, checker and Exact3
pins. Rust used 1.100.1 and the registration tests used Bun 1.4.5.
The 810 Rust vectors and 18 records from 20 private tests matched.
The three K builds passed the import case, 138 main cases and 101
fixture cases. Wasm passed the 138 and 101 cases. There were 14 panic
cases and 22 million generated comparisons. All 83 targeted mutations
and 14 fixture mutations were detected. The mutation audit and clean
check used identical replay cases.

The original Core suite passed 887 tests with 19 ignored. Session
passed 261 tests with none ignored. The live and cloned observations
matched Rust byte for byte on all 128 reads. Core caught 65 adapter
faults including the 30 owner controls. Session caught two more.
The group ledger and offline repository checks passed. The clean
check's [receipt](evidence.json) includes the generated owner and
trace hashes. The broad provider checks above remain open.

## Segmented instance keys, typed tracks and publication shapes

The integration base was 2eb275736a. The original standalone join
reported nine unresolved functions from Reads and the shared parser.
The expanded join includes the recorder, the Tree API and the Saves
parser with the lead's shared providers. Both name checks remain active.
The original projection provider and the new track and publication
providers use the Looks operations once each in the complete join.
The focused mutation programs obtain the corresponding siblings from
track_provider and pubshape_provider.

### Instance keys and tracks at 8c9f1140bb

K compares a complete scope and key through gc_pieces_order and
gc_pieces_compare. Native comparisons capture the two Rc loans under
separate serials issued by one non-rewinding thread-local counter.
The short first page fits on the stack. The remainder uses 4,096-byte
buffers. K consumes the channel length, name and ordinal across pages
and ignores bytes after a valid ordinal. The test game compares
equal, shorter, extended and changed keys with channels up to 9,392
bytes. The K checks also split within the four-byte length. Capture
per comparison incurs extra copying. Sharing one capture across
original rows, proof copies and logs needs a common owner token.

The generated Math hooks flatten the six registered types and nested
arrays and reconstruct typed outputs. The count comes from the type.
The shared TrackValue provider checks the target before committing any
new field. It supplies the replacement phase, start, duration and
both value loans. Rust retains open game operations and their ordering.
A release sample outside the debug arithmetic range uses the prior
wrapping request. The first scalar adapter build produced E0308 when
assigning into a mutable reference. The conversion now dereferences
the scalar destination.

### Publication shapes at 514c67ea56

The declaration input contains the game's wire encoding plus separate
field, variant and type name streams. The K graph keeps those names.
A declaration's shape offset serves as a local description node.
The generic custom decoder occupies slot one. Numeric and boolean
primitives and their fixed arrays occupy slots 2 through 23. Different
custom bodies still depend on the caller's concrete T. The binding
does not identify arbitrary game callbacks by itself.

The shared directory stores a separate declaration number on each
immutable projected Publish. It checks shape equality even for equal
bytes and preserves old declarations across replacement. The typed
sidecar supplies its named Shape and checks the K wire export. On a
read, the caller can request a type that was never published. The
adapter rebinds the directory in a detached copy, preserving ordinals,
then lends the selected value to the returned decoder operation.
This costs a graph copy per present and per successful name lookup.
A build-generated manifest would avoid the copies. Absence bypasses
both the requested shape and its decoder. The first adapter compile
required Eq on the declaration input because Publish derives Eq. The
manual equality operation still controls observable comparisons.

### Mutation findings and rerun

The first segmented sweep exposed ten missing cases. The new tests
cover stale pages, early truncation, an incorrect channel and a
256-byte length whose high byte matters. A middle page is necessary
to distinguish addition from subtraction at a nonzero page origin.
The last run caught all 40 segmented edits. Dispatch refused 37 of
40 edits. The private box ID travels unchanged on both sides of the
comparison. The Still and Tracks rules never read the Fragile rule
counter. The finite predicate reads only the descriptor kind and
count. The [survivor table](mutation-survivors.tsv) records those
equivalences separately.

I stopped an early catalog scan to include the full-directory case.
The first completed scan caught 38 of 40. Two edits survived. Reading
the fault selector instead of the name lookup result can alias two
names with an identical shape and decoder. Removing the declaration
failure check can incorrectly charge a name probe. The added case
binds a second spelling twice and checks the comparison count across
a bad wire tag. I stopped the first clean check after the 108 fixture
cases passed and repeated it at b98099527a with the new regression.
The intervening merge of 6af607bf61 changed no Core source.

### Production artifacts and observer measurement

Native64 and wasm32 passed the Looks Lean checks at 6,306 of 11,520
sites. The final clean build, Rust-free build and observer benchmark
had identical artifacts.

| Artifact | Bytes | SHA-256 |
| --- | ---: | --- |
| looks.lsrk | 961891 | 390fe18cc2045dec80e57f7aca903d8975b4db270a7de39cd837613cde73e8c9 |
| liblooks.a | 488446 | c71891b09922e4e69af7af24d2db3c624e5678aec1e1123bec73dbb16f7bfdc8 |
| looks.wasm | 448049 | eccc1f894c3a4b73637b00f9747ff975e4e5c8a11484b05c4ad31b25958952d8 |
| projection/session.lsrk | 16052 | c465609a19bad010cc32691d983ae03ca27ac31994a8ed9f594e3bc36e9b80d2 |
| libprojection.a | 15536 | bba1e6e3b7da1b3254beafbe5fc9d19c9ee8724acff8380fd468e3fd6945df30 |

For eight pairs of 50,000 restores, the median total time was
2,411,970.5 ns in Rust and 4,242,283.5 ns in K. The median paired
K minus Rust delta was +1,886,202 ns. The times varied on this
shared machine. State occupied 128 bytes on each side including
the Rust observer. The benchmark measures restart history only.

| Pair | Rust ns | K ns |
| --- | ---: | ---: |
| 0 | 1355796 | 5386616 |
| 1 | 5199976 | 1771970 |
| 2 | 1077838 | 4731372 |
| 3 | 4097021 | 1928384 |
| 4 | 1483697 | 5917543 |
| 5 | 3340244 | 4573566 |
| 6 | 1371919 | 3911001 |
| 7 | 5246767 | 1975045 |

The catalog rerun caught 40 of 40 mutations. The three edited K
sources rejected 117 of 120, with no timeouts. Including unchanged
receipts, [the report](mutation-scan.json) covers 811 refusals
and 29 equivalents in 840 edits. The isolated test cases use the
same main replay suffix as the clean checkout. The report checks
the production and individual test inputs before reusing prior runs.

The lead's complete production build passed with 385 joined sources
on native64 and wasm32. Both approved 11,655 of 20,865 sites and
Wasm exported all 1,022 public functions. Core's imported Wasm tests
matched 288 Rust observations for pieces, 360 for tracks and 65 for
publication shapes. The shared lerp provider matched Game Math and
the resourcewire sweep verified 40 of 40. This resolves the two
integration failures reported in the preceding run.

### Final clean check

The full run used b98099527a2981af38a1495bc73fdde9dd9864d7 with
Rust 1.100.1, Bun 1.4.5 and compiler 3214567e. The source tree was
byte-identical before and after the check. The lead's receipt validator
accepted the Exact3 and compiler pins and both executable hashes.
The [receipt](evidence.json) also matches the generated owner, both
trace outputs, clean fixture program, replay and production library.

The three K builds passed the import case, 138 main cases and 109
fixtures. Both case sets passed on Wasm. All 810 vectors, 20 private
tests with 18 records, 14 panic checks and 22 million generated
comparisons passed. The full check detected 83 targeted mutations and
14 fixture faults. The 64 live observations and 64 reverse-order
snapshot reads agreed byte for byte with Rust. Core passed 887 tests
with 19 ignored. Session passed all 261. The suites and trace caught
103 binding faults, 101 in Core and two in Session. The trace alone
checks 35 bindings before and after dispatch. The ledger and offline
repository checks passed.

Neither partial file advances. The public Rc loans, game callbacks,
shared Indexed lifetime and release behavior, custom Data operations
and original Shape metadata still require the interfaces described
in [For the lead](NOTES.md#for-the-lead).
