# World observations

[observed] The four Rust cases in game/core/tests/staged.rs and 24
seeded worlds produced 2,164 ordered events. A temporary copy inserts
observers around calls to the untouched release crate. The observer
records the real panic and resumes unwinding. The original fixture still
checks the panic. Each successful commit records its entity sequence,
live count and actual Transform rows. Retained fixture bytes are compared
on regeneration. Unchanged Rust Sim checks the save and hash assertions.
The traces test the staging operations only.

[observed] First run failed `FAIL test_gc_staging_trace: pilot=Ok(0)`.
The Wasm driver localized the first difference to byte 5,535. Rust kept
0xff8d13ba in memory and wrote 0x7fc00000. The observer initially
compared these two representations. It now records both and checks each
against K separately. Added signed zero and explicit NaN payloads to
the seed. Test-only game/data codec.lsrk and types.lsrk come unchanged
from c1d03708 for gd_canonical32. The implementation uses raw u32 words.

[observed] `Surviving or invalid mutation release` reset the break count
to one. The next reservation still fit. The private test now checks the
post-release length too. All 26 edits failed after that correction.
Four three-arm tests and the Wasm replay passed. Lean approved 51/156
library sites on each target, leaving 105 runtime checks.

[inferred] This local port of the pending game/store staging operations
trades space and a linear scan for a simple bounded allocation rule.
The store group has no staged implementation in the merged snapshot.
No claim for generic game columns, hierarchy traversal, live component
loans or arbitrary hook dispatch follows from this slice. These remain
open along with the resource, scratch and dense query paths.

## Scratch

[observed] The suite's scratch filter ran nine cases, including one
content setup case. One proof attribution case was already ignored.
An additional nested-loan seed passed. The ten traces include 204
epoch advances, 405 requests, 365 returns and 15 three-way proof
checks, of which three diverged. The largest proof used 42 independent
scratch owners, exceeding the recorder's initial 32-world test limit.
The harness now reserves room for 48. A failed request retains its
prior owner. Clear and callback unwinds invalidate the epoch before retry.

[observed] K owns slot search, exclusive tickets, epoch validity, clear
accounting, fixed-capacity vector allocation, retry and the ordered proof
diagnostic. These tests compare at the loan boundary. The original Rust
games run their own clear, tick and rebuild callbacks, hash and history
creation. Keep the two test files untouched until those inputs can run
through complete K simulations. Limits 15 to 17 in WORKAROUNDS.md cover
open traits and callbacks. No K call falls through to Rust.

[observed] The expanded World check compared 3,153 ordered events per
arm. All seven native tests and both Wasm traces passed, and the 43
seeded changes each failed a test. Lean approved 88/251 production
sites per target. The remaining 163 checks still run.

## Versioned resource and hook slice

[observed] The Rust fixture macro required CARGO_PKG_NAME in the
standalone recorder. The first clock probe attempted an unavailable
Hasher.u32 method (E0599). The recorder now queries each registered
rate and dt from World directly. The three boundary tests yielded
27 ordered hook, history and release events. A separate input stream
covers 15 rates and 972 resource actions, including two dereferences
of one writer, reads held across a write request, writes while frozen,
restore and stale version handling. The real game checks cached and
uncached hashes. K compares its resource digest to the Rust encoder
and hasher, including when a value is absent. The K library also
preserves the prior freeze state across hook failure. It does not
execute arbitrary Rust trait implementations.

[observed] The initial release mutation was ambiguous in two places
(`AssertionError: ('drop', 'pool[at]-=1')`). Targeting the final
release separately from detachment made the edit unique. All 34
resource mutations failed tests. The first manual Wasm comparison
used the staging-only driver with no scratch export and returned
`TypeError: run is not a function`. Rebuilding with the matching
drivers passed all three traces. check.sh builds both from source.

## Lending

[observed] Tracing the original three callbacks captured their initial
and final Value columns. Another 36 traversals used sparse indices,
reused generations and seeded signed values. The checks cover reading
an earlier write, nearest distance over current values and a write held
across a peer read. Both native tests passed on all three builds and
Wasm agreed. All 12 lending edits failed tests. The K implementation
of the needed game/store OtherRows behavior is local to lending.lsrk.
Only Copy columns of one word participate in this port.

[observed] Across the separate group runs, 4,206 transitions and
traversals matched each arm, with 14 native tests and 89 refused
edits. The full World library approved 249/476 Lean sites per target.
The remaining 227 checks stay enabled. The next root check repeats
the whole group from one scratch directory.

[observed] The clean World run at a4758abd confirmed the separate
runs above. The receipt covers four partial sources and three test
files replayed at rung 2. A new Recorder for the dense example has
harvested 21 initial worlds, 1,912 tick hashes and six digests from
the unmodified Rust release crate. The ordinary and dense games agree.

