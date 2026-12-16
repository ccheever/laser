# Inventory experiments

Use Cargo input recognition as the baseline. Each of six alternating pairs
times one million filename classifications with identical borrowed UTF-8
inputs and a checked match count. Measure elapsed nanoseconds including
the generated binding. Neither classifier allocates or needs heap scratch.
The path generator compares under, input and validation with Rust before
timing. Retain the raw pairs. This measures a predicate, not a gate run.
Initial run in oracle/bench.csv took 53–118 ms for K and 23–50 ms for Rust. K validates UTF-8. Rust receives a str. Two longer-prefix traps were corrected with a guard. All 87 vectors then passed in each arm.

The 16-word base reader supplies decoded offsets. K stores keys once
and resolves every dependency against the sorted keys. A query borrows
an immutable graph and starts with fresh seen bits. This costs linear
space and potentially quadratic comparisons. Publication waits for a
complete projection. The pinned Rust character table generator supplies
the Unicode debug-escape ranges. First comparison covered 31 lock vectors.

K now issues Git, stat, read, Cargo and canonicalization requests and
compares before and after images. One- and eight-lock fixtures each
ran at one and two attempts per lock. Injected completions exercise
an unexpected rewrite, spawn error, stderr replacement, quote escaping,
Git failure, read failure, stale completion and cancellation. The current
append-only slab keeps old lock images until job release. Peak memory
can exceed Rust's one-image-at-a-time algorithm. Rust still constructs
the serde_json result object from K fields.
