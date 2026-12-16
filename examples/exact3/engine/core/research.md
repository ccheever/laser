# Exact core lead findings

## Scope and ownership

The lead assignment covers one common file, group A and storage. The plan
partitions 94 paths across 15 groups. Shared declarations alone leave
the corresponding implementations partial. The integration experiment
replaces three modules plus the binary record and keyed index parts of
a fourth in a disposable copy. The rest of the session
and the other groups are still Rust. No dependency crate was ported
locally. There are no normal Rust dependencies in exact-core.

The viewport uses a dense row-major product of the two active axes.
Each axis numbers its sticky prefix first and the remainder of the
visible range second, omitting overlap. A retained coordinate translates
to the old dense index. Scanning the new and then old images gives
ordered arrivals and departures without a tree. The owner grows its
live and staging areas before publishing. K can copy a retained batch
and clone the map independently. A logical copy limit is checked before
allocation. Version exhaustion publishes the new ranges and cells
before returning a resource fault. ID exhaustion leaves the prior
visible ranges, removes departed cells and preserves arrivals only
up to the failed increment. K stores that sparse result as ordered
coordinate and ID pairs. The private oracle compiles the unchanged
Rust module with a same-scope test driver to seed both counters. It
compares 80 steps including clones, retries and later departures.
Native staging has a u32 word-count limit and the Wasm trace uses
fixed backing. This keeps the implementation partial.

A sparse two-level column uses stable indices and an internal discarded
page chain. The allocator's own meta pages are sequential. The slot undo
arena holds preimages once per turn and watermark. Rewind restores
the prior marks, page lengths and heads in reverse order. Membership,
removal epochs, the released mount stack and generation retirement are
distinct. The column specializes a value to a u64 word or pool handle.
It cannot give Rust's stable borrowed addresses for arbitrary T. The
session writer still has to interleave this undo log with the other
groups. The integration build continues to use the Rust allocator.

Table callbacks edit private snapshots. K publishes the snapshot once
in debug and supplies constant zeros in release. The compiled release
caller omits the counter field. Action faults retain names in a byte
arena and decode their payload identity through the evaluator. K checks
the incoming UTF-8. New text code was unnecessary. The vendored base
text file is byte-identical to `base/snapshot/002/text.lsrk`.

## Evidence and limits

The vector generator links the unmodified crate before K is built.
It parses the two window cases and 21 counter fields at the pin. It
adds malformed ranges, extreme IDs, sticky intersections, boundary
values, cancellation and seeded histories. Replay compares the complete
ordered word stream including failed steps. There is no digest in the
differential comparison. The first 15 bits of a packed trace word can
represent a small scalar. A separate range packs small coordinates.
Other words retain all eight bytes. The paired timing alone uses a
checksum.

| Family | Inputs |
|---|---:|
| Window construction and ranges | 4,104 |
| Viewport steps in 68 traces | 4,109 |
| Ordered viewport output words | 1,366,339 |
| Private counter exhaustion steps | 80 |
| Paged column commands | 2,064 |
| Sparse debug page operations and rows | 13 and 1,344 |
| Allocator snapshots and rows | 39 and 3,328 |
| Allocation, retirement, rollback and ack commands | 654 |
| Table snapshots in each of debug and release | 105 |
| Number bit patterns | 4,107 |
| Action error and name cases | 240 |

An earlier native join passed 53 tests on each of optimized native, forced
checks with ASan and UBSan, and Pilot. This includes the two tests
in the copied base helper. All 33 edits compiled, then failed their
named test. The verification counts are 575 approved and 476 residual
on native and 81 approved and 82 residual on the portable join.
Residual guards remain live. Lean acceptance does not prove equivalence.

The generated native ABI and Node Wasm both matched the window and
number vectors. Wasm uses fixed 1,024-word live and 5,120-word staging
buffers. Its slice kernel comes from the same functions by changing
the backing parameter type and reserve operation. This scope excludes
dynamic name ownership and slot arenas. Allocation, private marks,
and misuse have separate K probes where the public
oracle cannot supply them. Session traces expose mount and host number
through reader snapshots. The selected slot_identity subsequences do
not exhaust that file or the unassigned test groups.

## Authoring

The first join used compiler `af0e038d40604495d1dd9d5f1d0fccee0baa4487`.
Update 1, `dc92ac9bdf9c69cb80b57c2959c232341494323a`, permits native
integer-only records from a declaration module. It cannot remove a join
here. The shared types include booleans, nested records and sums. Many
functions also exchange those records. The action and slot payloads
use tags with separately stored fields. Returning records through a
persistent owner binding required scalar projections. The freestanding
C build lacks the arena runtime. The lane blocker log has small
reproducers, including the old Pilot discrepancy on small arena budgets.

One replay test exhausted Pilot fuel. Dividing the same 68 histories
into 32 tests preserved every word and passed. Hoisting a record-field
bound into a local fixed a Lean cutpoint error. Using underscores in
file stems avoided a generated C identifier containing a hyphen.
The mutation runner requires a successful control build for each
family and the named failing test after each edit.

## One timing observation

`./check.sh bench` ran `sticky-window-1024` once after the rule change.
A 100,000 by 100 grid has one sticky row and column. Each quartet of
10 by 5 windows includes a row advance, a column advance and an
unchanged frame. The harness runs optimized Rust and K over the same
input words. K crosses the binding once for the 1,024-step batch.
The Rust control repeats the original. The two outer positions alternate.
This is one shared-host observation. No speed claim follows.

~~~csv
pair,rust_ns,k_ns,control_ns
0,658398,396455,650005
1,652929,394181,652789
2,650886,389825,647611
3,652979,399980,639870
4,640060,412659,649064
5,648903,386259,656024
6,655222,394622,647652
7,647231,407051,639680
8,647552,394131,649434
9,654501,395543,671747
10,637366,412929,642834
11,642704,395914,645708
12,645739,393791,650015
~~~

Both paths returned `803910397516123414`. The separate single-threaded
linker probe counted 3,058 Rust requests with 4,064 requested bytes
live at peak and two K requests with 4,096 bytes at peak. Both ended
at zero live bytes. This counts malloc, calloc, realloc and free during
the workload. It excludes stack and inline storage, allocator overhead,
the input allocation and temporary old storage during reallocation.

## Adapter experiment

The adapter links generated no_std bindings as a separate library so
that exact-core keeps its unsafe-code ban. The original source tree and
test files stay unchanged. A temporary copy swaps the implementations
of Window2D, TableWork, VM action, BinaryCodec and RecordView. For the closure-shaped TableWork
interface the Rust Cell holds an opaque array between calls. K decodes,
publishes and reads the counts. The released Rust API still needs its
owned strings and delta vectors, so the adapter copies K's result bytes
and pairs into those types. The viewport binding uses a private session
and RefCell. Its Rust auto traits and debug formatting can differ from
the original. It is scaffolding for the named suites.

A copied window may be at 0..0 on both axes with live sticky cells
after a scroll. Replaying only that range on a newly opened owner
would leave the map empty. The adapter now explicitly restores the map
and then the IDs. Its separate clone probe compares four snapshots,
16 further steps and 256 cell lookups with unmodified Rust.

The primary suites exercise the Rust interface in debug. The passing
core suite reaches K scroll, held bits and counter publication. The
passing SDUI host suite reaches counter publication through CoreSession.
The profile records entry counts per package. It does not show that
every method or release configuration was exercised. In particular,
the original core-eval and core-data suites pass without entering those
profiled K exports. That is why the host suite matters. The plan tests
exercise action faults too, but the full plan suite has a census failure.

The compiler that builds the detached harness must match the one
that built exact-core. Resolving rustc in scratch selected 1.93.1 and
led to E0514 and E0282 in the first range trial. The scripts now ask
rustup in the pinned workspace for rustc 1.100.1. In an exploratory
layout run, concurrent builds for two scratch workspaces shared a
target directory. Rustdoc could not find the exact_core crate (E0463).
Serial execution resolved that error. An earlier live edit of the
adapter driver also produced a shell syntax error at `do` after the
Cargo commands. The clean invocation uses the committed script throughout.

## Stock controls

The pinned core release test reports `CoreSession: 1552 > 1512 bytes`.
LayoutSeam measured 128 bytes against 96 in the same diagnostic. The
debug suite passes. No size threshold or struct in Rust was changed.

The core-plan census computes 83 apps, 103 plans and 16 fixtures against
81, 101 and 16 stored at the pin. The stock and adapted candidate ledgers
both hash to
`7158f7fd9ec1f0291dd2eee8151f9d7bc5ff4577443726eaf55cad303ecdc904`.
The fixture lists and ledger were left intact.

## Interpreting profiles

The first complete serial package run recorded seven calls to K scroll in the
core tests and 40,670 counter publications in the SDUI host tests.
Subsequent host runs reported 40,674 and 40,656. The tests can run concurrently
inside each package. Use the profiles to establish execution. The
counters are unsuitable for comparing work or timing across runs.
The full ordered differential uses exact values independently.

| Adapter suite | Passed | Failed | Ignored |
|---|---:|---:|---:|
| exact-core | 233 | 0 | 0 |
| exact-sdui-host | 17 | 0 | 0 |
| exact-core-eval | 25 | 0 | 0 |
| exact-core-data | 10 | 0 | 0 |
| exact-core-http | 6 | 1 | 0 |
| exact-core-layout | 122 | 2 | 1 |
| exact-core-plan | 457 | 1 | 0 |

The initial adapter join received 143 approved and 92 residual sites.
The nonzero overall exit includes supplementary and stock failures.
The full failing assertion text is in [evidence.json](evidence.json).

Both remaining control suites reproduced the adapter failures on stock
Rust. HTTP extra_linear_row_work observed (2, 4, 0, 1) against
(2, 10, 0, 1). The layout census has no place for
`LayoutJob::txn_set_text_style`. The long ASCII run observed two
65,544-byte allocations against three expected. No assertion, count
or test selection in the integrated suites was changed. The stock
layout control targets those two failing tests explicitly.

## Import experiments at dc92ac9b and 378c10b8

The schema probe preserved every field and tried each of the 80 record
bodies as a public declaration. 29 passed and 51 were rejected. Both
consumers constructed all 29 and checked every field. The four-module
graph passed all three arms and Lean approved 58 of 58 sites.