## Dense example

[observed] The first Wasm probe failed even at zero ticks with
`RuntimeError: memory access out of bounds`. It had 96,000 bytes
of local storage on a 64 KiB stack. Sharing the Spin table and storing
the setup ordinal reduced the local array to 58,560 bytes. No linker
override was needed. The first K draft also used statement calls.
The compiler required an explicit binding at line 1179.

[observed] The generated native ABI and Wasm export each matched
21 initial worlds, 1,912 subsequent hashes and six digests including
0x0e47decd82bc672e at 600 ticks. The three-arm tests matched the
15 smaller layouts, 108 steps and the zero-tick digest. Large calls
use the ABI per WORKAROUNDS.md 13 because Pilot copies slices at
each call and has a five-million-step ceiling. The 27 Wasm edits
all reached a hash mismatch. The first attempt to shorten a run
also shortened the cursor advance. That hung on a single row
(`Surviving or invalid edit run`). I stopped it and changed the edit
to shorten only the inner loop. A timeout does not earn credit.

[observed] At a4758abd game/store supplied the allocator, upcoming
span and dense page operations. World now uses those exact sources for
generation transitions, reuse planning, stale checks and run scans.
The selected game/math operations retain the original arithmetic
order. The math types file contains its original extra blank line
at EOF, flagged by git diff --check. It compares byte for byte with
the source, as required for vendored files.

## Copy-on-write traces

[observed] The two existing cow_paging_020 tests passed in the Rust
recorder. The extra seed first failed with `RestoreConfirmed { checkpoint:
Tick(0), confirmed: Tick(1) }`. Holding confirmation for the additional
experiments lets each restore reach its original checkpoint. Three tests
passed unchanged apart from observation calls in the fixture copy.
The recorded 150 audits include 600 per-column snapshots. The PagedMap
and EntityMap checks still execute in Rust and require separate replay.

[observed] The World check including the published store and the
dense digest passed. It matched 4,330 observations per three-arm
run in 30 tests. Of 117 rejected edits, 90 failed laser test and
27 failed the Wasm comparison. Both World production targets approved
428/756 sites with 328 residual. The larger dense runs are recorded
separately. The copy audit is still a Rust-only input.

[observed] The trace also records a fold of every Hot word and entity
index after each action. The first full native run matched. On Wasm
a checked byte product emitted `undefined symbol: __multi3`, followed
by ENOENT when the probe tried to open driver.wasm. The store's existing
saturating byte helper avoids the unavailable intrinsic and preserves
the projection comparison. The Wasm replay matched all 150 snapshots.

[observed] The pinned-bank mutation initially reported
`14/14 passed`. When the second bank was pinned, the copied bit
happened to equal the captured bank number. The new private test
resets attribution before restoring. This clears only the counters
and copy mask. The mutation now fails. The clean three-arm test still
passed 14/14 and all 20 edits were refused. The fixtures cover one
checkpoint at a time. Rust still owns the map cases.

[observed] On 378c10b8 the new World run matched 4,378 observations
per arm in 44 tests and rejected 137 edits. Both targets approved
445/823 sites, leaving 378 runtime checks. The copy subset accounts
for 48 of the observations in each arm. The two ABI runs additionally
check all 150 snapshots on 41 worlds. This advances one test file
to partial. General PagedMap and EntityMap behavior is pending.

## Anchor guard conflicts

[observed] The Rust fixture copy ran the original seven cases of
tests/miri.rs, including its lending module, plus one seed under
rustc 1.100.1. No Miri interpreter was invoked. The Anchor writer and
25 additional read or write loans produced 373 operations, including
the two identical refused queries. The other Rust cases do not receive
coverage through this recorder. Both three-arm tests and the Wasm trace
matched. All 16 edits failed tests. In the first draft the compiler
rejected a mixed shift and equality with LSR0010. Explicit grouping
fixed the expression. No change to the expected trace.

## Scratch callback fixtures

[observed] Linking unmodified debug exact_game_core and observing copies
of tests/scratch.rs and tests/scratch_boundaries.rs gives 189 events.
Nine tests passed including the seed. One proof attribution case was
ignored upstream. The recorder observes four original cost runs,
ten seeded cost runs, each resize, both caught failures, the lengths
before clearing, and each retry. A callback panic leaves one element
for the retry to clear. A clear panic leaves the flag reset. The first
capture alone earns no coverage.

[observed] The replay places each cost run's arguments ahead of its
individual observations. K decides which ticks use the buffer, how
often to clear, what to initialize and when to publish the length.
The backing starts nonzero so omitted fills are visible. Retention,
shrink and regrowth, two disjoint partitions, a stale ticket and
exhaustion have a separate private test. A caught failure returns the
loan with success false. The trace distinguishes the two failure
sites by both panic code and retained state before the retry.

