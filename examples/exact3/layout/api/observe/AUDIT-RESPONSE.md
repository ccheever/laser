# Response to the audit of 03cc742837

The audit found missing evidence for two rows and no incorrect result
in the original K on the reported inputs. The new cases obtain their
answers from the pinned Rust methods. The gate tests each of M3, M7
and M12 twice, first in K replay and then by rebuilding the native
library with just that edit and relinking the Rust job. A build
failure or a fixture that never runs cannot count as a refusal.

## F1 · Zero parent run

`ancestry_epoch_vectors` checks both the result of a single step
and the whole walk. It crosses equal and different epochs, parent
runs zero and one, and a parent present or absent from the accepted
roots. The parent's accepted fragment has the current epoch.
With a stale recorded epoch and run zero, Rust stops at the child.
With run one it continues. M3 incorrectly continues at zero.
When the parent is a root the mutated job returns true instead of
false. Row kind 7 checks all eight combinations.

## F2 · Resuming a sparse overlay read

`sparse_budget_vectors` builds 7,000 real children and records the
suspended cursor before every retry. The dirty endpoints are both
6,400. The retained overlays are 32 positions apart, so each costs
five units. The counts 51, 52, 53, 103, 104 and 105 cover both
sides of the first two yields. With 200 overlays Rust and K yield
at 1,664, 3,328 and 4,992. M7 resets the budget to 255 and yields
at 1,664, 3,296 and 4,928. Row kind 8 compares the exact schedule
and K checks every visited position. The old test only counted polls.

## F3 · Isolated serial

`isolated_serial_vectors` asks for the same layout in runs 4 and 5
with pass serial 40 and answer 10. When the isolated fragment is 9,
the serial stays 41. When it is 10 the job must adopt serial 77.
M12 leaves 41. The three new kind 1 rows include the first recording
and both second calls. They compare the complete observation, pass
serial, undo growth and the ordered arena operations. The matching
case performs four operations, the other performs none.

## F4 · The jobs interface

The installer no longer writes `job/cold.rs`. It checks byte equality
with the reference before and after integration. The audit's S3
configuration is now the normal build. The private adapter lends
the exact `&BTreeSet<usize>` required by the public method. K chooses
all keys and their order. The adapter checks strict ordering before
insertion, caches this return projection and drops it on a new key.
It never polls or retires from the projection. The authoritative
data remains in K's radix loans and saved pages. The lead request
in NOTES.md covers the same concrete return type for other consumers.

## F5 · Compatibility code and live witnesses

The two compact u32 checks remain named in
`rung2.compatibility_only`. They cover legacy callers. The live
edits change the radix leaf key and drop the overlap case from
`la_obs_poll`. The wide sparse schedule additionally tests the
live budget reset. Instrumentation of the actual jobs is distinct
from the extra K build that counts replay function entries.

## Adapter controls and limits

* The witness driver tries an early default and a Rust stub matching
  the expected result for every binding. The latter must pass the
  answer assertions and fail on a missing completed foreign call.
  The set includes three retained witnesses for older direct APIs.
* A separate linked build records successful calls from real layout
  and grid jobs. For S1 it then replaces the adapter's previous_child
  with the original Rust body and leaves the K name in a comment.
  The answers stay correct but the completed-call set loses exactly
  la_step_context_previous_child. The gate requires that difference.
  The grid suite still covers S2.
* When a directory fills its largest whole radix loan, the adapter
  supplies another. A K window combines both candidate lower bounds
  across overlay loans. Retirement uses one bounded count per loan
  and retains the aggregate size hint. A two-entry test limit forces
  spills, replacement, duplicate insertion, range changes, removal,
  maximum child and retirement without allocating a 32 GiB loan.
* The child range returns a wrapped upper endpoint and an overflow
  indication. The Rust boundary applies the build's own overflow
  setting before writing the dirty range. The four combinations of
  overflow checks and debug assertions agree with Rust on the return
  or panic and on caller-visible state.
* No grammar or byte decoder, floating-point operation, serde
  implementation or private base copy is involved. The producer
  test compares the shared table with the newest snapshot by bytes.
  The five coverage paths each occur exactly once across Exact3.

## Clean rerun

On macOS arm64 with Laser `3214567e49a7` and rustc 1.100.1, all
62 replay tests passed on each of four builds. All 67 fixed edits
failed tests. Both variants of each of 38 adapter bypasses were
rejected. The real jobs reached all 35 active entries. The stock
and integrated suites each passed 115 layout and 65 grid tests.
The 15 integrated probes matched 428 vectors and three dumps.
[Evidence](evidence.json) records the pins, counts and hashes.

# Response to the observation audit on 91ed8193

This records the earlier audit. The [current study](research.md) covers
the subsequent move to typed bookmark pages and the restored cold set interface.

The reviewer found three non-equivalent mutations in observe.lsrk.
Before these changes A3, A4, A5 and the separate A10 guard mutation
each passed 52 of 52 replay tests on native O3, ASan/UBSan and Pilot.
The K answers on the original programs agreed with Rust. The fixes
add missing inputs and require the gate to reject the four edits.

