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

## Split at the order mirror

The new split compares 52 original split_spans results with K on
adjacent spans, a gap, zero length, a disabled table, an all-zero run,
the highest slot and seeded mixes. The order mirror is deliberately
reversed relative to physical rows. K checks both byte extents before
reading the slot. The pass borrows the two CPU mirrors once per split
and transports one run per call. No extra position array is needed.
The group run passed 745 vectors, 17 tests per arm and 29 refusal seeds.
The first joint manifest failed outside this group on the terminal
line convention. NOTES.md gives the exact mismatch.

The new pre-change baseline in baseline.csv uses the workload and
median-of-paired-ratios rule above. Against stock, median time rose
18.69% (bootstrap interval +1.18% to +21.02%). Against flat pairs it
rose 638.53% (+625.58% to +668.29%). These are noisy section timings.
The node, packed input and header sizes above are unchanged.

## Scope membership

Payload, pose and clip users now use the vendored game-data AVL.
An insertion asks for another six u64 words only when the free list
is empty and there is no backing space. A released node can be reused
without invalidating another scope's identity. The Rust adapter lends
the vector, translates ViewId and iterates K's wake requests. A trace
from ClipTable::ref_change checks the live count and ordered users
after each of 15 edits across two clips and four scopes, including
the world, ViewId(0) and ViewId(u32::MAX). A failed growth request is
retried against the original tree. 746 vectors and 34 seeded faults.
The integrated suite reported one missing-tool failure in
every_test_file_is_registered, so this revision limits claims to rung 2.

## Counted requests

The reference harness compiles the original span loop and push body.
Its 32 runs include 64 and 16,384 repetitions, a zero product, gaps,
adjacent cuts, duplicate positions, both filter answers and late
overflow. The last case checks the preceding committed ordinary draw.
K now publishes the actual pipeline, vertex range, indexed and deferred
flags and successor address. The filter and ordinary pass are external
calls. In the absence of a joined RcPipelineBook, the registration
lends the dense prefix length and the selected descriptor. The adapter
packs texture names as UTF-8 str bytes with u32 lengths. K compares
bytes including the length and returns the first failing ordinal.
The local check passed 778 vectors, 22 tests and 42 mutations.
The first harvest printed the expected caught panic into the vector
stream. Installing the quiet panic hook before all harness work fixed
the parser failure. The product mutation needed the whole return guard
to distinguish product calculation from planning.

## Entity chains and pose order

The world directory now lends heads and exactly typed link rows to K.
Lookup charges each visited row and compares both generation and part.
Unlink verifies reachability before splicing. A 15-operation trace
compiled from the pinned find, link and unlink methods includes the
generation collision from tests/unit/reaches.rs. RcRowState carries the
birth serial, pending view, watched, told and pose order fields. The
adapter supplies a pose rule result only on K request. K chooses whether
to rekey, refuse the reserved sort value or skip. K now distinguishes
Bound and Break removals from counted removal and requests spatial
observation on set. The new state cleared 25 local tests on 779
vectors and 54 seeded refusals. On both targets Lean approved 229
of 374 sites. The remaining 145 retain runtime checks.