[observed] Nine debug Rust tests passed with one upstream ignore.
All 189 callback observations matched under the three test arms and
Wasm. Both K tests passed and all 17 mutations were rejected by
tests. The callback Wasm driver approved 67/185 Lean sites. This
does not establish the enclosing history, derived-cache or poison
semantics. Those observations use the original simulation.

## Summing traversal order

[observed] In a copy of tests/dense.rs the two original order cases
and a boundary case passed. The observers record the matching Step
and Count input rows and fold each visited Step, old Count and new
Count in callback order. They record the first divergence reported by
the unmodified first_order_dependence. There are 35 runs, including
five seeds with DenseKeepsOrder and the original 848-row layout.
The Twins control executes in Rust. No coverage is awarded for
observation alone. The comparator in store/query/mask.lsrk is unchanged
between the vendored a4758abd and ff3c572c.

[observed] All 35 traces and the private capacity test passed on native
-O3, ASan/UBSan with forced checks and Pilot. Wasm also matched the
35 traces. The replay checks 244 ordered tick folds over 81,020 row
visits and the tick of each first divergence. The two controls for
smaller layouts passed and 18 individual edits failed tests. The Wasm
driver approved 58/92 Lean sites. Original fixtures supply the initial
matching rows. The order comparator comes from game/store and the two
banks and merge passes are local. Comparison work is not equivalent
to Rust sort_unstable_by. A matching fold is weaker than identifying
each differing byte. Rust still handles the general order script,
checkpoints and save comparisons. The reader, panic, watch and fallback
cases in tests/dense.rs still need replays.

[observed] The clean group check of the guard and scratch callback
changes on 378c10b8 passed 48 three-arm tests, 4,940 observations per
arm and 170 rejected edits. Native64 and Wasm approved 537/986 sites
with 449 residual. This receipt predates the dense order and runtime
scratch integration.

[observed] An initial native bridge with the production World and base
sources passed nine unmodified scratch tests with one upstream ignore.
The bridge calls K on begin, admission, return and proof comparison.
The follow-up moves metadata sizing into K too. Anonymous compiler
type ids remain in the host. A per-World token table preserves exact
Rust TypeId equality. The generic payload is still a Rust box.

## Resource hash dispatch

[observed] Four tests from the original scratch, content and paged
fixtures emitted 50 calls to Resources::hash. A seed linking the
instrumented debug library added 144 calls for present and absent
paged and ordinary slots, cached and uncached reads, and repeated
writes. Observing the return sites preserves the original branch
decisions. Four calls used sealed digests, 92 cached digests, 19 a
paged callback and 79 encoded bytes. The force-rehash fault includes
the large content fixture. Initially rustc emitted E0433 for
exact_game_store::PagedFault at paged.rs:289 in the copied test.
The seed now links the matching store library too. No replay or
coverage claim follows from this recording.

[observed] All 194 hash actions matched in three tests under optimized
native, ASan/UBSan and Pilot. Wasm matched the full stream and approved
28/28 sites for the decision driver. All 16 edits failed tests. The
trace supplies the typed callback's hash or encoded digest on a miss.
K must choose the correct source, distinguish the two kinds of hits,
and decide whether to publish and how many bytes to charge. The
Counter replay independently compares the byte hash itself. The full
adapter forwards actual encoded bytes to the K digest.

## Resource checkpoints

[observed] The registered Map and Values seed matched its original
144 hash calls after adding a separate restore test. The new test
calls restore or opens a checkpoint 24 times, including two empty
slots, unchanged values, and a mix of marked and unmarked resources.
The observer records resource identity only within a single call.
The old and captured references both stay live while it assigns
integer tokens. No address enters the trace. Each record has all slot
marks and digest options before and after restore, followed by the
ordered references held for later release. No new coverage yet.

[observed] On 378c10b8 the automatic kmutate pass over hash_plan.lsrk
tried all 54 edits and returned exit 1. It reported 53 refused, zero
timeouts and one survivor. In gc_resource_hash_finish the preceding
branch returns for source 4, so admitting 4 again in the subsequent
comparison changes no execution. See [the survivor](mutation-survivors.tsv).
The automatic count includes possible compiler rejections. The
separate 16 handpicked edits must fail by a test assertion.

[observed] The five Rust fixture tests in scratch, paged, content and
content_initialisers all passed. Together with the seed they supplied
33 captured digest options and 35 restores over 66 slots. The two
SkipRestore calls preserve the debug fault. The Rust return lists
retain 42 values, including absent values, in slot order.

