# Session command findings

## Clock walk

The first 16 vectors reconstruct the captured deadline sequence from
state_tests.rs and the explicit seeks from scroll_clock.rs, then exercise
a settle, a different event, a refused seek and a refused firing. Rust
materializes the Turn objects. K updates the time. The release oracle
requires rustc -Cpanic=abort to match the workspace. Its initial link
reported “the crate exact_engine_api requires panic strategy abort which
is incompatible with this crate's strategy of unwind”.

[Raw pairs](bench.json) include one generated binding call per turn.
Both readers borrow 3,584 bytes of inline Turn storage and need no extra
heap allocation by inspection. These counts exclude fixture construction
and the already allocated firing payloads. In the first ten pairs,
200,000 walks took roughly 3 ms in Rust and 8 ms through K. This is a
baseline on a shared machine. It conflates projection and call costs
with arithmetic and provides no evidence of shipping parity.
