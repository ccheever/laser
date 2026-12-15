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

K now uses an explicit stack and a trie to share the cursor and mapped
paths. Working memory is a caller loan. K assigns offsets and reclaims
ignored frames immediately. The host can retry from the beginning with a
larger buffer. That preserves published counters but adds uncounted work.
In the first adapter run 15/30 units and 2/2 hostile tests passed. Closing
an envelope overwrote nested selections with an absent handle. Publishing
only at the target fixed those failures. With the Link parser wired, 27/30
units passed. Remaining failures are in request and page reporting.
