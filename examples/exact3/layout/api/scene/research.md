## Root space

The first five vectors come from both interim fixtures and signed unit boundaries.
The joined root constructor reuses the 37-word lists codec and preserves both
axes, including a definite zero. A zeroed local array costs 296 bytes before
optimization. Lean retains checks in the joined dependencies.

## Workload rule

Measure repeated root-space construction on mixed offers, reading back both bases
and the revision. Compare optimized Rust and K with an identical input trace,
alternating first runner. Report elapsed ns, equal checksums and process peak
RSS. Include native ABI and transport costs. Shared-machine samples give a
baseline only.

## Receipt matching

The session lends graph payloads and flattened child triples. K uses open
addressing with tombstones and a maximum heap keyed by immutable fragment
identity. A stale priority consumes a visit. Operations occupy contiguous
storage, so each collection step advances publication by one logical chunk.
The adapter currently materializes the entire graph and preallocates working
storage from its edge count. This increases memory and makes setup linear
even when a shared chunk skips in constant time. The release bridge schedules
the backing loan on the graph FIFO. It approximates sparse directory retirement
in 128-entry blocks. It does not reproduce Rust's allocation pattern.

[Eight pairs](oracle/samples.csv) on 200,000 offers produced equal checksums.
The median wall time including ABI marshalling was about 6.07 ms for K and
4.39 ms for Rust. Peak RSS was 1,536 KiB for both. One Rust sample exceeded
9 ms. These process-level numbers give little evidence about allocation.
