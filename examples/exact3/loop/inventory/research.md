# Inventory experiments

Use Cargo input recognition as the baseline. Each of six alternating pairs
times one million filename classifications with identical borrowed UTF-8
inputs and a checked match count. Measure elapsed nanoseconds including
the generated binding. Neither classifier allocates or needs heap scratch.
The path generator compares under, input and validation with Rust before
timing. Retain the raw pairs. This measures a predicate, not a gate run.
Initial run in oracle/bench.csv took 53–118 ms for K and 23–50 ms for Rust. K validates UTF-8. Rust receives a str. Two longer-prefix traps were corrected with a guard. All 87 vectors then passed in each arm.
