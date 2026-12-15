# Response to the independent observation audit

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
loan and reversed insertion. The lead's work.lsrk still calls the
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
`python3 oracle/recheck.py`. The raw logs and recheck totals are under
oracle/sweeps.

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
