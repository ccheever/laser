# Windows experiments

[observed] The first check compiles the unmodified WindowWaker section from
app.rs with rustc -O to access its atomic in both benchmark arms. The test
records wake counts and closed state through two closes. One inverted
dispatch mutation fails. See evidence.json and oracle/bench.txt. Both
timed loops reuse two Arc instances, with no per-probe allocation. K passes
one u8 and returns a bool through the native ABI. The samples on this
shared machine are noisy. No parity or integrated performance claim.
The registry, retention and teardown are outside this first probe.

[observed] On the first widened run 37 of 38 passed. The refusal test
used a registry loan as decode scratch and reused it after an error.
That invalidated the registry count. Keeping a disjoint scratch loan
fixes the test. The joined run now passes 39/39 including the original
wake trace, with the same results under Wasm. The registry allocates
ordered triples and compacts a contiguous target pool. K assigns and
recycles callback slots. This makes lookup deterministic and keeps
empty strings distinct from missing targets. Insertion scans for an
unused slot and can be quadratic. No performance comparison for large
registries. The codec normalizes repeated parameter keys with sorted
insertion. Refused writes never publish scratch.

[observed] The base 004 text and checksum files were copied unchanged.
The codec uses base_validate and base_compare. The digest uses
base_fnv64 for plan strings. The registry and codec use independent
fixed-width loans for portable Wasm builds, following the reserve-before-
publication pattern from directory and layout_graph. No code is copied
from those examples. The route snapshot supplied project and validate
through its portable request interface. The join rewrites three loop
guards in scratch as documented in BLOCKERS.md.
