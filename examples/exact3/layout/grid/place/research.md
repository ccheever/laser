# Placement port study

The section baseline is absolute grid edge resolution over a deterministic
mixture of spans, negative, equal, reversed and out-of-range lines. Alternate
optimized Rust and K, check both edge values, retain all paired wall-clock
samples and record peak process RSS. This includes the K call boundary.
No result here establishes parity for a complete solver.

## Edge slice

156 Rust cases include the three grid_solver absolute placements, the
cross-product of extreme and ordinary lines and 32 seeded implicit cases.
They compare the presence and value of both edges and in-flow start and
span. Both equality mutations failed. The first paired run took about
10 ms in Rust and 24 ms via K per 992,000 calls. The mixed process peaked
at 2,240 KiB. No per-call allocation is needed in either arm. See
[raw pairs](oracle/bench.csv). The adapter and compiler costs are combined.