`CoreSlotId`, `CoreRange`, `CoreSpan`, `CoreText`, `CoreProgress`, `CoreRevision`, `CoreDedupStamp`, `CoreLimits`, `CoreCellId`, `CoreVmBudget`, `CoreConstraints`, `CoreRect`, `CoreMeasurement`, `CoreEdges`, `CoreTableCounters`, `CoreCellCoord`, `CoreViewportCellId`, `CoreHeads`, `CoreTableDesc`, `CoreSubArenaId`, `CoreTextFace`, `CoreBodyFont`, `CoreStylePropId`, `CorePointFrame`, `CorePaintSide`, `CoreTypographyRows`, `CoreDriverStats`, `CoreLayoutCounters`, `CoreCounters`.

Generate a native sibling from the frozen source as described in PLAN.md.
The other shapes contain boolean, nested or tagged fields. A record
argument or result still prevents a call across modules. Explicit
target builds reject imports even for a flat signature. The full
crate keeps its single join. See the minimal cases under Friction.
The repeat on compiler `378c10b84def2dd2baa2c8a5c6f9fd7d15c7f5fe`
also accepted exactly 29 records and approved 58 of 58 import sites.
The public callers still cannot pass or return records and an explicit
target still requires a standalone file.

The new compiler enforces small arena byte budgets in all three builds.
A one-byte arena refused a u64 and an eight-byte arena accepted exactly
one. The production join passed under Rust toolchain 1.100.1 in the
lane environment. The compiler's unknown-call check found no missing
callee in this join. Core had no entry in the coordinator's list of
silent defects.

## Storage

K holds a word or a typed-owner index at each slot. A 16-cell page
reservation stops at the injected page refusal. The full-slot native
replay compares all 524,328 bytes, including held values and slot reuse
at 65,536. The 256-slot trace, private saturation case and the
2,730 and 2,731-slot threshold inputs run on all three arms. Each
threshold input checks both a live and an emptied pool. Releasing an empty large pool discards logical cells.
A contiguous backing allocation can persist until owner destruction.

A directory branch uses 16 direct u32 edges in place of a packed mask
and child vector. Each operation reserves at most eighteen spare nodes
before writing. Shared roots copy the affected path. The ascending
iterator and descending release cursor each need 241 words at most.
The oracle compares 96 keys and the original 2,000 keys on all arms,
including snapshots, release order and every sixteenth exclusive-node
yield. The private oracle records a checkpoint
synchronously. Scheduling of an actual async destructor remains open.

The ordered map uses AVL rotations over one-based node indices. Both
insert and delete split a shared path, including any shared rotation
pivots. An absent erase performs no writes. The native oracle checks
balance at all 4,000 steps. Its copy experiment reports 10 and 14 new
nodes at 1,000 and 16,000 keys versus 1,000 and 16,000 when rebuilt.
The short range test originally caught a strict-bound mutation only
through the copy count. Adding each snapshot's least key as a lower
bound makes the range comparison itself sensitive to exclusion.

Wire fields keep the common descriptor and value records. Validation
checks all padding and gaps, tags, lengths, offsets, identifiers, Boolean
bytes and UTF-8 before lending a view. Decode increments the debug count
only after successful publication. The 55,946-byte trace includes the
matching but unaligned descriptor and record from shipped_ir.

The index uses a session-seeded 64-bit mixer and compares full key bytes
in collision chains. Removal moves the last entry into the vacated
position to preserve subsequent probe counts. A snapshot retains a
reference to each bucket head. This adds a traversal at clone time.
Erasure recycles key blocks and row offsets. The table stores fixed
strides, so alignment applies to offsets. The K compiler cannot express
the original borrow of a physically aligned row. See BLOCKERS.md.

Seventeen storage tests passed on all three builds and 37 mutations failed
their designated tests. The emitted bindings matched 2,506,631 bytes
across short and long traces. Lean approved 564 of 1,054 storage replay
sites. That native production join of A and storage approved
430 of 861 after the counter change. A first version of the row replay failed the Lean cutpoint
check. Moving one row's probe to a separate helper passed with the
same field, byte, offset and count comparisons.

The byte budget change in 378c10b8 allowed targeted refusal tests for
all six storage modules. One decoder case fills a two-element arena
with a marker and the first of two new fields, then checks that the
failed second append removes only the first new field. After removing
the marker the same input fits. Both under-rollback and over-rollback
edits fail that test.


## Integrated binary record slice

The ABI takes integer lanes for the field descriptors and a payload
loan for bytes and UTF-8. Encoding first asks K for the required size,
then lets K fill the caller's buffer. Validation returns the body's start
for a borrowed view. Field offsets address the original immutable input.
The scratch Rust interface reconstructs Rust values, including the safe
UTF-8 conversion, from K's returned bits and spans. Its ABI buffers and
the extra sizing call can change allocation costs.

A scratch run of the original shipped_ir tests passed 12 of 12. The
profile recorded 18 K encode calls, eight validations and 62 decodes.
The borrowed field entry had no hits there. A separate layout_seam run
passed 25 of 25 with 15 K field reads, three validations and two encodes.
The expanded bridge had 212 approved sites and 176 residual. Only the
binary-record portion of codec.rs uses this adapter. The file-wide
claim remains partial at rung 2.


The codec-enabled adapter passed all 233 original core tests and all
17 SDUI host tests in a separate run. The latter exercised the counter
publisher 40,677 times and recorded zero codec hits. After adding sparse
window restoration, the probe also preserved a coordinate zero and a
partial clone while a retry shrank the copied map. All 39 window2d,
shipped_ir and layout_seam tests then passed together. Lean approved
234 of 431 sites in this bridge. The earlier timing sample predates
the counter exhaustion changes.

## Additional mutation survey

The new survey driver regenerates the same Rust input sets as the
ordinary check. It uses each module's K tests and relevant replay
subset. For the viewport, this is the range and exhaustion sets and
the first trace chunk. For the pool it includes both retention cases.
For table counters all 21 generated changes failed.

The initial types survey rejected 39 of 40 changes. Replacing the
conjunction in the fault decoder precondition with a disjunction
admitted out-of-range values. The ordinary round trip covered only
legal codes. The new negative harness passes 0 and 35 and checks for
a specific precondition violation from Pilot and status 4 from both
native executables. Both invalid values ran to completion with the
weakened precondition. The normal check and the survey now enforce
this boundary.

The expanded slot survey initially accepted six changes. A two-record
undo budget distinguishes failing to save the mount stack from failing
to save the released row. The tests inspect heads before rewind, then
check both rows after rewind. The new tests also check the membership
predicates and precedence of saturation over an invalid mount stack.
All 40 sampled faults were refused on the next run.

The directory survey originally missed seven faults. The replay modified
all leaves before releasing a snapshot. Sharing only a root, releasing
the copy first and inspecting the exact payload and checkpoint on the
next call covered the shared release branch. A directory with link
storage for exactly one reservation exposes a refused removal. All 40
sampled changes then failed.

A column mutant dropped the only progress operation in a growth loop.
Both native arms ran indefinitely. The same growth now uses the exact
range of missing directory entries. Another edit made rollback pop
an empty arena forever. A nonempty preceding page exposes the extra
pop as a wrong length and checks that the old value survives. The
original empty case remains. The keyed index now tests byte capacity
at u32 saturation without allocating a four GiB arena. The collision
tests cover an empty key and two prefixes, a middle removal and
uncharged probes with counters disabled. See [the survivor list](mutation-survivors.tsv)
for equivalent changes.

## Slot state comparison

The session oracle now also runs the operation sequence in the Rust
debug build. It checks for byte identity with the release trace before
replay. The [packer](oracle/slot_images.py) checks each public debug
image against the format of the pinned implementation. The native K
test compares all six heads, each allocated page's length and every
row in slot order. It checks stack cells even when the slot is free.
A waiting row carries the removal epoch and queue link. These fields
stay observable across rollback when no create call follows the failed
turn. No simulated Rust journal is involved.

The focused replay passed eight tests on all three builds. The 39
images have 3,328 rows. The tests still exercise a dedicated K undo
log. They do not establish that a whole K session restores independent
state in the right order across a failed turn.

The second index run rejected 38 of 40 sampled changes after testing
a failed single-key removal. The two remaining edits have no observable
effect. The action survey now inspects the unused fault payload and
arity fields for every input and rejected 40 of 40. The additional
wire tests admit a full 65,535-field descriptor and reject widened
ordinals and invalid arena spans. A focused three-arm check passed
all five wire tests, four table tests and five pool tests. One ordered
map mutant recycled retained descendants and timed out after 60 seconds.
The cost replay now checks the count of exclusively held nodes before
dropping the second tree. A timeout earns no rejection credit.

The native owner build needs a literal viewport. Sharing the free
constructor passed ordinary tests but the exported owner build refused
it. The native test join now appends a private inspection method to
the window owner before the next file. The production join omits it.
The exported bridge built and the initial twelve window tests passed
on all three arms with that arrangement.

The full owner probe also checks both reverse-delta bounds, the
coordinates of arrivals and departures, and a failed clone when the
destination already has one word. The next window pass added exact
staging capacity and a retry after a failed sparse map reservation.
All fourteen focused tests passed per build. Four axis comparisons
survive at equality because the two formulas coincide there.

A slot undo step now consumes a bounded suffix and reports records
completed and still pending. Both an exhausted budget and a savepoint
can stop the operation. The session replay pauses after one record
of each cancelled allocation and resumes before comparing the public
debug image. All nine focused tests passed per build. The private step
test also stops after removing the page and before restoring the
heads, a state the enclosing session must keep unpublished.


## Native paged word pool

The exported K owner uses the existing handle operations. The caller
owns one reference per token, chooses a fresh pool id and releases any
typed payload returned as a word. The native binding exposes the actual
page counts. A focused replay passed 28 tests per arm, including a
256-slot trace through the owner. The native ABI also matched the
65,536-slot Rust trace. The replay verified 715 of 1,227 sites and
the isolated paged source verified 21 of 39. The latter projects
the constants and column read result from the shared declarations
because this emitter rejects unrelated allocation helpers.

Both Rust threshold inputs took 2,736 K cells and eleven data blocks
with directory capacity sixteen. A live pool kept all of them. After
the last release, calling `give_back` at 2,730 issued slots retained
the allocation and the native retirement iterator took eleven steps.
At 2,731 slots the same call removed all blocks, first-page capacity
and directory capacity. This demonstrates physical return for a native
word pool. Destruction of arbitrary typed values still needs its owner.