[observed] Four tests passed on optimized native, ASan/UBSan with
forced checks and Pilot. Wasm matched the same trace and approved
55/131 Lean sites for the replay driver. All 19 behavioral edits
failed assertions. Replay checks every slot, including unchanged
marks and memos, then checks the count and identity of each deferred
release. The private tests distinguish a missing digest from a zero
digest, identities above 32 bits and a short input loan. The host
still owns resource payloads, pinning and the act of dropping a value.

## Small paged map in miri.rs

[observed] A typed observer forwards the original small map case to
the release Rust crate and records calls, results, counts, iteration
order, clone boundaries and the digest just before each release. A
second test creates a split map, removes from both forks, replaces
values, reads after releasing the parent and visits both u32 limits.
Two tests passed under rustc and emitted 242 events. This observation
used the normal toolchain, without the Miri interpreter.

[observed] The [small map replay](oracle/maps) uses Pages' numeric
map with its existing text and digest dependencies. Two three-arm
tests and Wasm matched 242 events, including 95 inserts, 45 removes,
three clones, all 76 visited entries and five releases. The pool
ended with all issued pages on the free list. Each of 12 mutations
compiled on Wasm and reported a trace mismatch. The unmodified Wasm
driver approved 507/1,074 sites. A result here applies only to this
case and seed. Other ownership, checkpoint and fork cases in miri.rs
need their own checks.

## Saved column selection

[observed] Four original staging tests and a seeded game with three
user-written saved columns and one additional engine-written column
passed. A passive observer on the original binary search emitted 92
requests, including 14 hits at slots 0, 5, 6 and 7 and 78 refusals.
The inputs include nearest neighbors, unknown ids, engine and derived
columns, u64 endpoints, and an out-of-range ordinal that must not
take precedence over a column refusal. Nine requests used the default
two saved columns and 83 used the six-column schema.

[observed] All 92 lookups agreed in two three-arm tests and the Wasm
run. The Wasm driver approved 20/35 sites and each of 11 mutations
failed a test. Private cases cover empty and truncated descriptors,
u64::MAX as a real column id, an invalid writer and excessive slot ids.
The selector checks a saved-column directory, not the validity of
user-defined row bytes.

[observed] The automatic column audit attempted 50 edits. It exited
1 with 45 refusals, three equivalent survivors and two timeouts.
The surviving third-point pivot and two ways of spelling the same
slot sentinel are in [the table](mutation-survivors.tsv). Changing
the search condition to lo<=hi or the advance to lo=mid+0 can leave
the same interval on a missing identifier. Both timed out after 12
seconds. Neither counts as an assertion failure.

[observed] The clean 378c10b8 group check including the order replay
and runtime scratch bridge completed with 85 three-arm tests, 5,184
observations per arm and 191 refused mutations. Each library build
approved 649/1,183 sites. The integrated core suite passed 887 with
19 ignored and Drift passed 16. This receipt covers the scratch bridge,
before the hash, checkpoint planner, map test and saved column additions.

[observed] The restore planner automatic audit returned 1, with 62
refused, zero timeouts and one real gap. Dividing the word count by
four instead of five had the same answer through three input rows.
The expanded four-row test passed all three arms on the original.
The exact surviving edit now fails test_gc_restore_digest_options,
with Pilot reporting slice.at(22) out of bounds (len=20). Retain that
edit in the regular mutation suite.

## Registered writes and retirement

The write guard has four outcomes. A unique first mutable access
marks the resource, a shared first access also requests a clone,
and a repeat access reuses the unique value. A missing owner or
a still shared value on retry refuses mutable access. A weak owner
also rules out direct mutation. The K stamp carries the current mark
and digest option. Replacement publishes a cleared stamp before
releasing an old value. The DropResourceFirst fault reverses those
events, so a panicking destructor can interrupt publication. The
retained Rust code owns the payload, Rc lifetime, RefCell borrowing,
the revision clock and calls into the registered clone and drop.

On 378c10b8 the private ownership, revision boundary and interrupted
replacement tests passed optimized, checked sanitizer and Pilot
execution. All 16 targeted edits were refused. This is only the
private part of the test suite. The later Rust trace and integrated
run must pass before these paths contribute to the ledger.

A focused native harness linked the generated ABI to Rust with only
the covered bodies replaced. It passed 28 tests with one upstream
ignore. It included the two replacement laws from edges.rs, staged,
paged and scratch cases and seeds. Four Rust fixture cases and a
seed recorded 151 events in a separate instrumented copy. K matched
44 mark comparisons, 42 unique first writes, 28 repeat writes, 27
replacements, nine copies and one interrupted release. The four
three-arm tests and Wasm replay passed. All 16 targeted edits failed
in the extended tests. The World production library at this step
built on both targets with 663/1,220 sites approved and 557 residual.
This focused harness does not replace the full Cargo and Drift check.

