# Paged resource experiment

Registration checks the whole list in declaration order. The Rust fixture
uses the original game and public Sim constructor. Its private skip hook
becomes a source mutation. The four results agree in Pilot, optimized native
and forced checks. Omitting validation fails all three invalid cases.
[Evidence](evidence.json) includes the base join in the Lean site counts.
Cargo reports the dependency paths in its JSON output. Guessing debug/deps
failed with E0463 on the split build directory.

## Directory

A root descriptor holds the serial, length and node number. Seventeen
levels of temporary child offsets suffice for the port. The free list
accepts page numbers only after the last incoming edge is consumed.
The bounds on a u32 word buffer keep internal edge counts below u32::MAX.
Typed Rust comparisons are external effects in the integration driver.
Numeric K comparisons use the same search machine. A first trace read
map replacements as index insertions and failed four cases at old slots
(566, 576, 565, 599). The harness now includes the unchanged private
index module for the index-only calls. Its six traces compare 672 edits,
counts and copy work, then scans of both live and pinned versions.

The first ascending 65,536-key run in [initial.csv](oracle/initial.csv) showed a
large loss for K including the per-call ABI. The first seven pair medians
were 11.0 ms Rust and 49.9 ms K. The peak reported by wait4 included
the Python launcher. Treat this as a process measurement. No inference
of parity. Rust remains the shipping engine.

## Row and stream trial

The numerical store in rows.lsrk uses 32-row leaves on the same K free
list as directory nodes. This local game/store specialization is needed
because the store group has no joined typed row implementation here.
Its physical page size differs from the stock store. The first version
compared every key for unequal row roots. The first integration used the actual store
dependency for the generic rows including 512-row work laws. Do not
generalize the local costs to that store.

The 70-row round trip first returned a storage refusal on simultaneous
map, snapshot and decoded map in a 32-page loan. The replay now supplies
more space and separately checks rollback in a small loan. The 20-row
guard mutation initially survived. Removing key seven moved the last
key to its slot. That edit invalidated the hint intended to exercise
the second guarded write. At 70 rows the two consecutive hints remain
valid. The negative control uses that input.

The first integration run had one failure outside paged tests.
`every_test_file_is_registered` reported “Bun 1.3.14 is older than
the pinned Bun 1.4.5”. The adapter selects the version
named in the reference package.json if installed. That Linux host had
it and the rerun passed the full suite.

## Differential and integration boundaries

[Inputs](oracle/inputs.txt) pins the ten Rust test sources and retained
save. The harness builds the public test modules directly and compares
their names with the original Cargo suite. Scalar traces include prior
slots, visit effects, order, copy counts, canonical bytes, hashes and
changes. Full seeded histories, the million-edit churn and the 262,144
key cases run in the native test suite. Pilot runs bounded traces.
The [Wasm replay](oracle/wasm.mjs) checks each directory edit, count,
depth and final page balance. It does not execute the full game.

The vector-prefix and value-text tests in paged.rs and paged_difference.rs
include cases that never touch a map. [store.lsrk](oracle/store.lsrk)
projects these inputs locally, comparing canonical four-byte scalars
and rendering the fixture's exactly representable small fractions.
It refuses larger formatting domains. It does not replace the store
crate or its general Debug formatter. The first integration used the
original PagedVec and PagedDifference throughout. The typed adapter
section below describes the subsequent store overlay.

K uses 17 frames of offsets. An explicit comparison continuation costs
a call per comparison for the generic adapter. Key payloads are lent by
typed number, with a Rust side buffer for borrowed references. The
first structural change to a fork can copy this buffer. The operation
trace measures K directory pages, excluding this copy. The native
import change on dc92ac9b cannot eliminate the ordered join for the
private state, record calls or explicit Wasm build. The directory
and layout graph examples informed reservation and release. Neither
example's native arena is used in the portable pool.

## Where the original tests missed a mismatch

The unwind sweep measures how many calls its current comparator sees
and injects panic at each position. Two implementations can pass with
different call sequences. A new [Rust trace](oracle/order.rs) recorded
both operands across 66 insertions and 35 removals on snapshots,
including the lookup to move the tail. The first K replay failed with
`FAIL test_gc_pages_order` and returned 31. Rust compares the query
to the last separator in the tail shortcut. During binary search it
compares stored keys to the query and continues through a fixed set
of probes even after a midpoint match. K now selects the direction and
every probe. The driver supplies the ordering for the requested
operands. All 685 pairs matched and separate mutations to direction
and search order failed the replay.

