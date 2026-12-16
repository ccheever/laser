# Processor observations

This group owns the two test rows in [the ledger](coverage.csv). The
[plan](../PLAN.md) keeps the fixtures, test parsers, row rendering, OS
readings and judge in Rust. The [evidence](evidence.json) records the
observations that reached K and the controls that stayed in Rust.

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
The default check compares freshly harvested inputs with both committed
vector files. `./check.sh record` updates the extended vectors and
sample CSV from the pinned oracle. Use `./check.sh bench` for timing.
The release comparisons check computed NaNs by class and other values
by bits. Distinct calls are kept in first-seen order.

## Using the observations

Stage the siblings `processor_sample.lsrk` and `processor_record.lsrk`
from [shared](../shared/) beside the concatenated [join list](join.txt).
The shared declarations must precede local bodies. The production
build needs no Rust sources. Run from this directory with the group
environment set. The lead's root build uses the same manifest.

* [Numeric vectors](oracle/vectors) cover frequency snapshots and
  floating columns. [Typed vectors](oracle/observations) add all seven
  calls from [observations.lsrk](observations.lsrk) and
  [record.lsrk](record.lsrk). Each JSON line holds the symbol, input
  words, returned words and status. See [the adapter](oracle/adapter/)
  for field order. A consumer provides fresh zeroed result slots,
  except that the initial missing rank is u64::MAX.
* A record's first three words are completed blocks, held-core detail
  and frames per block. Core metadata, counter availability and block
  observations use tags 0, 1 and 2. K retains offsets into the loan
  through the call. Core identifiers use the OS range. u64::MAX marks
  absence. A process key is local to the record and a set key includes
  the workload, held state and executor. Status 0 accepts the prefix.
  Status 1 through 13 selects the first [diagnostic](oracle/adapter/record.in).
  The completed count locates its source line. Codes 14 and 15 reject
  malformed transport or storage exhaustion.
* [GvSample rows](oracle/samples.csv) give the 96 whole cycle observations
  of the synthetic two-executor record. Keys 0 through 3 denote free
  Vulkan, free wgpu, held Vulkan and held wgpu. Blocks start at one.
  Elapsed is running nanoseconds, equal to enabled time in this record.
  Count is cycles per block. There is no byte workload, so bytes is zero.
  [The consumer](oracle/samples.lsrk) reads the frozen public type.
* The native suite compares the complete passing test list on stock
  Rust and the overlay. The [stager](oracle/prepare.py) changes only
  processor support in scratch. Rust owns grouping, text precision,
  rendering, file and thread operations, and the judge. Live Linux or
  Android observations and the lead's dependent run remain outstanding.

## Scaffolding

The numeric oracle has 38 Rust lines. The typed harness has 128 Rust
lines of additional inputs and 357 lines of Rust adapter fragments
including their comparison branches. The benchmark adds 39 Rust lines.
Local Python staging and checks total 419 lines and K test helpers
119 lines. Counts exclude common Vulkan infrastructure, generated
bindings, generated replay code and copied Exact3 sources.

## Timing

The benchmark workload is the two-frequency policy change from the
seeded refusal test. Time equal batches of optimized Rust and native K
including the ABI, alternating order after warmup. Record raw paired
nanoseconds, repeated Rust controls and working storage. This is a
baseline for one calculation. Shipping Rust stays in place.