The additional kmutate sweep of writes.lsrk returned 1 after refusing
40 of 41 edits, without timeouts. At line 37 the changed digest value
is ignored for an absent digest. The constructor canonicalizes it to
zero. See mutation-survivors.tsv and test_gc_stamp_boundaries.

## Resource directory

The Store dependency is the function gs_listed_slot from
game/store/base/component.lsrk at 887c49379, copied unchanged.
The full Cargo recorder also confirmed the earlier 151-event write
trace byte for byte. The directory observer records the ordinal of
the actual matched registration through pointer equality on borrowed
entries. It never uses function addresses as persistent identities.
Five sealed bindings and nine paged bindings occurred in 23 rows.
The 75 lookups include real list and ordinal pairs. Private cases
exercise duplicate ids, checked addition and missing lists.
The separate kmutate sweep of directory.lsrk refused all 12 edits
with no timeouts. Thirteen targeted edits to the directory and
Store lookup were also refused by the combined replay.

## Owned string columns

The first observer expected &World where Sim::world returned Read.
Expanding the same query at both call sites lets each use its proper
receiver. The original component law and one seeded fork then passed
under rustc. The final recorder includes all 20 constructor inputs
before ownership moves to the store. A later spawn supplies one more
insert. The 372 events include 204 value observations, 85 alias tests,
25 counts, 21 insertions, 21 takes, eight appends, four shares and
four start or end markers. Three tests passed on optimized native,
checked sanitizers and Pilot. The Wasm replay matched and 19 targeted
edits failed tests. The Wasm driver approved 79 of 141 sites.

The fixture uses 4,096 bytes and nine u32 control words. It measures
page sharing through simultaneous live string pointers, then projects
that comparison to a boolean. The K counters check final release and
never model the Rust allocator. The first law of miri.rs still needs
the Drift bodies, guard relocation, history and save/load comparison.
The replay used ordinary rustc. No Miri or performance result follows.

## Three-history scratch proof

The observer in oracle/proof records each actual hash operand separately
and places a drop sentinel before each history binding. Rust scope exit
drops each history just before that sentinel. This observes the release
order on successful iterations and early returns without inserting
explicit drops. The three original proof cases and one seed passed.
One test that requires exact attribution is ignored upstream.
Fourteen proof calls supplied 509 events with 37 tick attempts, seven
normal exits and seven discrepancies. Two K tests passed the three
native arms. Wasm matched and 21 targeted edits failed. The private
test retries malformed completions without losing the outstanding
request and checks the u64 maximum tick budget.

The initial standalone observer compile used unrelated Cargo paths
and reported E0463 for exact_game_core. Adding the direct archives
alone still omitted libm. The full matching dependency set passed.
The clean harness uses the Cargo JSON captured by columns/check.sh.
The integrated native harness passed 19 tests with one upstream ignore.
This is a focused run and does not update the group receipt. The
library built for both targets. Wasm approved 692 of 1,253 sites.

The earlier 85-test World count omitted two separate order controls
that also passed. Future receipts derive the total from each parity
log including order/control.log and record those counts separately.

## Liveness after index reuse

A live generation zero and an absent slot must differ in the table
lent to Pages. An entity key in the directory orders the index first
and generation second. The liveness table uses the index as a subscript
and stores a tagged generation. A fresh loan must also clear the old
tail because the preceding use could have been on a larger history.

The original Rust case and a seed gave six worlds with 27 spawns,
11 despawns, 36 inserts, six saves, loads, prunes and final comparisons.
The K fixture uses 278 u32 World words, eight u64 live entries, a
1,156-word page pool and 16 rejected keys. Each loaded root and its
source release all pages. All seven tests passed the three arms. Wasm
matched all 104 events, with 579 of 1,340 sites approved on the driver.
The save comparison covers the map bytes only. No timing result.

All ten targeted edits for the EntityMap replay failed tests, including
an index-only match, admission of an out-of-range key and exchanged
encoding words. The liveness loan also has separate short storage,
truncated header, exact capacity and stale suffix controls.

The separate kmutate run of proof.lsrk exited 1, with 135 of 137
edits refused and no timeouts. Both survivors at line 34 change
only an argument copied to an unused return field. gc_proof_finish
reads the discrepancy flag and count from gc_sim_prove_scratch.
The report reads the pre-step tick from state[2] and never overwrites
it from that result. Both cases are in mutation-survivors.tsv.

Capability lookup now runs through K in the joined adapter. Four
Rust cases (three original boundary tests and one seed) produced
102 lookups, 62 misses, 150 shared type probes and 19 exclusive
accesses. Two three-arm tests and the Wasm replay matched. All ten
targeted edits failed. The isolated World adapter passed the four
cases with byte-identical logs and 19 broader tests with one ignore.
The current receipt predates this extension.