The [native numeric check](oracle/numeric.rs) compares stock Rust
with K's own row store over 34,815 insertions and removals. It checks
retained roots, cached and fresh hashes, canonical bytes, changed keys,
sorted probes, deletion through empty, release balance and signed
boundary keys. This extends the shorter three-arm traces. Only the
native executable ran this larger sequence.

The callback, generic record and unwind probes in the lane blocker
log rule out a direct translation of open Rust methods with this pin.
The comparison continuation handles keys lent by the driver. Arbitrary
game Data and mutation closures still need specialized implementations
and a typed store. The local four-byte formatter and ordering logic
are specific to this experiment. Shared hashing and text support come
from the core prelude's unchanged game/data files.

## Paired cost

[Linux samples](oracle/linux.csv) include two consecutive runs per arm for
each of seven alternating pairs on this shared Linux host. Each run
constructs an index of 65,536 ascending keys, looks each up, checks
the sum and drops the root. Both builds are optimized. Rust includes
the pinned index module directly. K uses the native generated ABI,
including a call per edit and lookup. K preallocates its zeroed pool
and verifies release balance. Timing covers that work. The initial
samples are preserved in [initial.csv](oracle/initial.csv).

[Before correcting comparison order](oracle/before_order.csv), the
first-run medians were 17.73 ms Rust and 79.78 ms K. Machine load
varied, so differences between batches cannot isolate a code change.

In this Linux batch first-run medians were 9.25 ms Rust and 41.47 ms K.
The paired K to Rust ratios ranged from 3.89 to 5.37 with median 4.49.
Second-run medians were 7.37 and 42.54 ms. Median process peak RSS
after both runs, from Linux VmHWM inside the executable, was 3,860 KiB
Rust and 4,732 KiB K. These include the runtime. Neither allocator-only
costs nor integrated frame timings were isolated. K lost in every pair.

## Comparing numeric maps after a row edit

The old numeric walk entered the entire directory when only the row
root changed. A 66-key probe in reverse storage order now inspects one
32-row leaf after a replacement. The paired traversal pads a shallower
tree with virtual first children. It collects both keys of each changed
slot, then looks them up in key order to suppress relocation and equal
write-backs. A 65th distinct candidate switches to the original merge
before writing any results. This bounds scratch at the cost of extra
work on dense changes. Visit counts cover the physical comparison and
fallback walk, excluding candidate lookups. They are separate from the
typed store counters. The shorter path makes no timing claim.

All three arms initially rejected test_gc_pages_cross_height. A 20-page
loan left seven pages for an eight-page reservation after detaching a
row path. The test had ignored the resulting refusal. It now checks the
remove status with a 24-page loan. The repeat passed 42 of 42 checks.
The short-loan checks remain separate.

## Typed edits and adapter

The scratch overlay replaces the entire Rust map, index and stream
modules. A typed edit starts at gc_pages_begin. Each request installs
K's poison bit before a callback. Only a successful reply can advance
the edit. A missed upsert clears poison for the initializer. A hinted
insert leaves it set for the enclosing batch. A removal that swaps a
tail requests redirection only after the typed store supplies the moved
key. The selection machine separates predicate calls from removals.
The wire machine checks ordering before requesting a value. K supplies
record field ids, tags and children. Rust binds those children to the
actual user types. Tests check the commands and refusals as well as the
public results. At this stage the driver still owned the concrete generic containers,
the user methods and their panic transport. This remains a partial map.

The two store-only projections now run inside the scratch integration
as well as in isolation. The disposable dependency calls K for row
comparison and selection of the first difference, absence and supported
fraction text. The dependency still visits the actual physical rows,
supplies canonical bytes and renders other shapes. The available store
directory and cursor helpers lack retained typed pages and this visit
operation. The local scalar specialization remains separate. There is
no change to the reference dependency.

## Rerun on macOS

The system Bash lacks mapfile. The scripts now collect manifest rows
with read. lld 21 could not parse the arm64e.x1 targets in the SDK 27
TAPI stubs. The check discovers an installed SDK 26 through pkgutil
when the host has no SDKROOT. The first offline build lacked naga
31.0.1. One locked Cargo fetch supplied the missing packages and the
rest of the runs used offline locked builds.

