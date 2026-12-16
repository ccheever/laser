# Forma server port study

**Type:** Research
**Status:** Draft
**Systems:** Exact3, Language, Compiler
**Author:** Codex
**Date:** 2026-12-15

## Method

The primary section workload frames a short JSON transaction from a
fresh cursor and returns owned bytes. Both implementations allocate
and validate the bytes and consumed position on each iteration. Run
20,000 calls per arm, alternate first arm, keep the first pair for
warmup and report the median and range of paired ratios for the
other eleven. Compare a second Rust run for noise. Include returned
capacity and persistent cursor size. This measures the shipping reader
against K plus its Rust loan adapter. A win would also require the
integrated CLI and all primary workloads to beat noise with matching
ownership. Keep shipping Rust pending those measurements.

The section follows LLP 0041, Parallel handoff, and LLP 0041.004,
Conversions. The fast path uses u32 slice offsets. Streaming avoids
computing the sum of two unbounded byte counts. The branch on capacity
keeps retry explicit as in LLP 0037, Where writing the port took attention.

## Line reader

[observed] All 69 Rust vectors agreed on three arms. Lean approved 11/20
sites and retained nine dynamic checks. The first harness generated negative
EOF consumption for short final chunks. Capping the generator's offset at
the actual input length fixed the rejected tests without changing the oracle.
The 101-byte transaction retained 101 bytes in Rust and 102 plus 12 bytes of
cursor in the adapter. The median paired K/Rust ratio was about 2.04
(range 1.50 to 4.47, see samples.txt). The second Rust arm also varied.
The adapter repeats the scan on growth, a possible contributor. No language
change follows from that additional work. Consider pre-lending space at
the integration optimization pass. No independent reviews were run under
the lane restriction. Astra, Fable and Neon seats remain open.
