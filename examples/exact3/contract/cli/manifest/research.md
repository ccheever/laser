# Manifest port study

## Measurement rule

Measure the final construct lookup on one UTF-8 app-auth-required error.
Use the same immutable error and sum every returned offset. Include the
ABI and validation. Run 200,000 calls per sample, discard one warm-up pair,
then alternate the order over nine pairs. The second Rust measurement
tracks noise. Report nanoseconds per batch and allocated bytes per lookup.
Inspect the optimized bindings and both bodies for allocation. This is a
baseline for one query and cannot establish integrated parity.

## Dependencies

Use the lead's unmodified vendor/base snapshot for JSON and Unicode and
the plan entry predicate for names. The manifest needs its own decoded
value index to retain order, duplicate handling, numbers and subtrees.

## First slice

The [raw results](bench.txt) show medians of 10,400,685 ns for Rust
and 66,928,741 ns for K. Each batch produced the same checksum. Both
borrow a suffix from the same 92 input bytes and do no heap allocation
during lookup. K validates UTF-8 on the foreign call. The typed Rust
reference can trust it. The shared machine and noisy Rust controls make
this unsuitable as shipping evidence.

The initial mutation check reported
`40 seeded, 36 refused, 1 timed out, 3 SURVIVED`. Changing the
decrement to zero stopped progress. All three survivors changed the
grant length overflow check. Test that check directly at the two
adjacent u32 lengths to avoid allocating 4 GiB.

## Entries

The index uses an arena of numeric nodes and one decoded byte loan.
Objects keep sorted links and the last equal key. Insertion into an
unsorted object can be quadratic. A missing row is distinct from null.
The iterative JSON writer runs only on reachable subtrees. Error paths
come from parent links with array positions recorded on insertion.
The statement forms in directory.lsrk and layout_graph.lsrk informed
the local ownership model. Neither example was changed.

The entry run matched 239 Rust results including the Caltrain entries,
the watch cases and configuration boundaries. All 240 tests including
the refusal probe passed on the three native arms and Wasm. The
native comparison also ran with a destination one byte too small.
The grant sample now refused 39 of 40 with no timeout. The remaining
comparison has an unreachable equality case, recorded in the ledger.

## Authentication and manifest queries

Native replay now matches 906 cases with both normal and short output
loans. This includes web account refusals, authentication field order,
placement validation, environment choice, painter opt-ins, window text
and the AppDrop key ID from the Rust unit tests. The loader stages
reachable declarations from the lead's grants and Forma copies.
The typed request consumes a parsed Value serialized for transport.
The ABI borrows environment bytes. Reading those variables belongs to
the host. The selection, validation and precedence belong to K.

The entry sample initially accepted a fault skipping the last
case-insensitive comparison. The first valid manifests only compared
names of unequal length or equal spelling. A new success vector uses
two distinct five-byte names against the watch reservation.