The earlier Linux samples are in [linux.csv](oracle/linux.csv). The
[earlier Mac samples](oracle/before_blocks.csv) use the same 65,536-key workload and report
peak resident bytes from the system time command converted to KiB.
First-run medians were 5.96 ms for Rust and 43.83 ms for K. The paired
ratios ranged from 0.71 to 14.13, with a median of 6.17. The second
runs had medians of 4.44 ms and 34.12 ms. Median peak process memory
was 3,888 KiB and 4,688 KiB. The shared machine gave particularly noisy
results. K lost six first runs. No comparison establishes parity.

The unmodified development suite failed its registration check because
Bun 1.4.2 is older than its minimum of 1.4.5. The unmodified release
suite failed the Hot column copy audit. Running the same unmodified
cow_paging_020.rs directly with the original optimized Rust library
reproduced the zero against sixteen assertion at line 101. Reproduce
with `bash oracle/reference.sh`. Keep both failures in the receipt.

## Earlier 14-file mutation sweep

The separate native kmutate sweep sampled 534 mutations across all 14
files in the join. The initial reports labelled 494 refused and 40
survived. The native runner treats any nonzero exit as refusal. This
includes runtime traps and loops. Three cursor runs reached the inner
30-second timeout. After that run the harness also limited CPU in child
processes. These numbers cannot be read as assertion counts.

Replaying the 40 survivors after extending the private tests refused
26 more. The remaining 14 at that revision involved unused
return values, unreachable cases, or equivalent state changes for the
callers in this join. Recheck those reasons if the calling conventions
change. The new observations include a stale child beyond the live
count, a key change at an unchanged value, candidate 65, a failed
draft reservation, detached paths, a set's initial ticket and the
terminal state after a rejected wire key. The focused height mutation
initially printed `1/1 passed` because another child supplied the same
keys. The test now checks the virtual child itself and the probe count.

The three-arm test suite grew from 43 to 46 in this run. Only its test
sources changed during the Cargo run. The final replay used the same
joined library and newly harvested vectors. Its hash and counts are in
the receipt. The focused mutation driver requires a named test failure
for each seed. These checks are separate from the sampled sweep.

A separate sample of 40 changes to oracle/store.lsrk left 13 survivors
with the nine Rust fixture vectors. The tenth test exercises both
accepted exponent limits, the minimum output loan, unsupported input,
failure after a partial write and two deliberately wrong renderings.
The expanded projection refused all 40 in a fresh sweep and passed all
ten tests on all three arms. The projection library itself is unchanged.

## Typed rows on 378c10b8

No Pages paths were listed in SILENT-FINDINGS. The joined program
has floating-point fields in the shared type declarations only.
The audit checks the production join, tests and the two fixture joins
for duplicate declarations, local array sizes, floating operations,
signed slices, eq_at and native arenas. The pin diagnoses missing
calls. Local arrays top out at 16,384 bytes in the production join
and 33,768 bytes in the tests. The typed row replay calls the actual
Wasm file as well. An attempted name collision between a typed key
request and the numeric candidate helper failed before lowering.
The two names are now distinct.

[typed.lsrk](typed.lsrk) selects the difference stream, requests both
stored keys of a differing physical slot and chooses the spellings
for a reported pair. The candidate directory orders keys and suppresses
duplicates. A moved but unchanged row leaves both changes and equality
unchanged. A first difference must keep the current key for an addition,
the previous key for a deletion, and both spellings of a replacement.
The old Rust glue that assembled the pair now follows these K decisions.
Only the two shared ids and the associated INLINE constant are queried
at build time. Runtime shape and wire requests still go through K.

The new game/store specialization in [blocks.lsrk](blocks.lsrk) uses
the same page pool, retain, path copy, cache and release helpers as the
index. Its leaves each hold a block number and used count. A size up to
128 bytes selects 512 cells and a larger type selects 64. The slot
locates a row in this block. The host allocates and copies arrays only
under K requests. When an append grows the tree, moving the retained
root under a new parent preserves its sharing. Detaching it first
would leave two independent metadata leaves naming one borrowed array.
A single-block swap reuses the tail loan, so there is one write charge.
Two blocks require two exclusive loans. The paired walk skips retained
subtrees and simulates missing upper levels at child zero.

