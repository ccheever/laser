# Access evidence limits

K owns State::enter, per-stage visibility, sync2 legacy stage and access masks, convert_ticks and the Transfers::reserve choice between a tail and a new size class. See the word layouts beside each export. The native oracle compares the entire loan and supplies the K state and returned barrier to the original hazard tests.

The pinned crate excludes macOS before creating Context. Driver buffers, timestamp queries, validation traces and readback need a supported Vulkan queue. These tests cannot qualify the pending submission overlay or the lifetime of mapped memory here.

The host check is reproducible from the Rust workspace with the command in
README.md. Only the rows with measured K comparisons receive rung 2.

The first oracle run found that checked_next_multiple_of(0) abandons the
tail. The new chunk can still succeed. Tests cover both device limits.
For an infinite timestamp period a nonzero delta can hide a missing
finiteness check behind the overflow check. A zero delta distinguishes
the two. Scaling uses round-to-nearest conversion of u64 with a sticky
low bit above the signed range. Refused periods return no duration.

## Linux baseline

Workload chosen before collecting the samples below is 500,000 convert_ticks
calls per arm with wrapping starts, 32/36/64 valid bits and four periods.
Measure elapsed nanoseconds including input formation, the generated ABI on
the K side, and a checked rolling digest. Alternate which arm goes first.
Rust uses rustc -O and the exact conversion function from the pin. K uses
the release build with Lean. Each uses one 40-byte input/output array on
the stack, constant scalar scratch and zero heap allocations in the kernel.
This is a storage bound for the loan. No process RSS measurement was made.
Shared-host noise is substantial and this gives no shipping parity result.

~~~
convert_ticks 500000 pairs, 40-byte loan, rust_ns k_ns checksum
14114720 11958613 4664883232730283245
17194044 8881043 4664883232730283245
15905450 14877295 4664883232730283245
16156886 13342912 4664883232730283245
9420844 8785910 4664883232730283245
11201067 8000581 4664883232730283245
15372159 17519162 4664883232730283245
16359420 13779157 4664883232730283245
13952947 17033693 4664883232730283245
15743216 15579069 4664883232730283245

~~~

## Query pools and legacy calls

A recording Raw receives calls from the pinned query FFI. Compare first-fit
swap removal, reserved pass capacity, reset count, paired indices, reply
order, read errors, free-list clear and the fourth pool release. A separate
recording encoder captures the original legacy_barriers command. A row
index preserves the entire descriptor including both queue families, handle,
range, offsets and layouts. K orders the indices and emits both lowered
masks. The first sweep exposed missing coverage of the exact two-word empty
batch. A zero-count test now checks the output even when initialized dirty.
The two clamp mutations at equality are identical assignments.

The group runner stages join.txt and reuses the lead's comparison and
three-arm replay. A generated C object replays every committed word and
all K guards for each mutation. This avoids compiling the large byte
literals for every mutant. An initial slower in-progress sweep was
stopped when the guard set changed.

## Submission snapshots and the staging belt

The recording holds a private copy of committed state. This removes
per-key aliasing but copies the whole live prefix and makes each lookup
linear. It is an experimental cost regression relative to the original
BTreeMap overlay. K reserves table and event capacity before mutating.
The comparisons retain all eleven stage masks and the undefined bit. A
discarded define is retried against the prior snapshot. A recording
encoder passes reference barriers to the original Trace. Coverage of
trace.rs is limited to this instrumentation.

The belt keeps 44 possible power-of-two classes as counters and compacts
live rows before the release list. Reuse is last-in first-out for each
class. The adapter holds native objects by handle and owns mapping and the
Rust reply allocations. A mutation accepted any idle size. A two-class
minimum case now distinguishes that from a matching reuse. Other new
cases cover empty lists, exact capacity and a zero-width range beginning
above the largest valid index.

The first belt oracle build returned E0308 (expected Error, found Result)
at two fake query failure returns. Restoring the raw Vulkan result alias
at the mock dispatch boundary fixed the harness. Rust source bodies were
unchanged. The host limits remain independent of this build correction.
