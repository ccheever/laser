# Contract source locations

**Type:** Research
**Status:** Draft
**Systems:** Language, Compiler, Exact3
**Author:** Codex
**Date:** 2026-12-15

## Plan digest

[observed] The workload and timing rule are in README.md. In
[the initial samples](oracle/bench.csv), the hello plan was 257 bytes.
Median times per 256 calls were 194250 ns for equivalent Rust, 282208 ns
for K and 402041 ns for shipping Rust. The paired K/Rust median was 1.469.
The second and eighth of nine ordered ratios were 1.448 and 1.568
(an approximate distribution-free 96% median interval for independent
pairs). Duplicate Rust measured 0.998 to 1.020 by the same rule. Each
K and equivalent Rust call used one 64-byte result allocation. Shipping
used 35 allocations totalling 368 bytes. The meter sees Rust allocations,
including the adapter, and excludes stack and runtime internals. The
digest kernel uses fixed arrays. No integrated parity conclusion follows.

[inferred] Keep shipping Rust. The paired result warrants profiling SHA
block loading and the ABI separately on a quiet machine. Avoid repeated
hex formatting in the comparator. No syntax change is needed for this
loop. The existing base digest and a checked destination suffice.

[observed] The lane forbids independent reviews. Astra 6.3, Fable and
Neon seats remain open. No external review or adoption decision.