The wire and window storage surveys each refused 40 of 40 changes.
The repeated ordered survey refused 39 with one equivalent and no
timeout. The slot tail test fills a 208-byte log before saving the
previous queue tail. It checks refusal, two no-op cleanup steps at
the exact mark, rollback and retry. All ten slot tests passed on each
arm. A forced final-row overflow now exercises the byte table's checked
end offset before growth. Popping an empty free stack has no effect
under the arena contract. See [the survivor log](mutation-survivors.tsv).

## Window baseline after the sparse retry change

The 15 December 10:09 UTC run of `./check.sh bench` on 378c10b8
returned checksum 803910397516123414. The three load averages were
164.74, 137.38 and 112.63. Several control samples exceeded four
milliseconds. This is too noisy to infer a speedup. The heap probe
again observed 3,058 requests and 4,064 peak bytes in Rust, two
requests and 4,096 peak bytes in K, and zero residual bytes in both.

~~~csv
pair,rust_ns,k_ns,control_ns
0,957648,672740,1020171
1,1061283,750076,1223045
2,4225933,4118893,1010547
3,1064738,769135,1070927
4,915835,3813154,1044107
5,1074563,3817019,1019901
6,998148,3968276,1087392
7,1068704,3996739,1020031
8,947171,813541,4120785
9,2113392,754262,4130339
10,1039931,776746,4131601
11,4155477,779961,1027562
12,1067002,781573,4150450
~~~

## Sparse debug rows

The private debug iterator visits every row of a reserved page, even
when the cell is empty. It skips a discarded page. The K iterator
resumes at a logical slot, skips absent pages and maps each result
through the directory. Thirteen operations produced 1,344 Rust row
observations, including the last slot, a hole spanning over a thousand
pages, a stale write, two discards of the same page and reuse of its
backing cells. The seven focused column tests passed on each arm. The
private Rust module is compiled directly from its original path. Its
journal parameter has an uninhabited type shared with the storage
harness. Public session vectors still come from the actual Rust crate.

## Keyed index through the session adapter

The second generated owner keeps each forest together. Rust carries
a root id and a reference to the generated session. A value edit in
K first separates any shared chain and returns the exclusive entry
number and old value. The Rust caller borrows the word in its wrapper.
The wrapper writes the word back through that number before the next
operation on the root, including clone and release. Sibling snapshots
may grow either arena in the meantime. Nothing retains a pointer into
the arena. A focused K test exercised such a loan on all three builds,
including release and reuse of a sibling root. The bridge verified
155 of 311 sites.

In a scratch workspace the library, columns, keyed_receipts,
order_allocation, shipped_ir and slot_identity suites passed all 125
tests. Generated code counted 198 opens, 591 snapshots, 789 releases,
25,954 lookups, 12,265 inserts, 18,201 edits or erases and 11,434
publications. The original forced-collision test exercised the negative
control twice. That control reads only the first word in the bucket.
These cases never called the public operations counter.

The binding uses a contiguous owner. The paged emitter rejected the
u32 link arena. The ordinary emitter accepted slice arguments after
the nested store was split into flat counters and the methods returned
scalar results. The infallible Rust edit and clone signatures still
cannot return an allocation error. The wrapper panics if those calls
fail. ByteTable keeps its aligned storage in Rust in this experiment.
The codec row stays partial at rung 2.

The additional debug counter probe compared 12 byte strings ranging
from empty to 4,097 bytes. It compared counters after each insert,
duplicate, lookup, erase, miss and mutable loan. An original Rust
lookup visits the same probes as its private value edit. Editing the
borrowed word while deleting the same key in the snapshot produced
independent results. Work matched Rust at every comparison and ended
at 29,748 on the edited index and 14,874 on the snapshot. The repeated
index survey again left only the two documented equivalent edits.

## Reserve only the changed cells

For a dense move the intersection of two active axes contains the sticky
prefix and the intersection of their suffixes. Multiplying the two axis
lengths gives the number of IDs to keep. For a sparse map after a failed
ID increment the old visibility is stale, so K tests the retained keys
instead. The reservation is the next count plus two words per arrival
and departure. A nine-cell move with six retained IDs now fits 21 words,
down from 45. With 20 words it refuses before changing state. A retry
fits the exact buffer and consumes the last three available IDs.

A focused join passed 71 tests per arm and both native and Wasm replay
of 4,109 steps and 1,366,339 words. The verified native join approved
761 sites with 497 residual and portable approved 84 with 87 residual.
The sticky-window-1024 workload kept the same checksum, 803910397516123414,
and heap request totals, 3,058 and two. Peak bytes were 4,064 and 4,096
with zero residual in each case. The shared-host load averages were
166.16, 160.25 and 138.45 at 10:25 UTC.

~~~csv
pair,rust_ns,k_ns,control_ns
0,1200562,904848,1205018
1,1199981,897347,1197007
2,1202995,895674,1191629
3,1228884,900221,1196636
4,1194162,901053,1196716
5,1204357,899931,1190116
6,1191569,904507,1184628
7,1201854,905579,1194893
8,1192109,901954,1192620
9,1212490,897937,1189325
10,1200653,912870,1193792
11,1209376,926981,1219050
12,1201003,912409,1210096
~~~

## Storage after the exclusive entry change

The separate storage run passed 29 tests on each arm and rejected
51 named mutations. This includes removing the exclusive entry
number from a successful edit. The native replay matched 2,506,631
distinct input bytes. The replay join verified 720 sites with 514
remaining checks. The page probe still retained eleven blocks and
then returned all eleven on opposite sides of the Rust threshold.


## Sparse departure after ID exhaustion

The first staging survey showed that the counter trace never attempted
a successful move which removed a cell from a sparse map. Replacing the
sparse ID read with the dense offset survived that trace. Each private
Rust history now shrinks to the common rectangle. It can then report a
departure without asking for another ID. This brings the trace from
72 to 80 steps. The focused test rejected the wrong offset. A separate
probe now distinguishes the u32 maximum cell count, which exceeds the
staging budget, from an unrepresentable cell count. The strict bound
mutation failed the new probe. A binary-search comparison survived
because the preceding equality branch has already returned the ID.

## Completed mutation survey at 25a55b165

The last sample for each of 15 implementation files contains 581
edits. K rejected 572 and the remaining nine are equivalent. No final
sample timed out. I checked the source lines of every sampled edit
against this checkout. The survey took up to 40 edits per file under
378c10b8. Each implementation rerun used `kmutate` with one job and
a 120-second deadline. The earlier table counter run used the default
deadline and tried all 21 edits. See [the survivor log](mutation-survivors.tsv)
for the reasons, including three axis equalities from older samples.

| K implementation | Tried | Rejected | Equivalent |
|---|---:|---:|---:|
| types | 40 | 40 | 0 |
| lead/action | 40 | 40 | 0 |
| lead/action_bits | 40 | 40 | 0 |
| lead/column | 40 | 38 | 2 |
| lead/slot | 40 | 40 | 0 |
| lead/table_work | 21 | 21 | 0 |
| lead/window2d | 40 | 38 | 2 |
| lead/window_storage | 40 | 40 | 0 |
| storage/directory | 40 | 40 | 0 |
| storage/index | 40 | 38 | 2 |
| storage/ordered | 40 | 39 | 1 |
| storage/shared | 40 | 39 | 1 |
| storage/table | 40 | 39 | 1 |
| storage/wire | 40 | 40 | 0 |
| storage/word_pool | 40 | 40 | 0 |

The survey reports accepted edits as survivors even when the two
programs agree on all possible inputs. The standard gate separately
requires every named mutation to fail a specific test and rejects
fuel exhaustion as evidence.


## Full directory replay

The 122,016-byte Rust directory input now runs through the three K
builds as well as the generated native binding. In isolation all four
tests including the budget probes passed in 252.85 seconds on the shared
host. This long replay checks both roots after the alternating updates
and removals. During release it compares both the payloads and every
checkpoint marker before verifying that all nodes are available again.
The short 96-key input remains the per-mutation control.

## Native harness portability

A trial linking the profiling runtime at the final Rust link reported
an undefined reference to `atexit`. The driver now asks Clang for a
relocatable instrumented object before linking the Rust binaries. This
removes the Linux archive path. The generated index probe still recorded
87 calls to the work counter through the compiler wrapper. All Rust
binary vectors and bounds were byte-identical after switching to the
portable argument array in the harvest script. Linux paired checksums
and the heap totals were unchanged. The Darwin path uses the system
profiler through xcrun when necessary and skips the GNU linker heap
probe. I have only exercised the Linux path.

## Integrated index profile

The first combined run with the keyed index adapter at 34d412c92 passed
233 core tests and 17 SDUI host tests. Generated C recorded 590 root
opens, 5,135 snapshots, 5,725 releases, 25,954 lookups, 37,248 inserts,
47,216 edits or erases and 13,450 completed loans in core. The forced
collision control read the first entry twice. The SDUI suite hit the
table counter publisher 40,676 times and made no index calls. This
validates use in core while leaving the codec file partial. The
standalone counter probe is separate from the Cargo profiles.

## Fonts, range and face

The style range works on a packed u64. Units occupy the high half,
so the sign bit can denote the only expected failure. Magnitude is
tested after binary32 multiplication. The initial loops divided the
length in their bounds, which failed the Lean cutpoint check even
with three matching runs. Naming the count before the loop retained
all comparisons and passed. On the first slice both targets approved
55 sites with 11 residual. The native and Wasm runs matched the
5,640 size bytes, 1,440 product bytes and 2,048 face bytes. The
short-buffer probe compares all ten sentinel bytes after refusal.
The mutation survey rejected 25 of 27 range and 40 of 40 face edits.
See mutation-survivors.tsv for the two equivalent bound checks.

The Rust bridge copies up to nine bytes from a stack buffer into
the caller's Vec. Both kernels are allocation free. The first
instrumented core suite called all five replacements. The SDUI host
suite did not call them. The 186 hello tests from exact-core-plan
reached the size, points, em and wire size operations. A passing
suite alone gives no execution count. Timings for these kernels
have not been measured separately.

### Named styles and transforms

Schema projections are immutable and include the pinned build script's
control metrics. The oracle reads Cargo's reported build output and
checks the bytes against K. It also checks base 005's Unicode tables
against all Rust scalar values. The named style uses the same operation
order at both outer segments and on the interior. Each body knot and
its adjacent floats are in the replay. The full 1/64 grid runs in
the original layout suite through the adapter. The Rust style object
still stores the link and tracks the boxes that depend on the body.
The K transform borrows explicit scratch and returns the used prefix.
The borrowed case needs no scratch. In this experiment a nonempty
owned transform can require a second pass in the adapter.