The [independent comparison](oracle/block_test.rs) matched 36,876
typed edits against stock keyed PagedVec at both widths. It checks
retained values and hashes, order of changed slots, same-block and
cross-block removals, page copies and write counts. It crosses the
first 32-block boundary. [Wasm](oracle/block_wasm.mjs) made 18,438
edits checking the request, the typed row position and the balance of
the pool on release. This Wasm check ran separately on the same built
module and is now in check.sh. The earlier 34,815 numeric operations
remain an independent comparison with stock PagedMap.

The direct map adapter no longer uses Rust PagedVec for rows. The
separate store reexports still need the disposable projection for
their own tests. The array of opaque keys can copy on first fork edit
and the typed binding table can copy then too. The K work counters
measure page operations, excluding binding-table copies. User-defined
Copy values, references into them, callbacks and user codecs still
live in Rust. The open loan issue affects an estimated 40 of the
555 source lines. See [the probe](repro/entry.lsrk) and the lane
blocker report. All 555 lines stay in one partial row.

## Boundary sweep before the independent audits

That sample included 614 changes to the
16 production files and 40 to the store projection. Each run first
checked an unchanged copy against the committed vectors. The native
runner refused 600 production mutations and all 40 projection mutations.
Refusal includes traps and nontermination, so these totals are separate
from the named three-arm runtime failures. The 14 production survivors
included cases since moved to [the history](mutation-history.tsv).

An earlier sample of the first block owner exposed 11 gaps. When I
replayed those exact changes, the only survivor after the new tests
was the identical-length tie at blocks.lsrk line 174. The first
block entry in the history explains that earlier change separately. The
revised block owner drew a different sample. Its first pass let four
changes through. Test cases now distinguish removing a row, dropping
its leaf, retiring its entire branch, and keeping one live sibling.
They also check short loans and stale handles on either side. The new
sample rerun refused all 40 block changes. The expanded 53-test replay
uses the same library and freshly harvested vectors as the linked run.

[The prior seven pairs](oracle/before_update4.csv) use the same 65,536-key index
benchmark. First-run medians were 4.10 ms in Rust and 17.22 ms in K.
Median peak RSS was 3,888 KiB and 4,704 KiB respectively. All seven
first runs favored Rust. The median paired ratio was 5.08. Second-run
medians were 6.37 and 20.10 ms. The index workload does not measure
the new typed row store. Concurrent work on this machine changed
substantially between batches, so this comparison cannot attribute a
speedup to the edits.

During the second profile run I added the Wasm block invocation to the
script that Bash was reading. The old shell resumed at a shifted byte
offset after Cargo and printed `./check.sh: line 86: -a: command not
found`. The module, vector files and both profile logs were already
complete. I ran the remaining commands against that workspace, then
started a full run from the fixed script with a new scratch directory.
The reference command for the release failure again exited 101 with
one pass and one failure. game/store/src/work.rs explicitly makes its
counters empty in release builds. The column audit still expects 16.

The final uninterrupted ./check.sh run in a fresh workspace reached
all 48 focused mutation failures and wrote evidence.json before exiting
1 on the integration gate. The file matched the resumed run byte for
byte. I checked the joined source, test and adapter hashes against that
receipt and compared the six recorded vector files with the committed
copies. Both core failures repeated. The dependent passed in both
profiles.

## Audit repair on compiler 2f0700f0

The one-byte count and three-byte Entity key tests originally assumed
a field-start offset. Reader::take uses the end of the source instead.
Before changing canonical.lsrk I ran the two reported inputs and all
short Entity prefixes against the old code. The three new tests plus
the corrected one-byte case failed on native, sanitized and Pilot
(34/38 passed). After the fix the old Entity expectation also failed,
at byte 7 instead of 4. I corrected that vector against Reader too.
The first mutation launch refused the unchanged baseline for that
reason. I restarted the sweep after checking the unchanged replay.

The seeded generator in oracle/decode.rs ran 1.2 million inputs per
layout. All four layouts matched unmodified Rust on end offsets, count
and order refusals, public error strings, digest, re-encoding, consumed
length and cleanup. The generated input stream differs from the
reviewer's. The actual Display text comes from the pinned codec.
K slice views cannot be rebound, so I passed each pair of literal
fragments directly to a helper taking the offset. The new build
approved 665 sites and retained 819 checks on each target.