[observed] On 2f0700f0 the new resource guard paths passed seven
three-arm tests. Wasm and the adapter matched all 1,014 observed
clock, hook and resource operations. A sixth Rust probe unwound
two nested readers and a writer and reacquired the same slot after
each panic. All six cases passed through both the stock and replaced
implementations. The new post-suite check also repeats the four
capability cases against the joined archive.

[observed] On 2f0700f0 the separate kmutate audit of
capabilities.lsrk seeded 34 changes and the public replay and guard
controls refused all 34, with zero timeouts.

[observed] The first owning-row kmutate sweep crossed the Update 3
rollout and exited 1. Of 262 edits, 243 failed tests, none timed out
and 19 survived. Two new controls cover the physical stride, a missing
page, one byte short of a second page, copying row 63, a shared Loose
release, the second snapshot index, manual and automatic accounting,
invalid edits on occupied short rows, a column overlapping the counters
and a corrupt length that would read the next tag. All five tests
passed on Update 3. All 19 surviving changes then failed tests when
applied individually to the same input.

[observed] The 2,000-entry Rust map and a 35-entry high-word seed
matched the Wasm replay. The first fixed local placed a 344,048-byte
frame on a 65,536-byte stack. The host now lends the 43,000 words
to the K owner. The two shorter native parity cases passed, covering
the seed, a zero-sized set and three callback failures. Twelve
targeted changes each returned a mismatch on Wasm. A zero high word
changed only the seed's first digest. The large three-arm test is
still running and has no receipt yet.

[observed] Thirteen public first_difference calls produced nine
typed comparisons. Both absent and both shared avoided the callback.
The two one-sided rows gave opposite label orders. Replacing with an
equal value still called the typed comparator, which returned None.
The adapter matched the public trace byte for byte. Two three-arm
tests passed, Wasm matched and all ten targeted edits failed.

[observed] The first miri.rs test supplied twelve frames of 150
bodies each. The replay matched the raw position and velocity
words for every row, including the late fork after the parent and
checkpoint dropped. Both three-arm tests passed and Wasm matched.
Each of 14 targeted changes built and produced a mismatch, including
a truncated copy, stale checkpoint, wrong selection and missed
last edit. Rust still checks the full simulation hashes. This
ordinary rustc test does not establish Miri soundness.

[observed] The direct Transform fixture starts with an empty query,
allocates 32 slots and reuses six, including indices 0 and 31. In 360
public operations the recorder observed 43 inserts or replacements,
six stale insert panics, 30 successful and 28 absent removals, 120
reads and 83 returned rows across six scans. The first combined
fixture command used transform_test.lsrk. Correcting it to the emitted
transform_tests.lsrk gave two three-arm passes, the same answers on
Wasm and 14 rejected edits. The second test checks short loans and
exclusive staging. This remains a partial World specialization.

[observed] The three parentless fixtures passed. K matched 4,095
poses per tick for four ticks and all three cost samples. The cost
test ran 40,960 writes across 80 held pages. Both Wasm replays and
five three-arm tests passed. Each of 16 targeted mutations built
and returned a mismatch. The observer retains Rust's original
query versus page and fallback versus walk assertions. K compares
a single resulting sequence and a separate counter replay.

[observed] The Transform guard fixture made 293 observations across
24 rounds including 72 rejected overlapping loans, 52 changed values,
eight equal comparisons and 12 unconditional assignments. The Rust
revision advanced 22 times. New tickets distinguished repeat writes
from initial touches even when a released slot was reused. Both
three-arm tests and the Wasm comparison passed. Fourteen targeted
changes each failed at least one test. Comparing raw bits in place
of f32 equality changed the result for zero or a NaN.

[observed] The 11:33 snapshot completed at 12:34 UTC. The reconstructed
library at b4e08f0b1 and the tested joined.lsrk have SHA-256
72f4ee30cc6500911ccba25e5922e04233de9ec88982fe2f6d5ba91ff28d1fd1.
Every lead adapter source matched as well. The updated receipt names
the eight integrated paths. The two order controls count separately
in its 121 tests and per-suite breakdown. The public resource and
capability traces reproduced the unmodified Rust calls.

[observed] The Count watch on Step number 100 selected index 116
and reported the values 128, 465364992, 2006773888 and 2545809408.
The dense and ordinary Rust traversals reported all three transitions.
The omitted-watch fault produced zero entries. The panic at tick
three preserved hash 18259018510607673203 in the open checkpoint.
The smaller 12-row layout held hash 16391321307849929855.
The four Rust controls passed. K matched both layouts on native and
Wasm. The two 12-row controls passed the three arms. Fourteen
mutations built and failed a comparison. The first row in this game
has zero Count and Step. The checkpoint comparison alone cannot
show where its write occurred, so the control watches that first
write as well as checking refusal of subsequent ticks and reads.