## F1. Accepted layout identity

In run 4, layouts of spaces 1 and 2 answer 10 and 11. Repeating the
first in run 5 must take the slow path, change the accepted hold back
to 10 and leave one question. The control answers 10 for both spaces
and leaves a pending match in run 4. See test_la_obs_accepted_again.
The Rust restart_vectors fixture records the before and after rows,
pass serial, journal delta and ordered arena calls for both paths.

## F2. Standing prefix on restart

After two measures in run 4, run 7 partially matches the first. Two
standing measures bring standing to two. Repeating the match keeps
one standing question and leaves spaces 3 and 1. The K sequence in
test_la_obs_pending_standing covers zero, one and two standing
questions. Rust checks both the equal and shrinking prefixes and
records the fragment IDs and reference changes.

## F3. Intrinsic flags

test_la_obs_input_flags holds the answer at (7, 8) and varies only
the final input word. All four bit combinations create distinct
questions. Each immediately repeated input must reuse the previous
question. restart_vectors makes the same calls using the two typed
Rust flags. These tests run with the original Rust bodies and again
over the K adapter. All 387 earlier transitions remain in rows.txt.

## Additional audit observations

* A10 now fails at replay. For each of the 192 valid flag words,
  the gate checks no allowed reason, each single reason, the actual
  reason and the complement of each nonzero actual reason.
* The 4 GiB issue was a limit inferred from the adapter. The job
  now passes handles to separately owned foreign strings. K emits
  literal windows and a list of copies with u64 offsets. The adapter
  no longer converts the complete byte count or leaf sizes to u32.
  test_la_obs_state_window covers a split literal, a logical insertion
  at 4,294,967,303, short plans, bad handles, offsets beyond the end
  and the signed address bound. All three real dumps must agree byte
  for byte. No multi-gigabyte string was allocated. The K ABI still
  limits the number of elements in each individual metadata loan.
* The lead session adopted the wide directory. la_obs_overlay_view
  gives jobs the sorted overlay keys, and la_bookmarks_clear now
  advances replacement and removal as well as whole-table retirement.
  retirement_vectors checks the release queue below, at and above
  its eight-value cutoff. children.rs remains partial because the
  jobs interface still borrows a BTreeSet that Rust materializes.
  The lead requests keeping that interface until jobs can change it.
* Observe has no vendored base copy. The producer join uses the
  lead's unit source helper and checks the shared table against the
  latest available base snapshot. The other groups own their copies.
  Each of the five Rust paths has one coverage row.

## Reproduction and mutation follow-up

The full gate adds the four reviewer edits, the ordered overlay view,
the window boundary and the u64 insertion offset to the previous 48
fixed faults. It requires an actual failed test for each. In a separate
native run I linked each of A3, A4 and A5 into the adapter and ran
restart_vectors alone. All three reached the intended assertion.

| Mutation | Rust and unmodified K | Mutated K |
|---|---|---|
| A3 | Parent run 5, pending 0, one question, accepted 10 | Parent run 4, pending 1, two questions, accepted 11 |
| A4 | Two questions, standing 1, fragments 22 and 20 | Same fragments, standing 2 |
| A5 | Two questions, second flags 1 | One question, second slot empty |

The seven fresh kmutate sweeps sampled 40 edits per production file.
274 of 280 were refused on the first pass. That classification includes
the deliberately broken merge at state.lsrk line 163 which stopped
advancing and hit the native CPU limit. It is separate from the fixed
fault gate. Six edits survived. The missing case was a full compact
table accepting an existing key while refusing a new one. The new
assertion in test_la_obs_bookmarks rejects the edit at children.lsrk
line 46. The other five edits are equivalent for the reasons in
mutation-survivors.tsv. oracle/recheck.py tried both less-than signs
on state.lsrk line 163. Changing the bounds guard fails, while choosing
between equal IDs does not affect the merge. The seven attempts and
their counts are in oracle/sweeps/rechecked.json.

# First independent review, historical results

The group ledger now lists four complete source files (836 Rust lines)
and one partial source file (500 lines). All five run through the native
K library at rung 3. The lead already removed the duplicate placeholders
and now validates the union of the group ledgers.

## F1. Overlapping retained ranges

Rust chains the prefix and suffix. Each starts from the same saved
position for that poll. When the dirty range is inverted, some positions
must be read twice. K now tracks the active range and restarts both ranges
on a yield. For E16, Rust returned two polls for 220 overlays and
changed(200, 100). The new replay failed before the fix. It now checks
the yield at 124, the complete order of 396 visits including the repeated
prefix after resumption, the two polls and the final replacement bitmap.
The compact and full-width cursors both have tests. The two new child
fixtures run against the original Rust body and the adapter.

## F2. Full-width child indices

