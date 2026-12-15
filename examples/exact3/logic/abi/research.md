# Logic ABI experiment

The first slice ran 15 vectors on all three arms. Replacing the returned bind length with a one-byte short length was refused. Lean approved 7 of 14 sites. The remaining checks stay live.

The initial bind benchmark (oracle/bench.csv) alternates order after warmup. Each pair includes 10,000 fresh 4 KiB requests with full byte comparisons. Median totals were 1.666 ms in Rust and 2.523 ms in K. The counting allocator observed three allocations and 4,129 requested bytes per Rust call versus one and 4,105 in the K path. This includes the returned Rust Vec and counts reallocations as fresh allocations, not peak memory. K uses caller storage, a size query and no heap in this function. The timing includes allocator instrumentation. The K path was slower in all nine pairs. No adoption claim.

Plan types, reader and writer are unchanged copies from exact-plan. The data seam is absent here. Local rules for the ABI will be listed as they land.

## Joined codec and native state

The call stream and the separate canvas route now have K readers and writers. The native owner keeps the published bytes and canvas index. A scratch build of the adapter passed all 31 tests. A small Arena budget gave different answers in Pilot and native code, so publication now checks an explicit limit before every push. The original size refusal mutation survived an overlong input. The test now makes a one-byte overrun. Accepting target 4 survived tests using 255. Added a vector for the first invalid tag. Kept the failures in the lane report pending the wider rerun.

The first version used eq_at with a variable second argument. After WORKAROUNDS 01 appeared, I replaced those uses with explicit loops and repeated replay. Independent expected bytes come from Rust. The schema-only record import does not carry an editable reader or the nested Plan records. The order file joins the selected production modules. No original examples changed.

## Integrated checkpoint

The first full run refused 15 mutations. It compared 1,770 trace rows, including Rust projections for result, outcome, overlay, metadata and list readers. All 31 ABI and 22 enabled carrier tests passed, including three exercising the drawing worker. Two carrier tests keep their upstream hourly ignores. The adapter issues external calls for K-selected targets. K filters Store::snapshot, including presence occupancy, and constructs the grant scope. Neither filter nor codec branches run in a Rust replacement body.