[observed] The automatic Transform guard sweep exited 1. Of 124
edits, 104 were refused and 20 survived. The new refusal case
holds the second slot after releasing the first, checks a zero-row
reservation and an absent read, tries a zero-length marks slice,
and tests four invalid metadata states on a copy. All three native
three-arm controls passed. A second sweep is in progress.

[observed] The unchanged dense digest control at bd6fc9283 passed
16 three-arm tests, 21 initial worlds, 1,912 steps and six digests
on native and Wasm. Its 27 compiled mutations were refused.

[observed] The two original dense reader tests and a 12-row
control produced 162 pairs of frames. Native and Wasm matched
160 frames and refused both missing-last-row seeds. Four native
three-arm tests cover the 1 and 12-row layouts. All 16 targeted
edits built and caused a mismatch. At tick 36 in the 513-row case,
index 468 appeared in the subtree and marked lists with no live
pose. The last layout replaces index 468 in the empty page instead.
It adds a Count scope without removing a previous one. The two
cases distinguish removal, reuse and previous absence.

[observed] Four Rust cases regenerated six checkpoint traces and
eight pairs of compressed and plain saves. The [history replay](oracle/checkpoints/replay.lsrk)
matched 1,959 steps on native and Wasm. It rejected the short run
at tick zero in both schedules and the shared-page seed at tick
400 or five. Three eight-tick cases passed all three arms. Twelve
targeted changes compiled and failed comparisons. The wire digests
check the Rust fixture only. K matches the ordinary game across
the save boundary without dropping and reconstructing its world.

[observed] The second automatic sweep on 2f0700f0 refused all 124
edits to transform_guard.lsrk. No timeouts and no survivors. The
new standalone World archive and the 175-source production join
each rejected 37 adapter skips. The unmodified controls in this
separate test executable passed 23 with one upstream ignore.

[observed] The generated native staging comparison on seed
0xa92e84325a8744fc matched 1,048,576 calls per entry. There were
336,227 accepted values, 210,121 column errors, 209,092 short
reads, 125,092 trailing values and 168,044 duplicates. K and the
Rust game committed the same 524,288 handles and 336,227 Transform
rows. The staging build approved 76 of 214 sites. Seed and counts
come from the executable in generated/counts.json.

[observed] Both K targets wrote the same 16 files as the Rust
dense fixture, including both encodings and both save points
for four layouts. The comparison covered 332,591 bytes per
target. Four three-arm checks passed and all 12 changed Wasm
writers produced different bytes. This focused run does not
replace the last complete World receipt.

[observed] Reload matched 1,824 hashes per target across all 16
plain and compact saves including the state immediately after
load. All 12 Wasm changes were detected. The four short three-arm
tests passed. The native generator matched 262,400 accepted hashes
and 786,176 refusals of the single-row fixture. The comparison
observes admission and hash. Generic game reconstruction, public
load errors and component migration remain outside this fixture.

[observed] The lead bridge no longer interns scratch keys in a
host hash map. K selects the type comparison, admission or default
construction. The 10 original ownership traces include 405 loan
requests. The nine three-arm checks and Wasm replay matched them.
The standalone overlay refused 38 omissions, including the new
search and the bounded decode loan. Six targeted edits failed.

[observed] The automatic scratch_search sweep refused 23 of 23
edits with no timeout. The display replay matched 1,767 bytes
of trace on Wasm, passed two three-arm tests and detected all
14 seeded changes after adding a two-byte scalar with an even
leading byte. The full scalar comparison matched 1,112,064
names. The updated World bridge refused 39 skipped bindings.

[observed] Message, cue and pose break admission matched all
16 attempts across setup, tick and two boundary calls. The
frozen refusal takes precedence over an unknown cue. Both
three-arm tests passed and the Wasm replay matched 1,000 trace
bytes. All 14 targeted changes failed. The adapter matched the
original refusal messages and counters, passing 24 controls
with one upstream ignore and detecting 40 omitted bindings.

## Message, cue and break admission

The first automatic mutation sweep of emission.lsrk refused 72 of 79
edits. The missing assertions covered the split and size on invalid,
lookup and successful replies. The remaining cases wrote a redundant
prefix or initial offset. After adding checks and using the offset
on the message path, one write was still overwritten (77 of 78).
All three labels now append at the running offset. The clean three-arm
tests passed and the final kmutate sweep refused 76 of 76 edits with
no timeout. The runtime adapter audit observed all 40 binding omissions
on the original focused build. These checks await a full World receipt.

## Executing the proof games

