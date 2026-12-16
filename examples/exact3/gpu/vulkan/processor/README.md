# Processor observations

This group owns the two test rows in [the ledger](coverage.csv). The
[plan](../PLAN.md) keeps the fixtures, test parsers, row rendering, OS
readings and judge in Rust. The table specifies the typed observations
to expose to K. The ledger records which parts have passed.

| Rust interface | K counterpart or oracle input | Owner and lifetime |
|---|---|---|
| States, mean_khz | gv_processor_mean | K finds the first matching old frequency and weighs deltas. The caller lends both snapshots. |
| triple, summary | gv_processor_spread | K consumes a scratch column and publishes the median and extrema. Rust gathers optional columns, prints and joins cells. |
| identities | gv_processor_identity | Rust splits cpuinfo into fields. K selects identity fields and the guest flag per part. |
| Class, System including allowed, capacities, classes, greatest, identities, caches, guest and on | gv_processor_rank | Rust interns text and supplies observations. K chooses evidence, the core and the first missing or different reading. |
| System::read, Sources::new, of, rows, hold, uncounted, begin | gv_processor_rank and host inputs | Rust owns files, affinity and clock snapshots for the reading. |
| Held::core and Drop | host only | The Rust guard restores affinity. |
| COUNTERS, counters | host inputs | Rust opens cycles then instructions independently and closes files. |
| Reading::frame, again, end, Ended::drained | gv_processor_delta, gv_processor_mean | Rust samples frames, collects core and clock observations and drains. K subtracts the raw perf words and orders the results. |
| Block including frames, times, drained, ends, cores, changes, capacity, switches, mhz, clocks, counted, threads and spent | GvProcessorBlock, gv_processor_block | K consumes numeric block data. Auxiliary columns stay in caller storage. |
| Block::busy, estimate, row | gv_processor_sample_busy, gv_processor_sample_estimate via gv_processor_block | K derives both readings. Rust renders cells. |
| EXECUTORS, counted_row | gv_processor_exact | K computes exact integer spreads, including half cycles. Rust names executors and prints the result. |
| sampling_row | gv_processor_sampling | K checks whole counts and computes cost and share. Rust supplies nanos and formats the row. |
| Attempt::say, accepted, discarded, complete_row | Rust fixture protocol | Rust buffers lines until the decision and marks discarded lines before retry. |
| Set including process, workload, held, executor and blocks, checked | GvProcessRecord, GvProcessorBlock, gv_processor_record | K checks typed process and block observations. The test parser owns strings, set reconstruction and printed row checks. |
| processor_tests.rs | typed replay and native adapter | Rust retains all tests and the frame judge. |

The K exports use synchronous mutable u64 word loans. Numeric indices
are checked before narrowing. No native handle or pointer survives a
call. A trap discards all unpublished output. No host opcode is needed.

Run `./check.sh` with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR,
CARGO_TARGET_DIR, RUST_TREE and the pins in the port environment.
The shared numeric runner uses 38 Rust and 9 Python lines here.
It checks computed NaNs by class and all other values by bits.

The benchmark workload is the two-frequency policy change from the
seeded refusal test. Time equal batches of optimized Rust and native K
including the ABI, alternating order after warmup. Record raw paired
nanoseconds, repeated Rust controls and working storage. This is a
baseline for one calculation. Shipping Rust stays in place.
