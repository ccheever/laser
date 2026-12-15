# Provider audit response

## I1 — Parsed host and raw prefix

The unmodified Rust provider returned 302 for
`http://127.0.0.1./cb`. The previous K replay failed case 61.
It also disagreed on escaped dots, Unicode dot variants and an
ignored suffix. The generator now combines 19 host spellings with
six paths, queries and port boundaries. It compares the entire
Location value including the normalized authority, and compares
the final journal in every trace.

id_http_host checks the raw origin prefix against the allowed host,
then checks that the suffix leaves the normalized host unchanged.
One final dot is valid on the IPv4 literal. A second dot, a trailing
dot on localhost, alternative IPv4 spellings and expanded IPv6
loopback spellings fail. The implementation handles percent decoding
and ignored scalars in the suffix. A separate development probe
swept the non-ASCII scalar range as a suffix of the IPv4 literal
with the pinned Rust URL parser. The replay checks both endpoints
and neighbors of the ignored ranges. This comparison is scoped to
the provider's three HTTP origins and configured callback schemes.

## I2 — Exact expiry

test_id_expiry_edges calls both grant lookups at ticks 9, 10 and 11
for a deadline of 10. It bypasses pruning so that an expired entry
can still be present, as after a bounded maintenance pass. A bad
verifier spends a live code while an expired code is left untouched.
The access check inspects the response status. These observations
separate both comparisons from the pruning rule.

## I3 — Query, authority and long durations

Trace 23 includes the one-character query and `notes://lo gin/cb`.
Traces 43 through 45 obtain codes and redeem them with lifetimes of
18,446,744,073, 18,446,744,074 and 2^62 seconds. test_id_long_lifetime
checks the stored nanosecond deadline below and above the conversion
limit. This catches changes in either direction even when the HTTP
response is unchanged.

## I4 — Refresh ordering

test_id_refresh_sort checks that a timed grant goes before a refresh
row and that a second refresh does not. The test calls id_earlier
directly because id_insert skips the sorting pass for refresh rows.

## I5 — Host clock overflow

A Rust probe adding 2^63 seconds to Instant::now() panicked with
`overflow when adding duration to instant`. test_id_clock_overflow
failed against the old saturating code. The host supplies the result
of the platform clock's checked addition. K checks it after grant
and fault handling, returns -4 on an unrepresentable access deadline
and the adapter restores the panic. The expired-token override still
sets the lifetime to zero. A representable deadline beyond the u64
nanosecond observation window stays live up to that window's limit.
The equality change in id_until is equivalent because adding the
remaining distance already yields u64::MAX.

## Host ownership

The lib.rs row is partial at rung 3. Rust owns the listener, accept
loop, stream operations, threads, mutexes, condition variable, waits,
wakes, joining, clock and entropy. K owns provider state, service
phases and the hold epoch. The protocol row retains its integrated
claim after the redirect correction. Original tests remain replayed.

## Reapplying the audit changes

Both deadline mutations failed case 123. The refresh comparison
failed case 126. Both query and space mutations failed case 61.
Raising the seconds threshold by one trapped on multiplication
overflow. Lowering it by one failed the stored deadline comparison
in case 127. The latter change was previously thought equivalent.

## HTTP parser follow-up

The wire sample accepted ten changes. test_id_read_header_edges
distinguishes nine of them on individual replay, including an invalid
UTF-8 byte, incomplete start lines, a bad leading CR, LF-only headers,
a truncated terminator and a complete buffer with a shorter end bound.
Two changes read past the loan and trap. Restarting the delimiter scan
from byte 3 costs more on a growing prefix but returns the same result.
The equivalence table records the cursor invariant.

The fields sample forced the invalid-scalar branch to false at line
24. The decoder then treats an error length as an absolute byte index
and stops making progress on malformed UTF-8. The replay exceeded
70 seconds. This is recorded separately from ordinary rejections.

## New mutation sample

The [second sample](oracle/kmutate.tsv) used seed 17 on all nine
implementation files. It rejected 330 changes initially. Of 29
survivors, 21 failed individual replay with added tests and eight
preserve behavior as described in [the table](mutation-survivors.tsv).
The separate timeout is described above. Additional tests exercise
the ordering of different grant types at one deadline, mixed-case
configured schemes, the maximum callback size and punctuation,
short saved records and pruning before log reads. When the same
operator appeared twice on a line, each occurrence was replayed
separately. On the port check only the first comparison is redundant.
On the status check only the second comparison is redundant.