The later closed-game replay uses the same 509 events as an independent
comparison. It executes 14 calls and checks all 111 hash words, seven
disagreements, their ticks and the active scratch keys. The caller
retains its live slots across consecutive proof invocations. Each
temporary history starts with its own cleared values. The delayed
case distinguishes losing the derived row on load from retaining it
on open. The complete trace passed the three native arms and Wasm,
and all 12 callback, history and hash edits failed comparison.
The general Sim adapter still supplies history operations. Keep
the upstream exact-attribution case ignored as in the pinned source.

## Access refusal messages

Eleven observed attempts compare unset reads and writes, conflicting
guards, including try_resource, immutable content with a Unicode name,
and the frozen-world restriction ahead of content policy. The focused
check matched 1,576 bytes on Wasm and passed both three-arm tests.
Twelve targeted edits failed. The standalone joined build approved
803 of 1,475 sites on both targets and emitted 107,530 bytes of Wasm.
The bypass control ran 25 tests and retained one upstream ignore.
All 41 omission probes failed their tests. The original boundary
hook that attempts a write reached the new diagnostic call first.

The automatic resource_text sweep refused all 44 edits with no timeout.
The revised emission check repeated its two three-arm tests, 1,000
Wasm bytes and 14 targeted mutations.

## Separate games, load and checkpoint

The first scratch restore Wasm build failed the Lean cutpoint check
at gc_example_restore, with 861 of 1,427 approved. Binding the field
as a local left the same failure. Separating the forward and rewind
loops and sharing the hash comparison passed with 884 of 1,436.
The original Rust control passed and the K replay matched its 492
save bytes and 27 hashes on the three native arms and Wasm. Ten
Wasm edits reached their expected byte or history comparisons.

## Scratch edit boundaries and poison

History's production transitions and the saved-state codec drive the
two original boundary tests in a separate replay. The callback trace
matched 35 observations, including the additional rebuild only on
load. Each path wrote the same 564 bytes. The escaping callback case
checks both the completed tick count and the Poisoned status. Wasm
and all three native arms agreed on 1,128 comparison bytes and ten
targeted changes failed. The earlier caught-panic test continues
through the existing callback replay. Rust still unwinds the calls.

The automatic scratch_text sweep encountered two nonterminating
edits in the binary search. Replacing lo<hi by lo<=hi stalls on a
one-sided interval. Replacing hi-lo by hi+lo can choose a midpoint
outside the remaining interval. I stopped both native mutant arms
for edits 30 and 75. They are not successful comparisons.

## Scalar boundaries on 9d7587d8

Two more edits in the first sweep stalled and I stopped their arms
as well. The original run spanned compiler pins, reported 211
refusals and 11 survivors, and includes the four manual stops.
The search now allows at most one step per escape boundary. Tests
exercise the escape predicate, the output length on error and
each UTF-8 width directly, including values normally escaped by
Rust. All 1,112,064 scalar comparisons, three native three-arm
tests, 1,767 Wasm bytes and 14 targeted changes passed. Of 224
fresh automatic changes, 222 failed without intervention. The two
[equivalent edits](mutation-survivors.tsv) change the pivot and
the last leading-zero check.

The separate full 2,000-entry and 35-entry paging tests also
completed on all three native arms. This run took 10,011,831 ms
of wall time including pauses for other checks, so it is unsuitable
as a timing baseline.

## Tick after a caught panic

The expanded callback observer retained all original assertions.
It recorded the next step after both caught panic variants. The
Rust test run passed nine tests with the original ignore. K matched
193 events on the three native arms and Wasm, with two native
tests and 19 rejected edits. The two new edits substitute the old
type or a different next value. The coverage publisher waits for
a full receipt with both this trace and all scratch edge cases.

## Whole-game results of staging

The five stock and seeded controls passed, with 2,164 unchanged
events in five traces. The separate replay now matches all six
Sim hashes and two 524-byte saves in the two original cases that
use them. One native three-arm test and Wasm matched 2,456 trace
bytes. All ten targeted edits reached the expected rejection.
The receipt generator checks the frame digest, hash list and each
edit before publishing the expanded replay.

## Whole copy trace with Views

World's held-page counters now drive gc_sim_copy_audit from Views.
All 41 worlds and all 150 snapshots matched on optimized native,
ASan/UBSan, Pilot and Wasm. The two three-arm batches passed 14
and 29 tests, including two private controls. All 20 targeted
changes failed. This extends the 12-world three-arm check. The
first receipt after b7979ac57 still exercises the earlier scope.

## EntityMapGame frame and load

The debug Rust observation records the 640-byte save and both
Sim hashes. World and Pages construct the game and write the map.
Saves writes the whole frame. After a byte comparison the replay
loads that K frame into fresh storage. One native three-arm test and
Wasm agreed on 656 bytes, and all 12 targeted mutations reached
their individual rejection conditions. The claim writer waits for
a full receipt with the wide map, the Views audit and these hashes.
