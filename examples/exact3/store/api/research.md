# Byte-store interface study

[observed] 4 tests pass. The initial key test failed on all three arms
because eq_at treated a constant name as an empty needle. The explicit
comparison handles the 1,024-byte accepted key. An intermediate count
binding cleared a Lean cutpoint failure. See lane BLOCKERS.md.
Both builds approved 106/203 sites, leaving 97 checked, and matched
2,140 frames with 4,214,607 output bytes. Pilot tests charge by length,
with full-size payloads in the differential test. Files supplies the
copied UTF-8 predicate. The packed row utilities in bytes.lsrk have a
prefixed copy in game/durable. Both are consolidation candidates.

Baseline 100 replays of 128 batches, varying sizes, overwrites and deletes.
Compare median K/Rust elapsed ratio and range across nine alternating
pairs after warmup. Both publish the same serialized entries.
Peak RSS includes the test process.

Pair | Rust ms | K ms | Rust peak B | K peak B
---|---:|---:|---:|---:
1 | 7.2407 | 4.2392 | 2572288 | 2392064
2 | 8.6304 | 3.9143 | 2572288 | 2392064
3 | 7.5062 | 4.2310 | 2572288 | 2392064
4 | 7.2795 | 4.0768 | 2572288 | 2392064
5 | 8.7426 | 5.5487 | 2572288 | 2392064
6 | 8.3057 | 5.4327 | 2605056 | 2392064
7 | 8.2370 | 4.2730 | 2588672 | 2392064
8 | 8.3009 | 4.5451 | 2572288 | 2392064
9 | 9.0314 | 4.1620 | 2572288 | 2392064

1664 frames per replay. K/Rust median 0.560, range 0.454 to 0.654.

[inferred] Input decoding creates owned Rust operations and K uses
borrowed operands until insertion. The replay includes that cost.
These small batches cannot predict scaling under long sorted insertions.