The original K adapter failed wide_bookmark_vectors with
`observation index out of range` where Rust returned the pair
(4294967295, 4294967296). Raw indices, overlays and range endpoints
now travel as u64. Only the address of a word in a K slice uses u32.
A missing child and an overflowing successor are separate from a
valid u32::MAX child. E17 covers insertion, a duplicate, a larger value
and usize::MAX. The direct K tests also poll a sparse overlay at 2^32
without allocating a list that large. The old u32 session interface
remains available to the lead, outside the full-width Rust path.

## F3. The surviving chunk mutation

E19 records the original Rust result for 230 contiguous overlays. Both
cursors share la_obs_chunk. The tests check the first yield at 225 and
completion on the second poll. The deterministic gate changes the divisor
from 32 to 64 and requires a compiled test failure. A compile failure
does not count as a rejection.

## F4. Ownership of sets and diagnostics

K owns the live ordered overlay set, membership, lower bounds and
placement traversal. Rust no longer mirrors insertions into a second
live set or retires by iterating a BTreeSet. The public job/cold.rs
interface returns a borrowed BTreeSet. The adapter builds that view
on demand from K's ordered traversal and invalidates it on insertion.
**children.rs remains partial** for this projection and the lead's
compact session path. NOTES.md gives the migration and loan contract.

K now formats Option<NodeKey>, ObservedAnswer and IntrinsicAnswer in
la_obs_debug for both state dumps and mismatch messages. The adapter
supplies the foreign IntrinsicInput and MinMaxSizes fields and the job
owner's fresh answer or refusal. Only the reference harvest uses
reference_debug.rs. Tests check both box variants, intrinsic punctuation,
present and absent parents, maximum IDs, short writes and invalid tags.
The three stock-derived dumps and recorded comparison messages remain
byte-for-byte checks.

## F5. Reference ordering

The first direct K run accepted E25b's unsorted counts. The state
validator now requires strictly increasing IDs before any output,
including the exact input [5, 1, 1, 3] with holds [5, 3, 1, 3].
The test checks descending, duplicate and increasing IDs and verifies
no prefix was published on either refusal. The ordinary arena producer
supplies sorted counts.

## F6. Complexity

The runtime bookmark directory and overlay set share a compressed
binary radix tree with at most 64 branch decisions per descent.
Deletion recycles the leaf and its parent. The payload directory moves
only its last item when removing a slot. Tests cover sparse high bits,
generations, exact keys, gaps, duplicates, deletion, reinsertion, a full
loan and reversed insertion. At this review the lead still used the
original compact helpers, whose lookup and insertion can be linear.
Their storage layout cannot accommodate the new index without a caller
change. The group kept that ABI available and reported the remaining
work to the lead.

State rendering heap-sorts row handles in O(N log N), breaking exact
ties by original order. It radix-sorts the multiset of u32 fragment
owners in at most 32 linear passes. Reverse-order rows, ties, duplicate
holds and high-bit IDs have explicit tests.

## Other observations and controls

The recorder now observes retain and release calls at the arena boundary
in scratch copies. It excludes the separate transaction snapshot. All
155 record vectors include the length and ordered effect list. The K
replay checks all 16 operation slots, including unused slots. The adapter
reproduced the same 186 actions and 387 distinct transitions as Rust.

The bypass client links the generated Rust bindings to the native K
library. It must pass unchanged. It then skips each binding used by the
adapter individually by returning the default result before the FFI
call. The gate requires an assertion failure for every bypass and checks
the list against the adapter sources. The regular adapter and release
library are unchanged by this experiment. This group implements no
parser, deserializer, floating-point arithmetic or Unicode data table.

## Mutation follow-up and reproduction

Each of the seven implementation files had 40 kmutate seeds. Run the
command in README.md with each entry in SOURCES. The six surviving
edits and one timeout received a separate replay with
`python3 oracle/recheck.py`. The first review logs and recheck totals are available under
oracle/sweeps at 501c8a591.

| Initial outcome | Count | Final result |
|---|---:|---|
| Refused | 273 | Refused |
| Timeout when a cursor kept yielding | 1 | Fails immediately on a poll beyond Rust's count |
| Accepted a parentless non-root or dropped the empty-index guard | 2 | Both refused by new cases |
| Equivalent | 4 | Reasons in mutation-survivors.tsv |

One compact clone-list call gained explicit widening conversions during
the sweeps. Repeating its recorded false-condition mutation on the final
source failed one test. Repeating M6 on that source failed four tests.
The final archive replay passed on native O3, native ASan/UBSan, Pilot
and Node Wasm with the Rust reference variables unset. All 94 production
functions ran. The separate radix stress command in README.md matched
one million operations and lower bounds against Rust.

The full gate ran from a Git archive of layout/api at 9ba96af9e,
using compiler 2f0700f0 and rustc 1.100.1 on macOS arm64. The directory
digest was unchanged after the run. It rejected 48 deterministic faults
and all 34 binding bypasses. The original and integrated suites each
passed 115 layout and 65 grid tests. The subsequent changes to two
existing replay cases were checked separately on all four targets of
the replay. The production source digest matches the final checkout.
The earlier audit's Linux result predates these changes.
