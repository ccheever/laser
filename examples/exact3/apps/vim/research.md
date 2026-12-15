# Count unicode scalar columns

The first slice used base snapshot 002. The final gate uses 003 for UTF-8 and Unicode whitespace. Check the Rust
answer first, then time 10,000 calls per arm in alternating order. Pair zero
warms the code. Record elapsed nanoseconds and joint process peak RSS on Linux.
Storage is borrowed and the K function allocates no heap. This comparison
includes the ABI but excludes setup and cannot establish integrated parity.

## Buffer and terminal

The editor keeps separated bytes, a descriptor ring with at most 256 changes
and a compact exchange region for inverse bytes. Undo stores only removed
bytes. Separator bytes are excluded from retained text. The Rust adapter
lends storage and mirrors public fields, keeping unchanged String allocations.
Its full document scan and duplicated storage cost more than editing only
a line. The benchmark excludes this work. The original search test rejected
the initial dynamic eq_at expression. Bounded base_compare fixed it.
Loop limits read from mutable history needed local bindings for Lean.

The frame writer produces the complete nested frame. Mode, chord sequence,
ex classification, cursor, resize, intent tags and edit operations run in K.
K formats editor messages and selects file requests. Rust retains the
Ibex bridge, mutable modal mirror, dispatch, runtime faults, paths and I/O. There is no K terminal host in this checkout. The adapter
uses the real terminal, reducer and generated links. The plan vendor is
unchanged and does not provide the Rust Value ABI. wire.lsrk supplies
local sequential value output. No K compiler build step reads Exact3.
All five unit and six VT cases passed, including containment, latency and
save-point cases. Large fixtures run through the native adapter only. No
reverse dependency exists for the second half of rung 3.

## Host boundary and shared types

The unmodified tests use real generated terminal links and the Rust
terminal. The gate also links the interactive binary with the adapter.
It does not drive a live TTY. Build scripts invoke Cargo, Contract and
the link generator. PORTING leaves these host files in place. No downstream
crate is available. These tests run natively through the adapter. The
portable vectors compare a smaller set of calls, including seeded inputs.
The gate also regenerates every vector through the integrated adapter.

Vendor contains the top-level plan K files and the values group. The
published arena-based plan value store has no Rust terminal Value ABI.
The local sequential wire format is a transient adapter transport.

The pinned compiler can import integer-only records. The private writer
has a boolean failure latch and crosses internal function boundaries.
The joined order keeps those calls private and avoids duplicate types.
A failed attempt publishes no output. See evidence.json for Lean totals
and benchmark samples in bench.csv. The speed data covers a single
operation, excludes setup and uses the joint process high-water mark.

The history boundary case exchanges 257 edits, then undoes all available
changes. A literal followed by tail and take failed to compile in C.
Naming the literal with a typed constant worked. Direct Rust writes to
public line or hit arrays do not update the private K storage. Consumers
should use the editor operations. Large positions and revisions are
limited to u32 in this experiment.

## Results at the pin

The three native arms and Wasm each passed 128 tests. All 11 seeded
mutations failed parity. The adapter matched 128 reference vectors.
The main K unit has 386 sites approved by Lean and 316 residual sites.

In pairs 1 through 9 the Rust median was 288,353 ns per batch
and the K median was 12,717,764 ns. The median paired K/Rust
ratio was 43.97, with observed range 33.06 to 45.86. The joint peak
was 2,328 KiB. Timings include FFI and shared-machine noise. This small
sample has no independent noise control or per-arm memory breakdown.
K was slower. Shipping Rust remains in place.