The nine tests approved 232 sites with 98 guards on both targets
and rejected 24 named mutations. The schema survey refused both
edits. The named survey accepted the two equivalent comparisons
described in mutation-survivors.tsv. The K-only expression probe
reported "index a named slice" on direct indexing of a byte literal.
A local binding works. Adding the new base snapshot also exposed
an ambiguous mutation selector for the face capacity check. The
selector now includes the refusal code.

### Literal readers, style installation and dynamic font state

The decimal code is the base 005 snapshot. Four additional files
(fields, radix, ascii and number) supply conversion, including the
long decimal path. Imports are resolved by the same module join that
rejects duplicate names. Rounding happens in K, before projection to
the Rust variant. The mutation campaign found untested long exponents
and ratios, and the corpus now includes both.

For marks, page reservation may leave a zero suffix when a later
journal reservation fails. The visible page list and undo prefix must
stay unchanged. The K replay compares page and bit order through
forward and reverse operations. A separate budget test enforces
atomic growth. For typography, inheritance writes a candidate that
the caller may discard after refusal. Sorted extension insertion can
therefore expose earlier changes inside a failed candidate. The tests
distinguish this case from replacing an existing entry at capacity.

The Rust oracle copies private methods at the pin into a scratch
module and supplies the fields they read. A missing Copy derive on
the text container initially gave E0507 at own_weight. The fixture
now has the Rust receiver semantics. The full overlay runs against
the original ComputedStyle. The kernel cannot hold the product
function table as a record. The compiler rejects the field type at
line two of the reproducer in BLOCKERS.md. The overlay still uses
the original Baked trait there.

The combined 20-test replay rejected 67 seeded faults. In the
independent mutation survey, changing the rollback condition to
include equality could pop an empty arena indefinitely. A new
nonempty prefix check observes the lost word or page before the
empty test. Each mutation fails on all three arms. Replacing the
reader's bit loop by ctz64 also makes a broken page scan fail
immediately. A separate three-test replay rejected that mutation
and both rollback changes. All three are in the next full gate.

### Compiler change during the fonts gate

At 2f0700f0 the full join reported "joined.function 233 failed Lean
cutpoint check". This was core_byte_table_encode_delta. The first
report used an index into the free function list, omitting methods.
The diagnostic now reads certification_details. The storage replay
gave the same failure at function 126. Naming the width and body
offset or using an absolute loop bound did not resolve it. Splitting
out the fallible growth step as core_delta_reserve preserved the same
failed-push rollback and passed both verifies. The helper also keeps
the index lookup and publication work separate. The combined unit
including the first order predicates approved 1020 sites.

A reader mutation also removed one page too many when all physical
pages were in use. The earlier vectors had unused space. The new
two-page fixture rejected that mutation on all arms with an attempted
read at index 2 of length 2.

### Order

The oracle loaded the original private keeps method from splices.rs.
A 108-turn trace kept the prior order alive across each edit, including
the rejected lists. The replay matched each current and previous id,
the record stream, its size and the inserted-child comparison count.
The focused survey additionally needed rotation shapes. Distinct AVL
trees can produce identical output while diverging in height. Direct
tests now check both single and double rotations and boundary splits.

The counted tree keeps a single directory per version for logical
block ids and slot locators. A directory leaf with reference count
one can still have a shared ancestor. Check the entire path before
editing a block in place. The candidate must retain a separate root
until the last fallible edit. K stores 34 entries per block including
a header. It does not expose a borrowed Rust Ref or shrink partially
empty physical pages. The 14-step limits replay, 215-step tree replay
and tiny-budget retry all passed three arms. Lean approved 204 sites
in the tree trace, with 242 residual.

The allocation sweep in order_allocation.rs refuses requests through
a Rust GlobalAlloc, including shrinking reallocation. At 2f0700f0 a
K arena test grew to 2048 u64s while a counting global allocator
recorded zero requests. The generated runtime uses malloc and realloc.
This prevents replacing the original allocator in the integration
sweep. Keep the predicate adapter narrow and report K budget tests
separately. A caller-selectable allocator could preserve that test.
The first focused splice survey also exposed a nonterminating end
mutation. Require a positive remainder before yielding a leaf suffix.
The same mutant now fails at the core_rope_remainder precondition.

The private storage tests distinguish live nodes, issued slots and
the backing capacity. Saving two lengths before a turn lets the
tree reclaim every new block and directory slot once that turn is
discarded. Rewind checks both free lists before popping. A separate
version that still uses the suffix refuses the rewind. Only a paged
backend can establish whether the allocator sees the returned bytes.

Published rope roots count incoming references in their own arena.
A scratch Rust include constructs a shared 127-node tree and polls
the original private async drop. K releases the same 64 unique nodes,
yields and then skips the surviving half. Dropping that half releases
63 nodes without another yield. Optimized native, sanitizer and Pilot
passed the four-word vector. Lean approved 55 sites with 48 residual.
All five seeded changes were refused. The session still has to call
the three root walks and retire the arena at a safe point. Shared
identity runs can keep the earlier allocations alive indefinitely.

### Style

K stores one inverse entry per selector predicate. Lookup partitions
the sorted input keys and compares only subscribed conjunctions.
An attribute edit can decide which predicates would change without
copying every old attribute. The new value becomes visible only after
a successful insert. The selector and inline replay inspects row
order and private allocation failures.

The cascade uses an iterative path through custom property references.
Every token on a cycle is invalid before the first fallback outside
the cycle. An early eight-draw mutation test missed the parent lookup.
A dedicated inherited reference now catches that mutation. The debug
comparison counts come from the K merge sort and searches and need
not equal Rust's unstable sort counts. The original work-bound test
passes in the integration overlay.

Splitting the cascade at selection, application and deferred lengths
resolved two Lean cutpoint failures. Its temporary 232-word style
is a space tradeoff. Draft arrays support constant-time property
access and the exact binary32 font words, while Rust's retained box
is limited to 384 bytes. Session storage and product callback ownership
remain separate. No end-to-end K session measurement follows from
the adapter timings. A missing font calculation makes K request the
winning expression and parent size. A later call can rebuild the
draft from the answer.

The style wire replay includes a million generated arguments per
public decode mode. It compares refusal class and all reconstructed
bytes. One boundary missed by conventional pixel inputs was a binary32
product of exactly 8388608. At scale 0x3f800347 a width of 0x4afff973
would lose a bit on division after rounding. K must preserve the
original width at that threshold. The new case rejects a strict
greater-than comparison there.

## Completion tickets and turn clocks

A refused subscription can be observed through a status handle after
its ticket slot has already been reused. A retained ticket preimage
needs its own reference to the cell. The cancellation test releases
the old ticket, installs another class in its slot, then rolls both
actions back and checks the retained handle's value and exact final
reclaim count. Issuing the first ticket on a page also needs a
preimage when the later status allocation fails.

A separate Rust probe links the shipped schedule subject to the same
debug libraries as Cargo's integration test. The model checks the
Rust subject first. The K script then observes each step, including
the proposed writes that a commit refusal discards. There are 14
scripts and 142 steps in total. This uses the finite fixture semantics
of model/src/fixtures.rs and model/src/protocol.rs for the seven
cases in the core suite. The K fixture state covers the posted call,
transport bindings, capabilities, scalar cells and revision. It does
not supply a general implementation of exact-model.

The end of the last retained splice can be edited inside a scope.
Recording just the number of splice batches loses the length of that
suffix. On the other hand, when an entire additional splice is
popped, its last edit may use the last unit of the cleanup budget.
The batch itself is still removed in that step and final reset waits
for more budget. Rust and K agree over 28 adjacent budget values.

## Geometry

Three boundary mistakes were visible only with the extra probes.
A signed-zero inset took the refusal branch because the raw word
exceeded the positive maximum. Two parent errors could cancel in a
test that counted refusals. A recursive call with a depth limit of
one could exhaust either the first or the second frame with the same
eventual fault. The new cases check signed zero, a tree with one of
the offending parents removed, and an empty return allowance with
one step left.

Repeated line counts can overflow 64 bits before clamping. In the
freestanding build even a guarded product led clang to emit a call
to __multi3, unavailable there. Accumulating selected powers of two
preserves the error and the original count. The widest line is
updated before counting, as in the source. Normal single lines
need one addition.

The constant table, decoded layout and stack all use word offsets.
This avoids returning a slice from an owning arena. It costs a
second copy of offset metadata in the Rust facade. A call to an
emitter is a yield and resume point and can terminate execution.
Directly calling the product's driver or measurement closure is still
limited by the function-valued field problem. The external loan
cannot outlive a resume point.

## Fields

A node's field record is one K byte string: a 16-bit presence mask,
a section byte, the present words and strings, then the choice,
carried-column and choice-pair sections. `PropertyStorage::update`
becomes one K function, `core_fields_update`, that copies the current
record into a caller's buffer with one field changed. An equal write
reports "unchanged", and the adapter then keeps the pooled handle,
as Rust's `Rc` sharing does. Rust's wire section byte is the OR of
the section bits it writes, so two different section sets can encode
to the same byte. K therefore keeps its own flag byte inside the
record and computes Rust's byte only when it encodes the wire.

The column set has 12-byte rows in ordinal order, so a binary search
finds the same row as Rust's `binary_search_by_key`, and equal sets
are equal bytes. The adapter still allocates each record and set from
the length K reports. The product link's number formatter, refusal
line and text interner stay in Rust. K returns `CORE_COLUMN_FORMAT`
or `CORE_COLUMN_INTERN` where Rust would call them.

R9: with K's exact 64-bit integer test in `core_column_accept`
removed, all three tests in the unmodified `tests/columns.rs` fail
through the adapter.

The first full check refused 46 seeded mutations, and 5 survived.
Three seeds checked reader branches that the first records file never
reached: a `dialog` semantic tag, a bare `heading` role without a level,
and a `symbol:` image source. The other two were boundaries: `Z` in the
ASCII case fold of role matching, and a role table entry one byte longer
than what remains. Each now has a direct case in `display_edges`. Two of
the five mutants fault with an out-of-bounds view, which every arm traps.
An earlier BLOCKERS entry said such a view traps only in Pilot. That came
from misreading the failure line, where the first number after the test
name is the arm's trap code, and the entry is withdrawn.

