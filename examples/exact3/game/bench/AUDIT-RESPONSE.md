# Bench audit response

The audit at aa4e82d684 verified lib.rs at rung 2. The checked multiply
and changed first size fail existing tests. No implementation change was
needed. The check retains the historical sweep pins and now verifies
the recorded input hashes before counting targeted faults.

Both earlier reviews verified the claimed files. The public timer takes
nonnegative durations. The direct K slice helper can also receive
negative zero, which exposed a signed-zero discrepancy in E5.

A later runtime comparison corrected the second hand-written expectation.
On this arm64 host the pinned Rust fold returns negative zero for both
orders of signed zero. The K fold now agrees. Two independent mutations
exercise the two orders. The generated Rust probe compares all pairs
from a set including both zeros, both infinities, NaN and a subnormal.
The original empty-fold mutation B1 remains in the replay.

The M11 edit to gb_matches is equivalent. With one_in equal to one,
the remainder of every scrambled index is zero. See the explanation
alongside the sampled edits in [mutation-survivors.tsv](mutation-survivors.tsv).

The [adapter probe](oracle/adapter/probe.rs) covers the clock protocol,
packed writes, scramble, page promotion and forest measurement. Its
results are separate from the original Rust laws. The check also seeds
an early return in the K size query used to construct the Rust constant.
[Evidence](evidence.json) names the test that detects each skipped call.

The [ledger](coverage.csv) keeps lib.rs at rung 2. This crate has no
Rust dependent at the pin. The engine, checkpoints and reporting driver
remain in Rust. This crate vendors no base snapshot.
