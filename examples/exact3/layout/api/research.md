# Layout API study

## Measurement contract

Use the unmodified release exact-layout crate and a release K batch, fixed width
native64, no fast math or fused contraction. The first workload measures and sizes
one immutable host source per row over a deterministic mix of the three axis modes.
Use 1,024 rows, 1,024 traversals per sample and compare checksums. Warm both paths,
then rotate Rust, K and duplicate Rust in 15 rounds. Report raw elapsed nanoseconds,
median paired K/Rust changes and ranks 3 through 13 as a descriptive spread. Repeat
Rust estimates noise. Report storage in bytes and allocation evidence separately.
This is a baseline, with no tuning or shipping claim.

## Host offer slice

The pinned Rust crate passed 111 release checks with the hourly paid_by_use test
ignored. The first K test keeps the 16 and 128 measurement loops with both settings
of the seed. Four source mutations check counting, refusal and used size. Native
and Wasm32 each matched 4,099 cases with and without forced checks. Lean approved
10 of 11 production sites, leaving the read counter increment checked. The test
transport had 16 of 41 approved including production. A guard in the caller does
not discharge the helper's slice bounds. These proofs do not check returned values.

The local layout/unit subset in core/unit.lsrk adapts the saturating add, subtract
and narrow functions in examples/unit/unit.lsrk. Arithmetic is signed i32 with
i64 intermediates. Reconcile this helper with the unit lane. The host supplies
an immutable unconstrained reply, K validates it and consumes one read. K does
not perform platform measurement. No external Rust dependency runs inside K.

The first driver compilation failed with `error[E0514]: found crate exact_layout
compiled by an incompatible version of rustc`. Launching rustc from the Rust
checkout selected the same 1.100.1 as Cargo. K rejected a payload variant with
`K line 2: expected one fieldless variant per line`. See lane BLOCKERS.md.

## Initial baseline at b3206d83

[Raw samples](oracle/host-samples.csv) on Linux x86-64, 08:38 local, load
14.16 / 18.27 / 19.16. First 0, 1 and 2 mean Rust, K and duplicate Rust
respectively. Both arms read the same 40,960 bytes of generated rows on the
stack. Each batch builds fixed metrics and measures one source per row before
sizing. Every individual row matched before timing. Rust compiled with opt-level
3, thin LTO, one codegen unit and abort. The K library used release -O3 with Lean.

Median times per 1,048,576 rows were 3,583,774 ns Rust and 2,483,304 ns K.
Paired change −30.72% [−31.65, −30.60]. Duplicate Rust −0.15% [−0.88, +0.07].
No measured heap requests in the Rust driver or reference. The K loop certified
no_alloc and its object had no unresolved symbols. This omits stack temporaries,
code size and process RSS. The same small input repeats. Rust decodes enum
indices and calls the trait while K consumes already tagged immutable inputs.
These measurements include those different paths. They cannot establish
integrated speed or justify replacing Rust.

A first read-only record slice failed with `[LSR0102] a record element type
needs edit rows: Slice[Row] or a read-only SlabView[Row]`. SlabView gives the
generated read-only binding without lending mutation rights.

## Shared representation

The joined file compiled with 130 records, seven fieldless sums and 250 constants.
The same native and Wasm replay still passed. Membership and variant selection
for the unused storage records have no behavioral evidence yet. They count as
declarations only. The join avoids cross-module record imports. It cannot
prevent another writer from constructing a mismatched tag and payload within
that same translation unit. Keep constructors with their owning writer.