`exact-core-engine`'s contract test target does not compile on the
unmodified tree (a fixture lacks the `clipboard` link). The adapter
runs that package's library and every other test target.

## Demand

K owns the demand graph: one `u64` table per session with a 16-word
header and a 44-word row per cell, of which 26 words are journaled state,
and a work area of `78 × cap + 2 + 65 × 26` words for one turn's
candidates, frontier, changes and log. The expression rules, the guarded
pull with its explicit frame stack and depth budget, the live walk,
scoped roots, settlement, reconciliation and commit are K, and so are
`DependencyOrder` (a CSR Kahn order) and `Candidate::stage`. Rust keeps
the enums at the boundary, the session's text-binding index, arena
liveness and the formatting of mounted text. It sizes the tables K
reports and forwards K's first-touch log to `TxnJournal`, restoring the
unforwarded tail newest first if the journal refuses.

R12: the table's word offsets are `u32`, so K can address at most
55,063,661 cells (`core_demand_max_cap`). Rust's `Vec` has no such
limit. The adapter grows by doubling up to that cap and refuses past it
with `AllocationRefused`. An earlier extra limit of 2^24 bodies in
`core_demand_order` had no Rust counterpart and was removed.

The first full check rejected all 59 seeded mutations after the
survivors of earlier runs were re-keyed to direct tests in
`eval_edges`. The integrated run passed exact-core (233 functions
counted in K), exact-sdui-host and exact-core-plan `hello` (186). Three
unit tests that write private Rust fields read the K tables instead
(listed in `demand/README.md`).

The kmutate survey of `graph.lsrk` (40 of 868 possible faults) left 6
survivors. Four are now rejected by `survey_edges`: a body defined with
a value keeps an empty sample, growth from tables of exactly the old
size, the retirement counter of an unlink that withdraws a proof, and a
reader result one word short. Two are defensive checks that valid
tables cannot reach: a log that is full when a link touches its input
(the log holds every cell once per stamp, and one call touches fewer),
and a reader list whose neighbour port does not exist. Both are logged
in `mutation-survivors.tsv`.

### Timing baseline

Workloads and the timing rule were fixed before measuring
(`demand/oracle/bench/bench.rs`). `tree` is 64 sources under a balanced
`Add` tree, with 2,000 turns that each write a source and read the root.
`fan` is one source read by 512 retained bodies over 400 turns. `define`
defines 20,000 sources and 20,000 bodies in a fresh session. Each binary
warms up once, then runs 15 rounds of all three. Both builds use
`rustc -C opt-level=3 -C panic=abort` over a release `exact-core`. The K
build links an uninstrumented bridge (`laser build --release`,
`clang -O3`). The digests of every read value are equal. The runs
alternated stock, K, stock, K on a machine with a load average of
about 260 (shared, 8,192 sessions), so the spread is wide. Medians in ms,
with min–max in brackets:

| workload | stock run 1 | K run 1 | stock run 2 | K run 2 |
|---|---|---|---|---|
| tree | 20.4 (18.7–38.6) | 53.4 (37.8–139) | 38.5 (20.0–73.2) | 108 (61.2–161) |
| fan | 26.6 (23.7–48.4) | 66.1 (46.9–165) | 49.0 (23.8–74.9) | 142 (48.2–195) |
| define | 0.75 (0.71–12.1) | 140 (92.0–306) | 0.89 (0.77–14.1) | 247 (127–348) |

K is slower on every workload: about 2.5 to 2.9 times on the turn
workloads, and two orders of magnitude on `define`. [inferred] Most of
`define`'s cost is allocation. Each doubling zeroes a new graph and a
new work area of 122 words a cell (about 128 MB in all for 40,000 cells),
where Rust's `Vec` of cells grows in place. The turn workloads pay for
the adapter's per-call checks of the three tables, the first-touch log
copied through the journal, and fuel counting in the K loops. They
were not profiled. Separating these and shrinking the work area (sized
by the turn's need, not by the capacity) is left for the optimization
pass. Rust stays the shipping path.

## Layout

The layout seam's tree state moves to K (`layout/tree.lsrk`): one `u64`
table of 20 words a slot, holding a row's tag, kind, parent and
sibling links, inheritance chain links, root space and settled geometry,
plus the journal stamp of its first touch in a turn. Mount, move,
unmount with its orphaned children, re-subscription, settlement, kind
switches, root spaces, the paragraph and its run order, and the solver's
next sibling are K calls. Rust keeps the style cascade's inputs and
results, the scroll interior, the subscriber heads, `insets.rs` and every
driver call.

One integration detail was not visible from the sources alone. A turn
settles the geometry of the rows its journal saw edited
(`layout_touched`). When K first touched a row, the row first went
unmarked and seven exact-core tests failed on stale rectangles. The
adapter now marks every row K logs with `before_layout` too, which is
what each Rust edit did. With that change, all exact-core tests,
exact-core-layout's `fresh` tests and exact-core-plan's `hello` pass
through the adapter.

The probe for this group drives the unmodified seam through 120 seeded
scripts (about 3,300 turns, about a third refused). Hooks in a scratch
copy report each change to the tree, and the K replay must reach the
same per-turn hashes of every row and of the tree's queries. Before the
full check, all 60 seeded mutations were screened against focused tests.
Eleven that first survived the scripts were changes the scripts cannot
observe: generation and stamp checks the adapter never exercises in one
turn, a `was_last` the replay does not compare, a parent check that a
root-level sibling satisfies, a container switched by a pair of kinds
other than its own, and a grandchild's root space. Each now has a direct
case in `tree_edges`. Two seed lines first failed to parse because a
tab escape was lost, and one first looped (a box placed before itself).
These were the seed file's faults, and they were replaced.

### Timing baseline

The workloads were fixed before measuring (`layout/oracle/bench/bench.rs`)
and run through a solver double that settles every staged box on every
flush. `build` mounts 1,089 boxes in one turn and removes the 64
containers in a second. `restyle` switches the root of that tree between
two sites that inherit different inputs, 200 times, so every container
re-subscribes and its readers restyle. `churn` runs 400 turns that each
mount 4 leaves and remove the 4 before. Flags, rounds and alternation
are as in the demand baseline, and the digests are equal. Medians in ms
(min–max), load average about 190–260:

| workload | stock run 1 | K run 1 | stock run 2 | K run 2 |
|---|---|---|---|---|
| build | 11.0 (4.1–17.4) | 11.4 (5.2–24.7) | 10.6 (4.8–14.4) | 11.4 (5.6–20.9) |
| restyle | 737 (471–985) | 633 (310–850) | 701 (432–867) | 667 (419–963) |
| churn | 57.1 (22.7–79.7) | 68.6 (33.6–112) | 50.4 (22.8–69.9) | 71.2 (37.0–108) |

`build` and `restyle` are inconclusive: the K medians fall inside the
stock ranges, and on this machine the spread is wider than the
difference. `churn` is slower in K by about 20 to 40 percent in both runs.
[inferred] Each mount and unmount now takes two or three K calls, each
with its log and the journal forwarding (`before_layout_k` beside
`before_layout`), where Rust edited fields in place. The K table also
grows by doubling into a fresh zeroed vector. The journal keeps the
Rust row's image as well as the K row's, so a touched row is copied
twice. Dropping the Rust copy where only K state changed would need the
journal's touched set to be separate from its row images. That is left
to the optimization pass, and Rust stays the shipping path.

## Scene

The scene's persistent radix directory (`Tree` in `scene_delta.rs`) moves
to K (`scene/radix.lsrk`). Its pages live in one `u64` table per family of
directories that share pages, 19 words a page. K owns page allocation,
reference counts, the copy of a shared page before a write, the refusal
part way down that gives back what the write took, release, rank,
selection, the levels-visited and pages-prepared counts, and the reset of
an emptied pool. A second table counts each directory's references to a
row by token, so a copied leaf holds its rows once more without touching
Rust's handles. A row whose last reference goes waits on a dead list
until the adapter drops its handle. The pending delta's decisions and
counts (`Pending::compose`, `EditRecord::bytes`, the update XOR, the
delta's bytes) and the scene's take, acknowledgement and freeze are K
(`scene/compose.lsrk`). `HostPublication` is K (`scene/host.lsrk`). Rust
keeps the rows in its pools, the wire encoder, the projections' other
directories and `scene_names.rs`.

[observed] Two things the sources did not make obvious:

- The write's copied row count is dead. Every page on a write's path has
  its rows counted again before the write returns, including on a
  refusal. A seeded mutation that zeroed the copied count survived the
  scripts and the edge tests, so the store was removed.
- The pool's refusal hook is per chunk of 16 entries. The K replay keeps
  the page table's length where Rust's pool keeps its pages, sixteen at a
  time, and refuses one growth after a refusal step. Only with that model
  do the 375 refused writes in the vectors refuse at the same level.
  The adapter grows by doubling instead and refuses its next growth.

The compose vectors come from the crate's own tests (32,949 distinct
records over 45 decisions, with up to 24 of each kept). None of those
tests reaches a refused or overflowing compose, nor an unchanged row whose
base had extended state. The edge tests cover these. A mutation dropping
`old and` from the old row's parent fact survived. The host computes that
fact only for an old row, so the redundant conjunct was removed.

### Timing baseline

`scene/oracle/bench/bench.rs`, workloads fixed before measuring:

- `mount`: create 2,000 text nodes in one turn, publish, then remove them all and publish.
- `update`: 500 turns that each set 8 texts and publish.
- `churn`: 500 turns that each remove 4 nodes and create 4, then publish.

Each publication takes the revision, encodes it and acknowledges it. Each
process runs one warm-up and then 15 rounds, and each round times each
workload once. The two builds were alternated, four processes each, with
`-C opt-level=3 -C panic=abort` over the stock release rlib and the
adapter's. The digests of every encoded revision are equal. Medians in ms
(min–max), load average 157–204:

| workload | stock 1 | K 1 | stock 2 | K 2 | stock 3 | K 3 | stock 4 | K 4 |
|---|---|---|---|---|---|---|---|---|
| mount | 20.2 (11.1–73.4) | 18.7 (13.0–27.2) | 8.5 (4.9–18.4) | 21.0 (5.7–43.1) | 5.0 (4.8–9.0) | 12.5 (5.4–35.2) | 23.1 (8.1–30.3) | 5.7 (4.9–12.8) |
| update | 44.0 (22.3–57.5) | 36.9 (21.7–65.3) | 10.0 (8.8–34.6) | 49.4 (11.4–81.3) | 9.9 (9.6–15.9) | 23.9 (10.6–91.1) | 39.1 (28.6–95.8) | 11.2 (10.4–23.2) |
| churn | 42.4 (24.9–59.3) | 42.8 (26.6–66.4) | 12.1 (11.6–44.2) | 49.7 (12.3–64.9) | 11.7 (11.5–17.8) | 23.7 (10.5–69.2) | 48.2 (26.2–74.3) | 11.8 (7.9–25.5) |

The comparison is inconclusive. Medians move by a factor of four between
processes of the same build, more than any difference between builds. The
quietest processes give a rough bound only:

| workload | stock min (ms) | K min (ms) |
|---|---|---|
| mount | 4.8 | 4.9 |
| update | 8.8 | 10.4 |
| churn | 11.5 | 7.9 |

[inferred] K's costs:

- each directory write makes two K calls (need, then set);
- each row takes a token;
- the adapter drains the dead list after each write;
- `drop_with_async` gives every page back synchronously and only then
  yields, where Rust yielded every sixteen pages as it went. That changes
  the budget a stepped drop spends between checkpoints, and is unmeasured.

A quiet machine and a paired, interleaved run are needed before any claim.
Rust stays the shipping path.

### Checks

`scene/check.sh` (`scene/evidence.json`, run 2026-12-15) passed:

- 10 replay and edge tests on each of the three arms (native -O3, ASan/UBSan, Pilot), plus 10 wasm tests;
- Lean on native64 (713 approved, 331 residual), wasm32 (713 / 331) and the production build (236 / 183);
- all 50 seeded mutations rejected;
- adapter integration: exact-core 233, exact-sdui-host 17, exact-core-plan 186 and exact-core-engine 248 tests, all passing.

A first full run stopped because the compose probe allocated inside
`order_allocation`'s refusing allocator. The probe now writes from stack
buffers to a path the harvest patches in.

## Keyed

K now owns a keyed collection's receipt admission (`keyed/receipt.lsrk`,
`KeyedCollection::validate`), a complete snapshot's order reconciliation
(`replace_order`), a move-before's target, and all of `keyed/schedule.rs`
(`keyed/schedule.lsrk`): the mount order, the intervals, the region
forest's grouping and the walk. Rust keeps:

