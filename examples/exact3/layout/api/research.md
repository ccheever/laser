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
