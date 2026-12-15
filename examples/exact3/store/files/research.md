# Numbered files study

[observed] 2 tests pass. Both targets match 1,026 Rust frames including
the pinned handshake and first-error traces with zero-valued errors.
Lean approved 54/80 sites, leaving 26 checked. A named u32 shift count
resolved a mixed-width expression in the trace encoder. The UTF-8 helper
is copied into store/api as sa_utf8. The provider owns OS actions.

Baseline 1,000 replays of 1,024 publications and retirements with varying
failure index. Compare median elapsed ratio over nine alternating pairs
after warmup, reporting range and peak process RSS. Both observe the
full event stream and terminal result using in-memory doubles.

Pair | Rust ms | K ms | Rust peak B | K peak B
---|---:|---:|---:|---:
1 | 2.4418 | 8.5907 | 2293760 | 2277376
2 | 2.4476 | 10.3707 | 2293760 | 2293760
3 | 2.4430 | 7.6370 | 2293760 | 2293760
4 | 3.0490 | 10.6760 | 2293760 | 2293760
5 | 2.6229 | 7.9080 | 2293760 | 2293760
6 | 2.4988 | 7.5205 | 2293760 | 2293760
7 | 2.4574 | 7.7376 | 2293760 | 2293760
8 | 2.5312 | 10.6831 | 2293760 | 2293760
9 | 2.5987 | 7.6094 | 2293760 | 2293760

1024 frames per replay. K/Rust median 3.149, range 2.928 to 4.237.

[inferred] This measures scheduling and serialization. Filesystem latency,
physical durability and concurrent hosts are unmeasured. No replacement
decision follows.
