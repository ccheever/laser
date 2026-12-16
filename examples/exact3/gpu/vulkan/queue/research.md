# Queue evidence limits

K decides the confirmed completion prefix, inspection stop, retirement count and legacy view releases, fault publication prefix and offscreen target admission. Rust supplies typed driver statuses, table state and serials. The oracle compares the original reap, publish_faults and offscreen_target implementations on these snapshots.

The live GraphicsQueue needs a native Context and integrated command, allocation and presentation owners. Qualification, cancellation and re-creation require a real supported driver. The host manifest path also needs the full manifest decoder and shader registration, which these typed snapshots do not exercise.

The host check is reproducible from the Rust workspace with the command in
README.md. Only the rows with measured K comparisons receive rung 2.

Failure at the second or third inspection publishes older completions
and still retires eligible objects. A trace-held completion does not advance
the serial. A fault behind a higher serial cannot jump the FIFO. A lost
queue refuses an offscreen target before checking either dimension.

## Completion baseline

[observed] The original [vectors](oracle/vectors) and [evidence](evidence.json)
cover the snapshot oracle. The named workload in README uses the same
208-byte, three-flight row on both sides with six retirements. The
[21 pairs](baseline.json) give a K/Rust median of 1.032 with a seeded
95% paired bootstrap interval of 0.994–1.166. Repeat Rust/Rust gives
1.064 (0.961–1.126). Neither loop allocates per call. Process peak RSS
includes startup and prechecks. Both arms first compare all 26 words.
The initial harness accidentally included the bypass variable lookup
and an unoptimized test binding. Its 5.87 ratio measured instrumentation.
The recorded run compiles the untouched generated binding with rustc -O.

[inferred] The call boundary and residual bounds checks could matter on
these short prefixes. Measure batching only when a caller can preserve
inspection order. This comparator is equivalent optimized slice Rust.
The shipping VecDeque, driver waits, release effects and integrated queue
remain unmeasured. Keep Rust. The indexed loops need no syntax change.