- the rows, their fields and key strings;
- the field and key comparisons, which it reports to K as facts;
- `update_matching`'s loop over the caller's closures;
- the glue over session state in `children.rs`, `instances.rs`, `text.rs`
  and `tree.rs`.

See `keyed/README.md`.

[observed] Findings:

- **Rust's validate allocates per receipt.** It reserves room for the
  receipt's deletes and refuses the receipt with `AllocationRefused` if
  the room is not there. `order_allocation.rs` relies on that refusal.
  K's validation therefore runs in chunks of 16 edits over a stack
  buffer, after the adapter reserves the same `2 × deletes` words Rust
  did. Records where Rust's status is 11 (the allocator's refusal) never
  reach K, so they are excluded from the vectors.
- **A redundant check in the mount order's chain walk.** The visited check
  can never fire: a revisited node makes the chain's length reach the
  node count first. Its seeded mutation survived, so the check was
  removed.
- **Lean cutpoints.** Lean could not find a cutpoint for a loop inside
  `core_keyed_topology_case`, which is a long test function with several
  loops. Moving each loop into its own small helper fixed it. See
  BLOCKERS.md.
- **Uncovered paths.** The probes found that the crates' tests never reach
  these paths, so `oracle/edge_tests.lsrk` covers them instead:
  - a move's destination at the length;
  - an anchor deleted earlier in the receipt;
  - a delete that empties the collection;
  - the walk's depth limit at 129 levels.

### Timing baseline

`keyed/oracle/bench/bench.rs` is built twice by `bench/build.sh`, as an
example of exact-core in two scratch copies of the tree, with the
workspace's release profile. `stock` builds the unmodified crate; `kbench`
builds the K adapter with an uninstrumented bridge.

The workloads were fixed before measuring:

- receipts: 300 turns, each applying 8 edits to 1,000 rows, then publishing;
- replace: 200 turns, each reconciling a 500-row snapshot that rotates by 7, drops 3 and adds 3, then publishing;
- order: 200 mount orders of a 2,000-node tree with a repeated interval;
- forest: 200 groupings and walks of a 2,000-node region forest.

Timing rule: each process runs one warm-up and then 15 rounds, and each
round times every workload once. The builds were alternated, four
processes each. The digests of every revision and order are equal. Raw
nanoseconds are in `keyed/oracle/bench/run1/` and `run2/`, and
`bench/stats.py` gives the table below. The interval is a bootstrap 95%
interval of the ratio of the medians, pooling all 60 rounds of each build.
In run 1, order and forest were timed together as `schedule`. The load
average was 100–140.

| workload | stock median (ms) | K median (ms) | K/stock | 95% interval |
|---|---|---|---|---|
| receipts (run 1) | 954.6 | 966.1 | 1.012 | 0.931–1.080 |
| replace (run 1) | 2422.0 | 2428.3 | 1.003 | 0.942–1.038 |
| schedule (run 1) | 95.6 | 203.5 | 2.129 | 2.078–2.187 |
| receipts (run 2) | 873.6 | 863.9 | 0.989 | 0.950–1.028 |
| replace (run 2) | 2331.9 | 2177.4 | 0.934 | 0.901–0.960 |
| order (run 2) | 42.2 | 121.4 | 2.875 | 2.812–2.974 |
| forest (run 2) | 39.8 | 71.7 | 1.801 | 1.768–1.846 |

Results:

- **Receipts: inconclusive.** Both intervals cross 1.
- **Replace: 6.6% faster in run 2, parity in run 1.** It is not claimed as
  a win until a quiet machine repeats it.
- **Order and forest: clear losses,** 2.9× and 1.8×.

[inferred] The schedule's cost is mostly the adapter, not K's algorithm:

- The adapter numbers the caller's generic ids with a sort.
- For `common`, it gathers each site's ancestors through the caller's
  parent function.
- It evaluates every arm function up front.
- It keeps a copy of the grouped sites so that `children` can return a
  slice.
- K's sort is a heap sort over three-word entries, where Rust used
  `sort_unstable_by_key` on small tuples.

Separating these costs needs a profile of the order workload with the
numbering hoisted out. That belongs to the optimization pass. Rust stays
the shipping path for the schedule. For receipts and replace, the
evidence is parity at best, which is not enough to replace Rust either.

### Checks

`keyed/check.sh` (`keyed/evidence.json`, run 2026-12-15) passed:

- 15 replay and edge tests on each of the three arms, plus 15 wasm tests;
- Lean on native64 (603 approved, 829 residual), wasm32 (603 / 829) and the production build (187 / 439);
- all 45 seeded mutations rejected;
- adapter integration: exact-core 233, exact-sdui-host 17, exact-core-plan 223 (`hello`, `regions`, `row_slots`), exact-core-regions 3 and exact-core-http 6 tests, all passing.

The first full run failed its integration audit. No test of exact-core
applies a move-before edit, so `core_keyed_move_to` was never called
there. Only the HTTP matcher emits one. The audit now requires the call
from exact-core-http's library and `streaming` tests.

Exact-core-http's `cost_controls` test also fails on the unmodified tree:
`extra_linear_row_work` counts 4 children where it pins 10. It is
therefore left out of the integration run. The reproducer is
`cargo test -p exact-core-http --test cost_controls`, run on a plain copy
of `rust/` (`scratch/stock-http/run.log`).

## Session

K now owns the turn's gates and the window (`session/turn.lsrk`,
`session/window.lsrk`):

- a turn's admission: busy writer, open document, epoch overflow, in Rust's
  order;
- whether new effects fit under the session's limit;
- how a removed row retires;
- what a refused completion becomes;
- a document's entry rule and which refused binding reads are no value;
- the window's ten-word state, each request kind's queue ring, the member
  ring over the visible range, the range differences, each seek's plan,
  departures, arrivals and the settle.

Rust keeps the session's composition of the other groups' state, turn
execution, the async stepping and the guarded closures, and in a seek the
rendering and the layout nodes. See `session/README.md`.

The adapter is generated: `oracle/adapter/make.py` and `make_window.py`
apply asserted replacements to the unmodified `lib.rs`, `stepped.rs`,
`document.rs` and `window.rs` in the scratch copy. No adapted copy of
those files is kept.

[observed] Findings:

- **The crates' tests never refuse a turn's completion.** The probe saw 31
  distinct gate records and no completion refusal, so
  `core_turn_finish_fault` is reached only by the edge tests and their
  seeds, and the integration audit does not require it.
- **Every recorded seek completed.** All 26 distinct seek records have
  status 0. The refusals (a stale version, an exhausted sequence, a short
  ring) come from the edge tests.
- **Lean cutpoints again.** `core_wt_follow` held the departure, arrival
  and member loops of a seek's replay in one function. Lean found no
  cutpoint until each loop moved into its own helper. This is the same
  friction as keyed's (BLOCKERS.md).
- **A precedence slip in the first adapter.** The document's packed parent
  was first written so that the `+ 1` applied outside the `map_or`. That
  made the top level equal to slot 0. Exact-core's document tests caught
  it. The pack is now `id.map_or(0, |id| id.bits() + 1)`.
- **The release sizes check fails on the unmodified tree.**
  `release_observation` pins `CoreSession` at 1,512 bytes and `LayoutSeam`
  at 96. The pin's release build measures 1,552 and 128. The adapter's
  release build prints exactly the same sizes
  (`oracle/release_sizes.sh` runs both trees and compares them), so K
  adds no byte to any owner the check measures. The window's K state is
  a `[u64; 10]` beside three request rings and a member ring, each a
  `Vec<u64>`. These take the place of Rust's `Window` fields, its three
  `RequestQueue`s and its `Directory` of members. Windows live in a
  `Directory` the keyed state holds, so `CoreSession`'s size does not
  change.
  [inferred] A member costs 8 bytes in K's ring over the visible range,
  against Rust's directory pages; neither was measured per window.

### Timing baseline

`session/oracle/bench/bench.rs` is built like keyed's
(`bench/build.sh`): stock and the K adapter, each as an example of
exact-core in a scratch copy with the workspace's release profile.

The workloads were fixed before measuring:

- turns: 20,000 turns, each setting the text of one of 64 nodes; every
  100th turn takes, encodes and acknowledges the revision;