For the retained edit measurement, fill ascending u32 pairs to 1,000,
4,000, 16,000 and 64,000 entries. Hold 200 successive snapshots while
appending one distinct key after each clone. Measure elapsed time and
allocation traffic during those edits, excluding setup and validation.
Check the retained predecessors afterwards. Use the same run on a set
to isolate key storage. Compare the median of three runs per size,
including raw runs. Growth in allocated bytes per edit, independent of
clock noise, is the regression check. The index-only timing in bench.csv
measures a different workload.

### Retained edits and runtime participation

The old scratch overlay allocated 1,552,192 bytes per retained map
edit at 64,000 keys and 41,648 at 1,000. These are requested bytes,
including Vec growth, measured by the client allocator. The old
release artifact predates Update 3. The result diagnoses growth within
a build. It cannot isolate the compiler's contribution to elapsed time.

The first repair trial used eight chunks of sixteen addresses per
ticket or block number. A ticket is issued by gc_pages_ticket and
returned on removal through gc_pages_bind. Rust looks up the opaque
cell at that address. When a path is shared, Rc::make_mut can now
copy only a 16-cell array at each of eight levels. The separate
row payload still copies under action 3 of gc_pages_block_write.
The trial allocated 15,394 bytes per map edit at 64,000 keys and
17,845 at 1,000. The isolated block replay now checks that older
bindings retain their values at every nibble boundary and at u32::MAX.

A first trial of the release clients treated Cargo warning messages
as artifacts. It stopped with a missing filenames key. The clients
now resolve dependencies only from reported files. For the runtime
test, trace.py inserts an observation after the successful status
check in scratch bindings. The stock and linked clients agreed on the
answers. Removing K execution for any one of the 28 operations by
substituting the matching stock trace failed the corresponding check.

I then copied the three original Rust modules back into the trial
overlay, left the Store projection installed and rebuilt with the
same generated bindings. The two internal and 55 suite tests selected
by the paged filter all passed. probe.py refused the run. Only
gc_pages_changed, gc_pages_control, gc_pages_display, gc_pages_first
and gc_pages_vector_diff were still observed. The positive run had
54 distinct functions. The filter also finds one unassigned test
whose name contains paged. The ledger counts 56 assigned cases.

The first clean archive stopped at the static audit on eq_at in two
new tests. I replaced it with byte loops. The second archive reached
61/61 three-arm tests before the independent block client failed with
E0433 on page_loans. I added the missing module to that client and
started a fresh check from the committed game/core archive, with
LANE and LANE_ROOT unset. The K-only build had already run with
RUST_TREE unset.

### Clean archive results

The 179-source production join verified and built on native64 and
Wasm32. Both had 6,248 approved sites and 5,082 residual. The separate
Store projection uses gc_projection_ in its library and its generated
FFI. The public symbol sets from nm contained 107 and 10 definitions
with no overlap. This addresses the duplicate text exports seen by
the lead on Linux. This run was on macOS.

The expanded decoder comparison applies the same generator to signed
and Entity sets as well. For the six layouts there were 2,019,370
accepted prefixes, 2,041,115 end errors, 1,672,526 count errors and
1,466,989 order errors. All results and all public error bytes matched.

The 17 kmutate reports at 48057eb81 had 14 survivors and the
explanations also included one earlier block tie. The current sample
and history are now in separate files. The
canonical sweep first accepted three mutations. After extending the
K replay for sign bias, short output and empty root capacity it refused
40 of 40. Separate replays of M1, M3 and the two field-start defects
produced the expected named failures on every arm.

[The retained samples](retained.csv) report ns and requested bytes per
edit. The before rows use the earlier release overlay. Trial rows use
the first fixed adapter and clean rows use the final archive. All use
the same client. Each cell below is a median of three clean trials.

| Initial entries | Rust map ns | Linked map ns | Rust bytes | Linked bytes |
|---:|---:|---:|---:|---:|
| 1,000 | 395 | 1,557 | 5,672 | 17,845 |
| 4,000 | 369 | 1,384 | 5,929 | 21,576 |
| 16,000 | 542 | 1,274 | 6,476 | 12,366 |
| 64,000 | 662 | 1,501 | 6,671 | 15,394 |

Pool vector growth can land inside or outside the measured interval.
The set run excludes the value tree. At 64,000 entries its medians
were 253 ns stock and 512 ns linked, with 1,941 and 1,344 allocated
bytes respectively. The client measures process-wide allocation traffic
while one thread calls the library. Timing includes the dormant
trace-mode check and depends on machine load. The stock executable ran
first. No performance win is claimed. Keep the Rust implementation.

