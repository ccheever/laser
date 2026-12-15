# CLI parsing trial

**Type** Research

**Status** Draft

The primary workloads are command parsing against a borrowed grammar and
the same calls including the runtime argument projection. Check accepted
requests, ordered errors and spans against pinned Rust before timing.
Use alternating pairs, a repeated Rust control, process peak RSS and
a 95 percent bootstrap interval on the paired medians. Keep shipping
Rust if either comparison is unresolved or slower. Use the pinned
implementation itself as the optimized Rust algorithm. Disable ThinLTO
for the standalone comparison. The whole installed binary remains
unmeasured.

## Initial parser comparison

[observed] On 9d7587d8, 183 Rust parse results and 21 line and distance
cases passed on optimized native, sanitizers and Pilot. The native probe
also compared one million typed command lines at seed 2526693350365167961.
It found 86,014 accepted requests and 913,986 refusals. It checks full
Rust Diagnostic values. CommandLine and nearest run on every iteration.

[observed] The initial run in oracle/baseline.json used 15 alternating
pairs. Each sample parses the real grammar vectors five times (760 calls,
515 successes). Rust took 1,158,542 ns median, with 9,601,024 bytes peak
RSS. The paired prepared change was −0.75% [−19.40, +21.72] with
9,682,944 bytes peak RSS. The repeated Rust control gave +0.94%
[−16.34, +18.83]. Including grammar projection cost +608.00%
[+509.42, +721.30] with 10,305,536 bytes peak RSS. Raw elapsed medians
for K were 1,182,958 and 8,326,000 ns respectively. The intervals are
95 percentiles of 10,000 median resamples with seed 20261215.

[inferred] The prepared result is unresolved. The adapter rebuilds
the 92,102-byte immutable table on every call. Reuse the verified
grammar loan for the static table and keep a fresh typed projection
for custom callers. Measure again before drawing conclusions.
