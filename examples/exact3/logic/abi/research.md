# Logic ABI experiment

The first slice ran 15 vectors on all three arms. Replacing the returned bind length with a one-byte short length was refused. Lean approved 7 of 14 sites. The remaining checks stay live.

The initial bind benchmark (oracle/bench.csv) alternates order after warmup. Each pair includes 10,000 fresh 4 KiB requests with full byte comparisons. Median totals were 1.666 ms in Rust and 2.523 ms in K. The counting allocator observed three allocations and 4,129 requested bytes per Rust call versus one and 4,105 in the K path. This includes the returned Rust Vec and counts reallocations as fresh allocations, not peak memory. K uses caller storage, a size query and no heap in this function. The timing includes allocator instrumentation. The K path was slower in all nine pairs. No adoption claim.

Plan types, reader and writer are unchanged copies from exact-plan. The data seam is absent here. Local rules for the ABI will be listed as they land.
