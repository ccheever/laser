# Admission experiment

The primary microbenchmark will decode mixed six-byte bodies with valid and malformed shapes. Use identical inputs for release Rust and K, black-box the inputs, compare checksums, alternate execution order and retain raw elapsed nanoseconds and process peak RSS. Neither decoder should allocate. This experiment cannot establish performance for full plan inspection.

## Direct operand

Two LoadDerive literals were harvested from tests/regions.rs. Rust and K matched on 1,000,000 generated bodies including 414,045 successes. All 74 replay vectors passed on the three test builds and wasm32. The initial 20 mutations were refused. The direct call borrows one slice, allocates nothing and needs no retained state. On this shared host elapsed times overlap widely. Peak process RSS in baseline.json includes the harness, with a minimum of 1,622,016 bytes in both arms. No speed claim.
