# Fetch port observations

The first slice runs the pinned Rust normalizer on absolute URLs harvested
from paged_tests.rs, boundaries and LCG seed 41. K owns ASCII DNS, scheme,
port and path normalization. International and numeric host normalization
remain gaps. No timing conclusion from these comparisons.

Baseline before widening (oracle/bench.csv). Eight alternating pairs,
24,500 normalizations per arm including output allocation, equality
check and drop. Rust arm 0 took 12.77–13.38 ms and allocated 1,045,000
bytes cumulatively per round. K arm 1 took 3.73–3.81 ms and allocated
713,500 bytes via the adapter. This restricted input set excludes
Unicode hosts and other expensive paths. No general parity claim.