## Compiler update 4 and the second audit

I used the published 13 edits with a short map that makes the aliased
dead key observable. Removing the first of five rows moves the last
row to zero. An untrimmed word beyond the live count can still spell
that same key. In the original K the final value in slot zero is
604510146. With the inclusive comparison, both edit counts remain
13 but the final live value is 251800906. A count-only test would
accept this change. The three-arm edge replay and a separate native
link of the inclusive mutant against numeric.rs both detected it.

A stale hint on another leaf can differ even with unique keys. With
ample credit the keyed fallback produces the right value. With just
one guard's worth of credit a bad guard reuse reports two published
edits where only one should fit. I checked the value at each prefix
and then retried on the original full pool. The numeric path now
acquires the leaf during the first verified write. Keeping only a
reset at close had made a seeded omission spin across a page change.
The current path has no reset site.

The stock comparison replays a deterministic removal and a 13-edit
batch for every round. The generator samples live slots before removal
to preserve stale hints. It also crosses 31/32 and 63/64 and uses
u32::MAX. Both cached and fresh digests and all bytes must agree.
Each read checks presence, value and slot. The 129 probes per batch
include the maximum key. Typed loans use their own widths of 64 or
512. The same K predicate checks their relative offsets.

New typed work covers committing or retiring a key ticket, retaining
a ticket during a slot rewrite and turning changed marks into callback
slots. Products use u64 before narrowing. The tests cover the last
valid slot and invalid coordinates at and above the u32 ceiling.
The generic record probe still fails to parse. Even numeric record
slices cannot give the caller a reference into storage of an unknown
game-defined type. Keeping the original key identity matters when
Ord and Data observe different fields.

The new [sample](mutation-sample.tsv) covers all 16 files in join and
the separate Store fixture. A forced nonempty reader and a missing
detach on a one-leaf root initially survived. I added direct checks of
each peek command on exhaustion and the first and second writes after
a fork. Rerunning each affected sweep refused both. The final totals
are 600 refusals among 614 production faults, plus 40 of 40 for Store.
The [current explanations](mutation-survivors.tsv) match the 14
survivors by file, line and both expressions. The [history](mutation-history.tsv)
records five earlier equivalents. oracle/samples.py checks the exact
multiset and per-file counts from all 17 reports.

The seven [update 4 pairs](bench.csv) measure the same index workload.
Median first-pass time was 3.66 ms stock and 17.62 ms in K. Median
repeat time was 4.85 and 14.48 ms. Median peak RSS was 3,872 and
4,688 KiB. This shared-host run still favors retaining the Rust path.

### Linked checks on update 4

In the clean archive the paging filter selected two internal tests
and 55 suite tests. One suite name belongs to another group. The
filter observed 56 distinct K returns. In the release client the
two-edit hint_tail operation reached gc_pages_hint_live twice and
then gc_pages_begin, gc_pages_commit and gc_pages_binding during
keyed fallback. All 29 substitutions were refused separately. The
typed pair walk reached gc_pages_changed_slot when comparing the
edited map with its snapshot.

The update4-stock and update4-linked rows in retained.csv are the
new raw trials. At 64,000 initial entries, the median map edit took
663 ns and requested 6,671 bytes on stock. The linked median took
1,419 ns and requested 15,394 bytes. Set medians were 243 ns and
1,941 bytes stock, 557 ns and 1,344 bytes linked. The allocation
growth check passed for both types on both libraries.

## Update 6, map columns

I ran the complete unchanged check first at 549c1a092f under 335a4d45.
Commit be1d5232c9 has the unmodified receipt. Both targets approved
670 sites and kept 818 checks. All 68 Pages and ten Store replays,
the 60 focused Pages edits and both Store edits passed. The two full
suite failures were the Bun version check and release column counts.

A retained leaf now holds two columns of the public K record
GcPagesCell. The tag selects u32, i32, f32, a vacant cell or a game
loan. Numeric fields in the generated ABI record are the actual
storage. No second array of typed values exists for these columns.
K validates transitions, exchanges a field, copies columns and splits
the loan address. Rust must still supply memory with a lifetime long
enough for the public references. Game-defined values use extra typed
cells and the host executes capturing closures. That keeps the map
partial. None of the new code casts an arbitrary Rust object's bytes.

