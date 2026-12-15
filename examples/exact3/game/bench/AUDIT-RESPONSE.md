# Bench audit response

Both reviews verified the claimed files. The public timer takes
nonnegative durations. The direct K slice helper can also receive
negative zero, which exposed a signed-zero discrepancy in E5.

The new timer test failed before the correction. It passes both orders
of signed zeros to gb_least and compares the result bits. The fold now
selects the incoming value on equality. Reverting to strict comparison
fails the timer replay. Empty input still returns positive infinity.
The test also checks the original empty-fold mutation B1.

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
