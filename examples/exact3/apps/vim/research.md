# Count unicode scalar columns

The first slice used base snapshot 002. The final gate uses 003 for UTF-8 and Unicode whitespace. Check the Rust
answer first, then time 10,000 calls per arm in alternating order. Pair zero
warms the code. Record elapsed nanoseconds and joint process peak RSS on Linux.
Storage is borrowed and the K function allocates no heap. This comparison
includes the ABI but excludes setup and cannot establish integrated parity.

## Buffer and terminal

The editor keeps separated bytes, a descriptor ring with at most 256 changes
and a compact exchange region for inverse bytes. Inline undo stores removed bytes. Whole-line changes store line images. Separator bytes are excluded from retained text. The Rust adapter
lends storage and mirrors public fields, keeping unchanged String allocations.
Its full document scan and duplicated storage cost more than editing only
a line. The benchmark excludes this work. The original search test rejected
the initial dynamic eq_at expression. Bounded base_compare fixed it.
Loop limits read from mutable history needed local bindings for Lean.

The frame writer produces the complete nested frame. Mode, chord sequence,
ex classification, cursor, resize, intent tags and edit operations run in K.
K formats editor messages and selects file requests. Rust retains the
Ibex bridge, mutable modal mirror, path objects and OS operations. There is no K terminal host in this checkout. The adapter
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
Naming the literal with a typed constant worked. Public lines return with byte ends through vim_import. The saved
history refers to a row and position. Earlier lines can change length
without invalidating the byte start. Splits and joins exchange different
tags. Public hits are imported on access. The reducer reply tag distinguishes
short records, faults and cancellation before intent handling. The
adapter still owns the external realm and the public Rust modal shape.

## Additional checks

The generator compares each loaded line and separator against Rust
Buffer::from_text on one million seeded combinations including CRLF,
blank lines, multi-byte scalars and controls. It also checks the loader
on all 256 individual bytes. The buffer mutation run exposed a missing
leading LF in pasted text. Both line modes and both insert positions now
include that input. The private tests cover search wrap, row-relative
history, short scratch space and split UTF-8 boundaries.

A separate compiled adapter copy can return early from each method in
oracle/early.tsv. Its inactive control must match every reference vector.
One return is activated per process. A changed vector or a failed Rust
assertion rejects the fault. The check records the individual outcomes.
This checks the listed entry points. Other adapter branches may still
escape. The generated inputs sample the named operations only.

## Archived replay

I ran the check on Linux x86-64 from a git archive with Rust 1.100.1
and Laser 2f0700f0. The standalone build passed with RUST_TREE unset.
I did not test a macOS host. The benchmark reports peak child RSS in
KiB, including any larger footprint before exec. It uses Python resource
usage and normalizes the macOS byte count.

The native comparison matched 1,000,000 documents and 1,000,000 searches.
The whitespace check matched all 1,112,064 Unicode scalars.
The guard tests exercise the maximum u32 count and its successor.
The check caught all 31 attempted early returns after the control
reproduced the reference. A separate generated C test unit recorded
entry into all 48 application functions. Entry counts cannot establish
that every branch ran.

Clearing the public lines vector exposed a subtraction at zero in the
K clamp. The check compares all twelve edit outcomes, including the five
Rust panics that the adapter must restore from a K refusal. Private tests
also exercise exact yank capacity and byte movement in undo history.

## Results at the pin

At compiler 3214567e the three native arms and Wasm each passed
1400 tests. All 15 seeded mutations failed parity. The
adapter matched 1381 reference vectors. All 27,333 adapter invocations
in the probe were answered by K. The main K unit has 481 sites approved
by Lean and 395 residual sites (460 and 380 under 335a4d45, before this
round's `vim_drop`, `vim_succ` and camera changes).

The paired timings below were measured at compiler 2f0700f0 and were not
repeated in this round.

In pairs 1 through 9 the Rust median was 271,648 ns per batch
and the K median was 22,824,058 ns. The median paired K/Rust
ratio was 79.03, with observed range 6.01 to 152.61. The joint peak
was 10,752 KiB. Timings include FFI and shared-machine noise. This small
sample has no independent noise control or per-arm memory breakdown.
K was slower. Shipping Rust remains in place.

## Sampled mutations

The private boundary suite passed 7 more tests on all three native arms
and on Wasm. Its results are separate in evidence.json.

kmutate sampled every condition and arithmetic fault and 30 constants in
each of the 4 K files, seed 2. Of 1167 sampled changes, 1102 were
refused at once and 65 survived. None timed out. After the added
vectors and tests, 38 of the survivors are refused on recheck. The
other 27 preserve behavior for the reasons in mutation-survivors.tsv.
oracle/rechecked.tsv has each outcome. These are samples. They cannot
establish full branch coverage.
