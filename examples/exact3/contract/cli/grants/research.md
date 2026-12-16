# Grant scan experiment

The base revision 03cc742837 already contains both implementations and
their adapter. The group ledger uses physical lines throughout. The shared
CLI report describes the original lexer, scan-state and publication trials.

## Measurement protocol

Use every lexer input in the reader transcript in its original order.
Compare optimized Rust with the optimized K reader through its Rust
binding, including construction and destruction of the public result.
Check every result before timing. Warm both paths and alternate order
in repeated pairs, with a second Rust pass as a noise control. Report
elapsed nanoseconds and peak live requested heap bytes above each
pass's starting point. Keep raw samples. The shared host and a single
workload do not establish replacement parity.
