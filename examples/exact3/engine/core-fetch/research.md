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

With request construction and diagnostics in K the 30 units and both
hostile cases pass. The separate integrated target also passed 176
origin cases plus the compile-fail doctest, with two upstream ignores.
Sharing a Cargo target across simultaneous copies caused an earlier
doctest error E0463. The separate target removes that race.

The Rust observer produced 359 selections and refusals. Native and
Wasm replays now agree on all of them. The 246 distinct compact
projections passed three-arm parity. The initial Wasm run showed 11
differences. Resetting the second GraphQL pass and observing row values
before cursor refusal fixed them. The malformed page projection now
checks the failure status separately from remaining credit.
After the coordination merge the crate uses base snapshot 003 (including
its scalar writer, invalid UTF-8 check and hexadecimal reader), refreshed
js/value, num and the grants lane's IPv4, IPv6 and Punycode helpers.
An initial request fixture with a JSON body failed lowering because it
omitted a method. Declaring POST allowed the oracle to return all 35
request results. The earlier URL-only timing predates these changes.
