# Queue audit response

The independent review confirmed both implementation rows and all five
replayed test rows. The revision under test is e648adcf3 on compiler
9d7587d8. The implementation uses the same shared providers as the lead.
There is no group-owned vendored base file and no row for queue in
STALE-BASE.tsv. The lead owns the game/data snapshot that the audit
compared with Rust for UTF-8.

## F1. Unwritten first handle

The old test handed K a zero at index zero, hiding a missing write of
zero. I ran M09 with the new test before adding it to the fault list.
All three arms failed test_gc_queue_dirty_tables and the replay returned
87/88. The test starts with events [99, 99, 99] and arguments [88, 88].
At tick 3 against [1, 5], events must become [0, 2, 1] and both argument
slots must stay at 88. A second call checks every slot of both outputs
when an argument is appended. The native generator now also dirties
both tables for every case and checks the untouched argument loan.

The default check seeds M09 by starting the prefix loop at 1. K already
wrote handle zero in the correct implementation.

## F2. Returning the Rust answer

The original 20 early returns remain. A second set of 20 tests changes
a result after the native function has run and reported success. The
scratch builder instruments a separate debug copy of the generated
bindings. Each process arms one entry and one binding. The scope ends
on method return, including unwind. It covers helper calls made by that
entry. The probe requires the ordinary public result to match stock,
the selected binding to report the change, and the changed process to
exit successfully with a different public result. Returning the Rust
answer without calling K misses the marker. Calling K and ignoring its
answer leaves the result unchanged. Either fails the check.

| Entry rewritten in the audit | K result changed by the probe |
|---|---|
| is_paused | Toggle the pause bit |
| inject_input_fault | Route the fault to backlog |
| input_cursor | Change the returned serial |
| release_inputs | Keep a page that should be retired |
| is_attached | Invert the attachment answer |
| check_capsule_inputs | Admit a reserved topic |

The complete entry-to-binding list is in oracle/skip.py and the executed
pairs are recorded in evidence.json. Release builds use the untouched
bindings. The direct Rust comparisons also use the untouched bindings.

I also rebuilt a scratch adapter with the six answers computed in Rust.
All six public answers matched stock even with the result fault armed.
None produced its K marker. The standard probe failed at the first one
with `AssertionError: ('is_paused', 'gc_sim_is_paused', 'missing K call')`.
I checked the other five independently in the same build.

## F3. Zero frame length

Both wire writers now call gc_queue_frame_fits. The size takes zero on
overflow. test_gc_queue_typed_loan obtains that value from the actual
message size calculation with a payload length of 4,294,967,274. Even
the largest destination must reject it. A 21-byte frame fits exactly
and a 22-byte frame fails in the same space. The targeted M15 edit
drops the nonzero condition from this shared test. The writers check
the result before touching the destination.

## F4. Admission at and above 4 GiB

I reproduced the inferred difference with the wide case in
oracle/bypass.rs before changing the adapter. Stock printed `true 0`.
The original adapter exited 101 at data/src/codec.rs:111 with
`a length fits in 32 bits: TryFromIntError(PosOverflow)`.

The regression uses an actual zeroed 2³²-byte vector with an ordinary
topic. The simulation owns the allocation but does not touch the body.
It admits another press, checks for pending development messages and
starts capsule recording. This covers both an oversized field and a
pending queue larger than one wire loan without filling physical memory.

Typed admission now lends the tag, timestamp and relevant topic prefix.
Press validation compares name chunks in K and retains only handles to
the distinct names requested by K. A typed recording pairs a K-written
header with the provider's original event clone. The cursor, enqueue
tick, release decision and byte charge remain K results. Only the debug
usage query asks Data for a canonical encoded size, matching the timing
of that request in stock Rust. A value that Data cannot serialize can
still be queued. The test does not clone a multi-gigabyte recording.

## F5. Admission cost

The adapter previously rebuilt both tables on every event. K now asks
the provider for one tick at a time, beginning at the tail. It computes
the stable insertion index by upper bound search for each affected
table. A tail append needs one reply on a nonempty table. The provider
performs one insertion per affected table. A middle insertion still
shifts the suffix. Press checks still visit the pending actions.

The generator compares the new search with Rust partition_point and
checks the existing table API independently. The paired release bench
adds ordered message admission and readback at 5,000, 10,000, 20,000
and 40,000 events. It checks every returned event and records samples in
scale.csv. This workload has a different profile from the reviewer's
debug-library measurement.

| Messages | Median stock ms | Median integrated ms | Stock bytes requested | Integrated bytes requested |
|---:|---:|---:|---:|---:|
| 5,000 | 43.89 | 13.69 | 3,260,800 | 4,302,240 |
| 10,000 | 123.85 | 28.09 | 6,522,240 | 8,605,472 |
| 20,000 | 276.11 | 48.62 | 13,045,120 | 17,211,936 |
| 40,000 | 1,425.94 | 54.76 | 26,090,880 | 34,424,864 |

These are medians of three timed rounds after warmup on a shared
Linux host. The extra bytes include typed event pins and larger trace
rows. This measures a tail append. It does not bound middle insertions
or the cost of many distinct presses.

## Mutation search

The ordinary check rejected all 69 targeted changes, including M09 and
the shared M15 condition. The separate kmutate search ran every file.
It rejected 40/40 recording, 40/40 log, 39/40 inputs and 27/27 owner
changes, with no timeouts. Its exit was 1. The only survivor changed
`<13` to `<=13` on a pointer event. Exactly 13 bytes contain a tick,
player and kind tag, leaving no pointer body. Both versions refuse it.
The table also retains the earlier equivalent Content flag edit. The
provider reads that flag only if supplied is false.

## Reproduction and coverage

The archived Linux x86-64 run of e648adcf3 passed with 41,621 unchanged
file and symlink entries. The standalone build worked without RUST_TREE.
The current compiler is 9d7587d8 and the Rust reference used 1.100.1.
[The receipt](evidence.json) records the exact pins and executed counts.
The revised checks passed 91 cases on each K arm, 887 core cases with
19 ignored, 147 dependent Replay cases and seven two-contact cases.
The observer ran all 25 assigned cases. The new controls detected 20
omissions and 20 changed native answers. The generated differential
ran one million cases per byte entry. The 189-source shared join passed.
The aggregate ledger contains each assigned path once with matching
newline count and status. Both source rows remain complete at rung 3
and all five test rows remain replayed at rung 3. No queue row remains
partial or untouched. This revision has not been rerun on macOS.
