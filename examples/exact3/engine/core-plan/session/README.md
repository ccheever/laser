# Session group

CpSession is the exclusive native writer. The K helper receives the
same stores synchronously in the test build. Drop the generated session
to release all of its arenas. Use `./check.sh` here for this group's
differential checks. The unmodified linked Rust plan, core, linker
and contract compiler produce fresh answers each time. See coverage.csv
for which bodies the group has reached.

The owner sends ten u64 message words, UTF-8 bytes and a payload of u64
words. All fields are borrowed only during send. Word 0 on launch is
raw f64 clock bits. The remaining inputs are the presence of a host
column, the admission decision needs_session and the product selection.
After launch, op 1 reads the clock, op 2 advances by the delta in
word 0, and ops 3, 4 and 5 attach, look up and remove a sub-arena.
A slot identity includes generation in the top half. Results use
explicit presence to support any child u32. Status 1 rejects launch
time, 2 rejects a missing column, 3 rejects nonfinite delta and 4
rejects overflow. Status 6 signals capacity and 8 malformed input.

Ops 6 and 7 open and close a UTF-8 modal id. Closing returns whether
the id was present. Opening moves an existing id to the end. Op 9
appends a UTF-8 journal line even in a stateless session. Op 11 restores
one command at the front. Pass its name and one opaque word per argument.
The oracle uses raw number bits. Op 12 drains all commands (mode 0),
the supplied name (1), or name and arity (2). Word 0 supplies mode and
word 1 arity. The count comes back in word 0. A failed drain preserves
both sequences. Op 15 tests whether frame, measure or an active hook
requires geometry. Word 2 reports hook presence for this call.

Ops 8, 10, 13 and 14 read modals, journal, commands and the last drain.
Pass a row index and word offset in words 0 and 1. K returns the row
count, the requested row's width (zero if absent) and up to eight words
from that offset. The row starts with the UTF-8 length in the high
half and argument count in the low half. Packed little-endian bytes,
zero padded to eight, precede the argument words. Drop the owner to
release all sequences. Copy drained data before another successful drain.

A sampled turn begins with op 16. Supply presence and the sampled f64
bits. K returns a tentative time without changing the public clock.
End it with op 17 and an acceptance flag in word 1. Word 0 receives
the resulting public time. Nested samples and concurrent advances are
invalid. The integrated adapter keeps the Rust graph's clock copies
in step with the result of each K call.