The native block comparison matched 36,876 edits at widths 64 and 512.
The Wasm record-slice run checked 146 writes and refusals. The cross-file
client imports the production record and functions. Its out-of-bounds
precondition leaves the destination untouched on both targets. The
generated client compared all 30 operations with stock Rust, including
a signed-key run with 130 generated float values and retained forks.
The 40 sampled changes in cells.lsrk all failed the native replay or
the Wasm slice checks.

### Update 6, index tickets

The old index stored a Rust Result containing a key or a link. K
now stores the numeric key and vacancy link in GcPagesCell and
uses 64 tickets per chunk. Rebinding a ticket consumes the saved
link on insert or writes the prior head on removal. A bad binding
leaves the head unchanged. K compares u32 and i32 directly and asks
for the original Ord call on an open key. The game can distinguish
keys with identical ordering by their Data representation.

The first standalone linked comparison with both new modules matched
the stock client on every answer. The 40 keycells.lsrk mutations were
refused. Six additional focused controls exercise signed ordering,
link preservation, ticket boundaries, cell transitions and chunk
selection. The unchanged 16 sources and Store retain the original
9d7587d8 sweep and its 14 equivalence explanations.

### Publishing ticket edits and filtering keys

The first column driver returned a proposed record and wrote it in
Rust. A small K experiment with an edit record beside an edit word
slice passed on all three arms. The generated binding accepted a
mutable record reference, so gc_pages_rebind now writes the selected
field itself. Refusal leaves both free head and row untouched.
The stream also requests the exact >=, < or == operation from K for
u32 and i32. A zero reply delegates the original operation for open
game types. The set merge uses the same K ordering as lookup.

Rejections during retain now go into a second blocks root, allocated
on the first rejection. This keeps the predicate pass separate from
the removals and moves the temporary Rust key list to the same K
storage as ordinary rows. The release client requires allocation,
exchange, read and drop returns during retain. A separate unit-valued
difference requires the merge, head, comparison and observation.

The native-only sample on the revised keycells.lsrk let a widened
command precondition through. Changing and to or admitted zero and
commands above three. The K caller only issues 1 through 3. I added
a Wasm caller at the public ABI for 0, 1, 2, 3, 4 and u32::MAX and
included it in the sample runner as well as the full check. The
original cross-module cell client separately checks a precondition
before copying a row. Its entry verification lists no body sites.
Both graph build logs count six approved sites including the imported
implementation.

### Update 6 results and cost

The new ticket sweep refused all 40 sampled edits including the
widened command predicate. Both new sources now have 40 refusals each.
The 16 prior production samples and the Store sample keep their
9d7587d8 pin in mutation-sample.tsv. The client reached 31 distinct
operations. Its scalar run made 26,910 successful K calls. Per-name
counts and a trace hash keep the receipt small. The full return list
is in the scratch linked.calls and dispatch.json. Removing all returns
of one required name from one operation at a time was detected for
all 117 pairs. This checks execution. Comparing the two executables'
bytes and seeding wrong implementations separately checks answers.

K now has 1,930 production lines before the shared prelude. The
adapter grew from 1,597 to 1,801 source lines including scripts.
The new boundary needs type conversions, Rust references into the
generated fields and a fallback for open game values. A shared record
is enough to hold numeric fields but cannot express the user-defined
field loan. The two source rows stay partial.

On 335a4d45 the retained map at 64,000 items went from 15,394 to
26,794 allocated bytes per edit. The set went from 1,344 to 2,432.
Both remained within the size growth check from 1,000 items. A tag
and three numeric fields travel together even when a column holds
just one type. The linked map median was 2,175 ns per edit against
694 ns on stock. The standalone 65,536-key index benchmark had
first-pass medians of 5.75 ms in stock Rust and 16.77 ms in K with
peak RSS medians of 3,888 and 4,704 KiB. This is a shared machine.
The two checks exercise different paths. The standalone index uses
the numeric word pool. The retained client reaches the typed adapter.

The unchanged run, intermediate builds and final run have the same
two core failures in REPORT.md. The release build also warns about
the debug-only use of Blocks::work and the stock autosave test's
unused d_old. The reference column assertion fails with counters
disabled. I kept the assertion and the failed suite status.

## Update 7 and the audit of 03cc742837

