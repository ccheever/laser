# Vulkan lead findings

## Texture usage baseline

The unmodified crate on macOS ran 59 tests, including the in-memory
presentation driver, but zero tests from the library target. The extra
Cargo test target extends that driver in scratch with path imports of the
unmodified private modules. The reference stays unedited. Replaying all
16 formats, 3 sample counts, 64 texture usage masks and both presentation
modes covers the device frame inputs as a superset. Each of 96 K tests
checks 64 answers. Removing the copy-source flag from presentation was
detected twice. There were no arithmetic or bounds sites in this first
production function.

[Raw samples](oracle/texture-baseline.csv) are from check.sh bench on
Darwin arm64. Seven pairs followed one warmup pair. Both paths read the
same texture descriptors with an opaque input and included a non-inlined
call. Each process returned 323158016 across 6,291,456 calls. Median elapsed
time was 10.28 ms in Rust and 14.37 ms through K. Peak RSS ranged from
2,277,376 to 2,293,760 bytes in Rust and was 2,277,376 in K. Both paths
allocate the input vector once. Neither conversion allocates. Process RSS
includes the executable and harness. The K call includes conversion to wire
tags and the generated ABI status check. This shared-host microbenchmark
cannot measure frame time, allocation per frame or production parity.

## Boundary and dependencies

The pinned compiler can import the integer exchange rows. The SDK 27 linker
failure and SDK 26.5 workaround are recorded in the lane blocker report.
No local Exact3 replacement was needed. The two vendored K snapshots are
unchanged. The oracle calls ash for the Rust representation of Vulkan
constants. K uses fixed-width wire values and selects the masks itself.

## Conversions

A second replay adds 90 declared enum inputs and 128 buffer masks. The
generated Rust enum representation for sample counts has ordinals 0, 1, 2
but the wire tags are 1, 2, 4. The harness sends those tags explicitly.
K rejects extra discriminants with UINT32_MAX. Texture and buffer usage
always include transfer destination except for transient attachments.
A damaged format table and an incorrect indirect flag both failed.

## Per-chain receipts

K owns the fixed ten-entry queue in a 32-word loan, with an eleven-word reply.
It inserts, evicts and compacts entries without allocation. Tag exhaustion
and short loans return distinct misuse and capacity statuses. The native
adapter converts a refused tag back to the original panic. A separate
test-only vector supports the original direct append that deliberately
violates the bound. No successful path appends there.

The oracle runs the two fixture sequences, deadline and saturation edges,
and a fixed-seed stream. Each of 228 operations is replayed from its prefix
in Rust. Draining that copy observes every remaining submission in order.
The comparison covers replies, earliest deadline and counts, including
successfully draining zero entries. A checker draft counted time records
without emitting their tests. The corrected run includes all four streams
and the private state check, 120 tests total with conversion. Lost eviction,
zero-time misclassification and late expiry were detected. The first
mutation campaign found an unused boolean from removal. Returning the
removed submission instead made the value live. Fresh runs refused 40/40
changes each to timing and conversion.

All 59 available original crate tests pass in a scratch overlay using the K
timing library, including the four timing tests under presentation. Only
that driver calls the replacement on Darwin. The adapter does not establish
equivalence under panicking Rust callbacks or physical presentation.

## Pass bindings

K directly indexes eight common slots and keeps a sorted sparse suffix in
one arena. Growth reserves the entire gap before moving rows, with rollback
on refusal. All four concrete Rust payload shapes fit four u64s. The same
K code serves an owner session through generated scalar bindings. The Rust
adapter projects values and drops the generated session. It has no slot map.

The replay includes 218 operations and a private 80-byte refusal case.
The upper half of the key space and keys 7, 8 and UINT32_MAX matter here.
An initial fault removing a push from the loop condition made the two
native mutant binaries spin. I stopped those binaries, bounded reservation
by the computed gap, and consolidated two allocation checks. Another
fault treating every key as dense timed out on the full-range fixture.
Bounding the replay arena to 4 KiB allows that fault to fail with ordinary
allocation refusal. The production owner still grows on demand. A surviving
equivalent shortcut is explained in mutation-survivors.tsv. The two K
examples informed reservation order and arena ownership. No code was
copied from either.

## Profile negotiation

The portable oracle asks both modes for their extension lists. It records
each extension lookup in order, including a repeated render-pass query.
K replays the supplied prefix and suspends at the first unanswered lookup.
No profile field is published before the last answer. On refusal the adapter
borrows a static copy of the K message to satisfy the Rust lifetime.
Capability grants use the unchanged device bit predicate and snapshot 005
radix formatter. No additional platform math is needed. Binary32
anisotropy uses the positive finite exponent and significand directly.
The period check handles both signs of zero, infinities and NaNs.

All 493 profiles, including the three inline test scenarios, version
edges, individual features, extension removals and deterministic random
cases, agree on the 25 result words, both lists, support bits, sampler
and every diagnostic byte. The supplement passes 16 tests in each
workspace. The 59 stock and 59 overlay tests have identical names.
The two runs use separate targets. These are overlapping suites.