- seek: a window over 100,000 rows, with 1,000 seeks of a 40-row range
  moving by 7 rows (33 kept, 7 departing, 7 arriving), each queued in one
  turn, applied in a document and published;
- jump: 1,000 seeks alternating between rows 0..40 and 50,000..50,040,
  so every row departs and arrives, each published.

Timing rule: one warm-up and then 15 rounds per process, each round timing
every workload once, four alternating processes per build. Both builds
print digest `15cfe160e6c2244d` over every encoded revision. Raw
nanoseconds are in `session/oracle/bench/run1/` and `run2/`, and
`bench/stats.py` gives the bootstrap 95% interval of the ratio of medians.
The load average was 92–117.

| workload | stock median (ms) | K median (ms) | K/stock | 95% interval |
|---|---|---|---|---|
| turns (run 1) | 3.4 | 3.8 | 1.100 | 1.076–1.130 |
| seek (run 1) | 232.5 | 237.0 | 1.020 | 0.944–1.052 |
| jump (run 1) | 447.6 | 451.0 | 1.008 | 0.953–1.043 |
| turns (run 2) | 3.4 | 3.4 | 1.020 | 0.748–1.087 |
| seek (run 2) | 213.3 | 200.7 | 0.941 | 0.899–1.006 |
| jump (run 2) | 432.7 | 394.2 | 0.911 | 0.834–0.981 |

Results:

- **Turns: a 10% loss in run 1, inconclusive in run 2.** Each turn
  crosses the boundary three times (admission, effects, retirement) where
  Rust tested two fields inline. [inferred] At about 170 ns a turn, three
  calls through the bridge are a visible share.
- **Seek: inconclusive.** Both intervals cross 1.
- **Jump: inconclusive in run 1, 8.9% faster in run 2.** One run is not a
  win; it needs a quiet machine.

Seeks are dominated by rendering and layout, which stay Rust. The
window's own work is a small share of these workloads, and no workload
shows parity across both runs that would justify replacing Rust.

### Checks

`session/check.sh` (`session/evidence.json`, run 2026-12-15) passed:

- 6 replay and edge tests on each of the three arms, plus 6 wasm tests;
- Lean on native64 (274 approved, 181 residual), wasm32 (274 / 181) and
  the production build (61 / 54);
- all 38 seeded mutations rejected;
- adapter integration: exact-core 233, exact-sdui-host 17, exact-core-plan
  186 (`hello`) and exact-core-engine 248 (6 ignored) tests, all passing;
- the release sizes check: it fails on both trees with equal sizes, which
  the check requires (`release_sizes.sh`). The coverage row for
  `tests/release_observation/check.rs` claims rung 2, not 3, because the
  test does not pass.

The first full run failed at that release check. The failure turned out
to be the unmodified tree's own. It is recorded in BLOCKERS.md with its
reproducer.

## Isolation

K now owns the sub-arena accounting and the poison-pill table
(`isolation/arena.lsrk`, `isolation/poison.lsrk`):

- the table's state and each arena's entry: incarnation, profile, quotas,
  live and quarantined slots, live bytes;
- registration, quota changes, unregistration and the profile scope;
- a slot's admission and a byte change's check, each refusal in Rust's
  order;
- a removal's accounting, the quarantined batches and their release on an
  acknowledgement, the slot list's detach and each rollback step;
- the poison table: sorted 4-word entries, the write-ahead mark, blessing,
  quarantine, the merge of persisted marks, the restore after a refused
  save, and the 1,024-entry bound with its three evictions.

Rust keeps the slot usage map (each slot's owner, position and field
lengths), the undo log, the ledger trait object and the turn. See
`isolation/README.md`.

[observed] Findings:

- **A replay that accepted either answer.** The first quarantine replay
  checked only that K returned 0 or 1, the "changed" flag that tells the
  host to save the ledger. A seeded mutation that skipped every first
  quarantine survived. The probe now records whether Rust's entry was
  already quarantined, and the replay requires K's flag to match. The
  crates' tests quarantine exactly one widget. That record fell in the
  second vector file, so the seed is keyed to the edge test, which
  quarantines twice and checks 1 and then 0.
- **The plan crate never reaches the table.** Exact-core-plan keeps its
  own map of anchored arena ids. The generic audit requires each group's
  calls in the plan's `hello` test, and it failed with no call. For this
  group the audit now requires each operation's call from the SDUI host
  instead: registration, admission, the byte checks, removal, the ack
  release, detach and the poison operations (`plan_calls = False` in the
  harvest).
- **No test refuses a ledger save,** so `core_poison_restore` is reached
  only by the edge tests and their seeds.
- **K's eviction order is the map's.** Rust keeps the poison table in a
  `BTreeMap` keyed by (message, hash) and evicts the first unquarantined
  entry it iterates to. K's sorted table gives the same order. The edge
  test fills all 1,024 entries and checks each of the three evictions.
- **Memory.** [inferred, not measured] An arena entry is seven words plus
  its slot list in K. Rust's `ArenaEntry` is about the same size. A poison
  entry is 32 bytes in K's flat table, against a `BTreeMap` entry of 16
  bytes of key and a few bytes of state, plus node overhead. The
  quarantined batches are 5 words each in both.

### Timing baseline

`isolation/oracle/bench/bench.rs`, built like keyed's. The workloads were
fixed before measuring:

- churn: a sandboxed and a first-party arena, then 2,000 sub-arena turns.
  Each turn creates 4 texts, sets the text of 4 live ones and removes the
  4 oldest once 64 are live. Each turn is published and acknowledged, and
  its ack is advanced.
- refuse: 2,000 turns that create 2 texts and set one past the byte
  quota. Each is refused and rolled back.
- poison: 3,000 widgets, each begun, then begun again (which quarantines
  it). One in 3 is blessed before a third attempt, and one in 5 is
  quarantined at once. The table passes its 1,024-entry bound.

The timing rule and runs are as for session. Both builds print digest
`9443c0fe5144d2fe` over every revision, slot count and verdict. Raw
nanoseconds are in `isolation/oracle/bench/run1/` and `run2/`. The load
average was 92–94.

| workload | stock median (ms) | K median (ms) | K/stock | 95% interval |
|---|---|---|---|---|
| churn (run 1) | 30.7 | 37.7 | 1.227 | 1.098–1.319 |
| refuse (run 1) | 1.6 | 1.9 | 1.172 | 1.093–1.464 |
| poison (run 1) | 11.0 | 9.0 | 0.818 | 0.758–1.038 |
| churn (run 2) | 34.0 | 37.4 | 1.100 | 1.048–1.223 |
| refuse (run 2) | 1.6 | 1.9 | 1.141 | 1.102–1.266 |
| poison (run 2) | 10.8 | 9.1 | 0.841 | 0.702–1.151 |

Results:

- **Churn: a loss in both runs,** 10–23%.
- **Refuse: a loss in both runs,** 14–17%.
- **Poison: inconclusive.** Both medians are lower, but both intervals
  cross 1.

[inferred] The adapter keeps Rust's slot usage map and adds K calls
beside it. Each admission, byte change and removal crosses the boundary
once or more. A refused turn also runs K's rollback steps, one call
per undo entry. The
poison table's flat sorted array may beat the `BTreeMap` on lookups, but
the evidence does not show it. Rust stays the shipping path.

### Checks

`isolation/check.sh` (`isolation/evidence.json`, run 2026-12-15) passed:

- 8 replay and edge tests on each of the three arms, plus 8 wasm tests;
- Lean on native64 (500 approved, 353 residual), wasm32 (500 / 353) and
  the production build (179 / 154);
- all 41 seeded mutations rejected;
- adapter integration: exact-core 233, exact-sdui-host 17 and
  exact-core-plan 186 (`hello`) tests, all passing, with every required
  call made in exact-core and in the SDUI host.

## Seam: the computed style, published (geometry's admission adopts it)

The crate's first published K is `shared/style.lsrk`. It gives
`ComputedStyle` as one 232-word row, the layout the style group's
cascade already computes into. It holds `CoreStyleValue` and
`CoreTextStyle` with functions that read, write, default, compare and
copy a row ([EXPORTS.md](EXPORTS.md)). Geometry's admission
(`layout_seam/eligibility.rs`) now keeps each box's style as such a row.
`geometry/box_style.lsrk` applies declarations as `apply_box` does and
derives every fact the four admission passes read. The row is
`complete`.

[observed] Findings:

