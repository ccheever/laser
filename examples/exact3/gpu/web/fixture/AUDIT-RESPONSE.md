# GPU web fixture audit response

## F1 — GPU availability

The frame library row is now rung 2. The audit host reported
`no adapter` for both implementations. Its dependent result remains
unconfirmed. The replies writer and two replayed files keep their
integrated evidence.

The check still runs the full WGPU suite. On a missing adapter it
also runs that suite on a fresh copy of unmodified Rust. Both must
report the missing adapter and the same failed test names before it
records unavailability. No dependent passes are claimed in that case.
A different failure makes the command fail.

## F2 — Panic payload

The new profiles client reproduced the unwanted assertion prefix for
kinds 4, 8, 9, 255 and u32::MAX. A zero size from K now triggers the
literal `unknown acceptance case` panic. The check compares the actual
panic payloads with unmodified Rust in both profiles.

## F3 — Overflow in release

Before the fix, release Rust returned a frame at slot 268435456 while
the adapter panicked. K now has a wrapping entry point as well as the
checked one. The debug adapter selects the latter and the release
adapter selects the former. Both call the same frame builder. The
profile client compares full encoded bytes or a panic string for
42,949,671 through 42,949,674, 268,435,456 and u32::MAX. A K replay
checks handle 1,073,741,824 in the reported example and handle 4 at
the first overflowing slot.

## Mutation coverage

The last six rows of oracle/mutations.tsv change the instance length,
uniform offset, buffer usage, vertex offset, coordinate divisor and
checked slot guard. The three-arm check requires a failing test for
each. The independent sample uses kmutate seed 17 on both files.
The three unchanged outputs in replies.lsrk concern unused arena
capacity, the unused input extent of the generator and the web
validation flag. See mutation-survivors.tsv for their scope.
