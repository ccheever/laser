# Painter trial

All 26 tags including the operators in gpu_tests.rs agreed on both predicates.
The oracle uses the entire Rust enumeration in declaration order. The two
threshold mutations fail the same replay. No bounds or overflow obligations.
[Paired times](oracle/bench.csv) for 1.3 million unbounded calls after one warmup
give medians near 1.54 ms Rust and 2.20 ms K. The second Rust control also
takes about 1.54 ms. Both predicates have zero heap and retained bytes and a
one-byte result. K includes a foreign call per tag. This microbenchmark
does not estimate frame cost or demonstrate replacement parity.
