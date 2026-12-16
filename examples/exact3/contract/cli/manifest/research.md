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
