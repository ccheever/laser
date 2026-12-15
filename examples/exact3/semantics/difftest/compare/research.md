# Comparison and shrink experiments

The original shrink.rs implementation runs unchanged with deterministic
external driver, predicate, compiler and check responses. The harness
copies its private implementation into scratch, exposing only two
additional test functions. Each trial compares original and adapted
output, attempt count, retained indices, seen lines, callback order,
submitted events, delivered steps and error propagation. The fixtures
are oracle inputs only. They are never linked into the crate adapter.

One million jobs completed with 2,182,197 candidate decisions on
successful jobs. The sixty committed traces start with the authored
clock and inserted landing from the original unit test and also cover
empty jobs, both deletion loops, failed delivery, failed compilation,
a check error and repeated normalization. A carry test takes the K
count through the 32-bit boundary. Each of five adapter bypasses was
detected. All eleven selected mutations failed a replay. One additional
seed that replaced ceiling division by division plus one stalled at
width two. I terminated the mutant and added a timeout to the harness.
The selected width fault instead forces width one immediately.

The real driver and compiler run in the full crate check. The original
test source, fixtures and recorded digest remain in place. The shrink
controller has no OS requests and never retains a borrowed slice between
calls. One output cell identifies each original event. This representation
supports the host ABI's u32 slice lengths. Attempt counts use both words.