- **Lean's cutpoint check refused the first replay.** Its outer loop
  held a nested loop, and a second outer loop held another. Each loop
  had early returns and some fifteen calls. Splitting each loop into its
  own helper verified. Greedy line deletion reduced the failing unit to
  47 lines with stub callees (BLOCKERS.md, "Lean cutpoint check on a
  function with two loop nests").
- **The row stores the declared value, not Rust's narrowed field.**
  Rust narrows a position keyword to `u8` but sets `relative` from the
  full `u16`. A position of 256 is therefore position 0 and still
  relative. The row keeps the keyword, and each reader narrows it as
  its Rust field does. The style group's adapter derives `relative`
  from the narrowed position. The two disagree only at multiples of
  256. Whether such a keyword can reach a session was not checked
  here. The style group's adapter is the place to fix it.
- **Hairlines differ by path.** `apply_box` turns a hairline width into
  one unit, because admission has no pixel grid. The style group's
  cascade keeps the hairline tag and resolves it against the session
  grid (`core_style_grid_resolve`). `box_style.lsrk` follows
  `apply_box`, and the replay includes hairlines.
- **Fields no pass reads.** Grow, shrink, overflow, wrap, justify and
  align content reach no admission answer. The adapter's conversion
  back to `ComputedStyle` is the only reader, so a mutation there
  survives the replay. The first kmutate sweep of `box_style.lsrk` left
  five survivors of this kind (inset sides, row gap, the left border
  width, and `apply`'s answer for a refused width). A table test over
  every property 1..70 with eight kinds of value
  (`test_core_geometry_box_apply`) now refuses all 40 seeded faults.
  The shared module's sweep refuses 39 of 40. Its survivor weakens a
  precondition and is recorded in `mutation-survivors.tsv`.
- **The test reads the private field.** `eligibility.rs`'s tests read
  `BoxStyle::style.border_box`. The adapter therefore keeps a
  `ComputedStyle` beside the row and rebuilds it from K after each
  change. That costs a 232-word conversion per declaration, the main
  cost in the timings below.

### Timing baseline

`geometry/oracle/bench/bench.rs`, built over the K adapter by
`build-k.sh` and over the unmodified release rlib with the same rustc
flags. The workloads were fixed before measuring:

- apply: a default box, one to six declarations, then `sized_image` and
  `viewport_with_zero_minima`, in ns per box;
- passes: solver, paint and tree gaps over 64 boxes, in ns per set;
- inspect: `BoxStyle::inspect` with six bindings, in ns per box.

Each binary runs seven rounds. The first is warm-up, and the median and
range are over rounds 1 to 6. Runs alternate stock and K. The machine
was shared and saturated: load average 94 to 97 on 96 cores
(`bench/load.txt`). Ranges therefore overlap little within a binary
but drift between runs. The raw files are in `geometry/oracle/bench/`.

| Workload | stock (3 runs) | K (2 runs) | K without per-apply conversion (2 runs) |
| --- | --- | --- | --- |
| apply | 44.1, 47.4, 51.0 | 964, 1,034 | 521, 451 |
| passes | 1,489, 1,772, 1,788 | 7,523, 9,074 | 11,556, 7,936 |
| inspect | 110, 127, 124 | 2,140, 2,417 | 1,168, 1,192 |

`size_of::<BoxStyle>()` is 400 bytes stock and 424 with K. The K row
is a further 928-byte heap allocation per box.

[observed] K loses every workload: about 20 times on apply and inspect
and 5 times on the passes. The variant column (bench only, not
shipped) drops the rebuild of `ComputedStyle` after each declaration.
That rebuild is about half the apply cost. [inferred] The rest is:

- the per-box `Vec` of 232 words;
- `core_computed_begin` writing all 232 words through 52
  `core_computed_set_box` calls, where Rust's default is a constant
  copy;
- a call per declaration;
- for the passes, a K call per box for its facts, where Rust read
  fields in place.

Rust stays the shipping path. The row is complete as a port: the
check shows K owns the work. It is not a replacement.

Language and library changes that could close the gap without
weakening guarantees [inferred]:

- a constant-initialized `FixedArray` return, so the default row is a
  copy;
- a host-visible K-owned row type the adapter can hold inline instead
  of in a `Vec`;
- a batched facts call over all boxes, one boundary crossing per pass.

The conversion rebuild exists only because the crate's tests read a
private field. A lazily converted view would remove it without
touching K.

## Seam: the journal's undo log, published (protocol's journal adopts it)

The crate's second published K is `shared/journal.lsrk`. It holds the
session's undo log as words a host keeps: a three-word touch stamp, the
journal's nine words (the stamp, the heads mark and the keyed mark) and
a seven-word record (tag, key, image word and the mark it displaced).
Protocol's adapter makes `TxnJournal` keep K's words, so every writer's
`before_*` call, each replayed record's tag and marks, the paged
preimage list, the reset step's pops and splices and the outcome
record's finish take K's answers ([EXPORTS.md](EXPORTS.md),
[LEAD-NOTES.md](LEAD-NOTES.md)). `journal.rs` (875 lines) is `complete`.

[observed] Findings:

- **The first adapter failed an allocation test.** It held each record
  as one `(KRecord, Image)` element of 152 bytes. `trim` keeps
  64 KiB / element-size entries, and `tests/order_allocation.rs` refused
  the shrink with "memory allocation of 65512 bytes failed". Two lists
  in lockstep, one of records and one of preimages, keep each element
  no larger than Rust's `Undo`. The exact-core suite then passed
  233/233.
- **A fresh session cannot reach two tags.** The probe panicked on
  `restore_insets`: insets and the layout environment restore only into
  linked safe-area state. Their tags are therefore not in `log.bin`. The
  crate's own suites cover them through the adapter. No layout row
  stands in a fresh session either, so the stream never pops a layout
  preimage.
- **A sentinel collided in the reset test.** The K reset test used the
  largest u64 both as the budget that drops every stack and as its own
  failure answer. A drop that popped nothing returned the budget
  untouched, which read as a failure. The test now passes that value
  less one. The replay passed 15/15 after the change.
- **The first-touch test was incomplete.** The first sweep of
  `shared/journal.lsrk` left a survivor that made every tag without a
  journal mark compare against the keyed mark. A test with the keyed
  mark equal to the stamp now refuses it. 37 of 40 faults are refused.
  The three survivors (one equivalent comparison and two weakened
  preconditions) are in `mutation-survivors.tsv`.
- **Two of the new seeds were equivalent.** The first full check
  refused 100 seeds and let two pass. Dropping keyed from the journal
  class changes nothing a writer sees, because `first_touch`, `note` and
  `undo` test the keyed tag itself. The class is read only for the
  column, carried and invalid tags, and the shared tests check the class
  table directly. In `core_scratch_left`, `<` for `<=` is the same
  program, because at equality both branches return `target`. The
  seeds now move the heads mark onto the keyed words and make a
  sufficient budget pop nothing.
- **The protocol files' sweep found gaps in older code.** The seam
  edited `journal.lsrk`, `scratch.lsrk` and `reserve.lsrk`, so all three
  were swept. The first sweep refused 29, 27 and 35 of 40 faults, with 5
  timeouts in scratch, and left 24 survivors. Thirteen were gaps in the
  tests, not faults in the code. Most were in the journal's Arena form,
  which the adapter does not call. No test checked that:
  - single and before refuse another writer's tag;
  - heads and keyed keep and restore only their own mark;
  - a replayed column record past its marks is refused;
  - a refused push pops no earlier record and leaves no layout row;
  - a scratch step can pop every batch, and a stack already below its
    target keeps its length;
  - every record can be forgotten when none is reserved past them.

  New tests refuse all thirteen. The second sweep refused 37, 31 and 36
  of 40. The five scratch timeouts are faults that make the reset loop
  never end. The eleven survivors are equivalent at a boundary or weaken
  a precondition, and are in `mutation-survivors.tsv`.
- **The adapters compose.** The laws check applies all twelve group
  adapters to one tree. With protocol's K journal in it, layout's row
  state goes through the journal as tag 18. Exact-core passed 233, the
  SDUI host 17, exact-core-plan 186, exact-core-layout 6 and
  exact-core-engine 248, and the 28 laws tests passed. Lean approved
  4,004 of the joined crate's sites, with 3,867 residual.
- **The compiler's import message changed.** The root check's schema
  phase failed because `oracle/imports.py` expected the old wording, and
  records with `bool` fields now import flat. The probe was updated, not
  the compiler.
- **The check fails without K's answers.**
  `protocol/oracle/adapter/controls.sh` installs the adapter, changes
  one K call and runs the exact-core suite. The unchanged adapter passes
  233 of 233. The suite fails in every control:

  | Control | exact-core |
  | --- | --- |
  | first-touch answer replaced by false | 92 of 233 fail |
  | `core_journal_note` skipped | 55 fail |
  | `core_journal_begin` skipped | 100 fail |
  | replay bound replaced by zero | never finishes: a refused turn never replays (stopped after 15 minutes) |
  | the column mark `core_journal_undo` restores replaced by zero | 1 fails |

  The last control rests on one crate test,
  `failed_first_touch_and_replay_can_record_again_in_the_same_turn`.
  A zero mark still differs from every later stamp, so only a second
  touch within the same turn tells. `log.bin` compares K's eighteen
  column marks with Rust's after every replay step.
- **What Rust still owns.** Each writer's typed preimage (a ticket, a
  keyed collection, a layout row, a style) stays in the adapter's
  second list. The session's writers undo their own changes. K decides
  which change is a first touch, what each record holds, which marks
  return and how far each replay and reset step goes.

### Timing baseline

`protocol/oracle/bench/bench.rs`, built over the K adapter by
`build-k.sh` and over the unmodified release crate with the same rustc
flags. The K unit is built `--release` without `--lean`, as geometry's
bench is. The workloads were fixed before measuring:

- commit: a turn that sets the text of 64 standing nodes and commits
  (64 first touches), in ns per turn;
- refuse: the same turn refused, so 64 node records replay, in ns per
  turn;
- create: a turn that creates 16 nodes and is refused, so heads, meta
  and node records replay with their pages, in ns per turn.

Each binary runs seven rounds. The first is warm-up and the median is
taken over rounds 1 to 6. Ten pairs ran in alternation, stock then K.
The machine was shared and saturated: the load average was 172 to 180
on 96 cores (`bench/load.txt`), and protocol's full check was running.
The raw files are `protocol/oracle/bench/stock-1.txt` to `stock-10.txt`
and `k-1.txt` to `k-10.txt`.

Medians per run, in pair order:

| Workload | stock | K | K/stock per pair |
| --- | --- | --- | --- |
| commit | 70,473 115,320 113,438 55,438 112,436 115,680 71,263 141,240 141,398 102,784 | 144,464 107,968 112,811 123,451 113,559 137,674 75,075 73,872 139,226 121,239 | median 1.03, range 0.52 to 2.23 |
| refuse | 4,860 4,980 5,332 2,381 5,177 5,395 2,818 5,286 5,425 3,363 | 5,488 3,923 5,499 5,877 5,605 4,703 3,398 2,736 4,858 5,533 | median 1.06, range 0.52 to 2.47 |
| create | 1,775 3,173 3,107 1,536 3,109 3,059 2,259 2,841 4,588 3,070 | 7,593 5,935 6,698 7,450 8,119 8,007 5,656 4,070 8,273 7,038 | median 2.40, range 1.43 to 4.85 |

[observed] Commit and refuse are inconclusive: the paired ratios
straddle 1 by a factor of two either way. On this machine that is not
parity, only a cost too small to separate from the noise. Create is a
loss in every pair: K takes about 2.4 times as long.

[inferred] The create workload's cost per record is boundary and
bookkeeping, not the log's logic:

- each first touch is a K call with three slices (state, mark, record)
  where Rust built an enum in place;
- the record is written through a slice of seven words, then pushed with
  a second push of its preimage;
- each page record also crosses for `core_paged_*`;
- without `--lean` the K unit keeps each index's runtime check.

Rust stays the shipping path. The row is complete as a port: the check
shows K owns the work. It is not a replacement.

Language and library changes that could close the gap without
weakening guarantees [inferred]:

- a host-visible fixed record type, so the adapter passes `CoreUndo`
  by value instead of a slice of seven words;
- inlining across the bridge (the C unit is a separate object), so a
  first-touch test of two words costs no call;
- one call that notes a record and decides its first touch, as
  `before_meta` does in Rust.