The lead replaced the two-file Data prefix. The check had two readers
of that prefix and only the main one followed base/join. The build,
fault copies and Store projection now call the same Python source
reader. It joins the current manifest in order. The body after the
prefix always belongs to the group copy under test. The isolated
mutation baseline itself is named base, so the copying runner passes
the real prelude path explicitly. Neither the group nor the receipt
needs a machine path. The receipt hashes both joins.

Replacing a command that K returned was more useful than counting
calls. A reader that calls K once and ignores it can satisfy the name
check. The scratch binding now records whether the original tests
feed a later command into the same machine. It can also replace a
selected reply after the foreign call completes. Both perturbations
of the original range test reached the intended assertion or panic.
The release client tests each declared operation independently,
including a separate negative build in which the Rust body supplies
the answer after the challenged K execution. See AUDIT-RESPONSE.md.

The raw serial checks are necessary because a caller can retain a
stale public handle. In the typed adapter the descriptor is private,
its offset remains unique for its entire life and Drop retires it.
The counter may roll over for this separate pool. The K operation
preserves the counter when a clone cannot reserve a descriptor.
Tests exercise both sides without billions of allocations. The
largest useful whole-page extension now fits a u32 loan. The growth
policy saturates at the binding limit. Integer counters on the K
side have explicit types and guards. The Rust game alone supplies
callback bodies and its debug counter instrumentation.

The audit also motivated moving the outer driver's poison writes.
Two edit calls install the state at the same time as they return the
selected request. A test checks the lookup, unpoisoned initializer,
insertion, completion, pop predicate and accepted pop transition.
The old request-order and unwinding checks still apply.

The updated tests exposed three additional pool mutations beyond
N8 and N12. Synthetic header arithmetic and first-key refusal now
cover them. Both remaining pool survivors are equal on the only
input where their branch differs. See mutation-survivors.tsv.
The sample table separates the refreshed compiler pins from the
historical samples. No result from an old pin counts as a new run.

Update 7's local arrays permit numeric scratch rows up to 4,096 bytes.
An ordinary typed page with two 512-row columns of 16-byte cells
exceeds that limit. These rows persist beyond one method call.
A local array could not replace the host's references to fields of
arbitrary user types. Both reproductions still fail to type-check.

## December 16 shared owners

The standalone join projects the same four lead modules used by the
parent. The lead's internal join removes sibling import lines because
the actual providers already occur once. No shared record layout or
function body is duplicated in Pages. The compiler emits native C
signatures for the nine editable arena loans and explicitly omits
their Rust bindings. A persistent owner returning a record was also
refused. The generated bridge bounds a C arena to a Rust-owned row
slice for one invocation. The initialized prefix is preserved on
growth. The Wasm and Pilot tests instead allocate inside K.

The root-backed adapter ran the unedited game tests. K's binding
tree now chooses copy, retention and movement. Its ticket tree
supplies the key, free link and comparison operands. A retained
game object still requires an opaque binding. The host does not
reinterpret arbitrary Copy bytes. For example, the unwind test's
key holds a reference to a Cell and its comparator mutates the cell.
The operation receives its original typed operands after releasing
the pool borrow. The Labelled comparison sends two canonical records
to K in the requested order. One id can have different saved labels.

The World overlay adds a memo to the disposable slot and clears it at
the original write boundaries. The private signed map has to cross
Data to reach the shared numeric digest. A new live binding overload
would remove that materialization. The vector takes a contiguous
view and does not reproduce Store leaf work. The private producer
names are meaningful only for the pinned Rust suite. The normal
unregistered case still calls the game.

The 2,316 shared observations are the lead's committed Rust answers,
replayed independently on native and Wasm. The original helpers and
their fixtures remain in the parent's oracle/base. The separate stock
and adapter runs, causal checks, generated decoder comparison and
borrowed-reference client use the lane's own disposable builds.

Allocation traffic increased materially. For a 512-row binding and
32-byte GcBoundRow, each reserved physical page costs 16 KiB before
word storage. A directory descriptor and an internal branch each get
such an extent too. Growth can reserve spare extents and can replace
a large contiguous buffer. The two index pools have different usage
but return a common shortage code. This makes the retained trial
sensitive to pool size before the first measured fork. The full
sample series is in retained.csv. Measure the effect of separating
the growth replies and reserving backing only for actual leaves
before treating the linked version as a shipping candidate.
