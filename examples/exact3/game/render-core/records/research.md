# Counted records, membership and clip ownership

The 693 vector rows compare record encoding, scissor rounding, clip
reuse, replacement of duplicate counts, membership, probe counts and
the independent changes in pose subscription and counted membership.
Short loans and stale clip tokens must leave prior state intact.
The first mutation run showed that returning the first row at or
after a key does not by itself rule out a full scan. A three-node
fixture now distinguishes the number of comparisons and checks that
a short arena cannot publish a later successful replacement.

## Cost at 2f0700f0

The counted workload builds the index from 1,024 descending distinct
positions and queries 2,048 successors per build, repeated 32 times.
The 21 rotating triples in paired.csv exclude three warmups. Against
the original Rust Counts, K reduced median time by 9.81% (bootstrap
95% interval 6.94% to 11.39% faster). Against sorted Rust u64 pairs
K took 498.65% longer (495.67% to 510.05%). Sorted pairs implement
the same lookup on this distinct input. To use them generally, keep
only the final value for duplicate positions. The vector oracle
tests that requirement. Keep shipping Rust until integrated results
and specialization costs are known.

K uses 49,152 bytes of node storage, an 8,192-byte packed input and
a 72-byte tree header for this batch. The Rust input itself uses
8,192 bytes in all arms. Sorted pairs take 8,192 additional bytes.
The clip table reserves 1,540 bytes plus the per-scope maps. Profile
allocation and per-query round trips in the separate integration pass.

## RFC candidate for a checked conversion

The compiler rejects f64_to_u32_sat with LSR0102. The current edge
conversion splits at 2^31 and saturates at 2^32. The proposed primitive
would make the nonnegative range explicit. Test both neighbours of
each split, NaNs and infinities before specializing the machine code.
The lane rules leave Astra 6.3, Fable and Neon open.
