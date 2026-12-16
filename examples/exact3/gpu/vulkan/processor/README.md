# Processor observations

This group owns the two test rows in [the ledger](coverage.csv). The
[plan](../PLAN.md) keeps the fixtures, test parsers, row rendering, OS
readings and judge in Rust. The [evidence](evidence.json) records the
observations that reached K and the controls that stayed in Rust.

| Rust interface | K counterpart or oracle input | Owner and lifetime |
|---|---|---|
| States, mean_khz | gv_processor_mean | K finds the first matching old frequency and weighs deltas. The caller lends both snapshots. |
| triple | gv_processor_spread | K consumes a scratch column and publishes the median and extrema. Rust prints the cells. |
| summary, Block::millions | gv_processor_summary | K retains shared rows, computes the eight spreads, thread range and process and thread totals. Rust prints the returned cells. |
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
| Set including process, workload, held, executor and blocks, checked | GvProcessRecord, GvProcessorBlock, gv_processor_order, gv_processor_record | K owns set indices, block numbering, process evidence and block checks. Rust reconstructs the requested sets from K indices and checks printed rows. |
| processor_tests.rs | typed replay and native adapter | Rust retains all tests and the frame judge. |

The K exports use synchronous mutable u64 word loans. Numeric indices
are checked before narrowing. No native handle or pointer survives a
call. A trap discards all unpublished output. No host opcode is needed.

Run `./check.sh` with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR,
CARGO_TARGET_DIR, RUST_TREE and the pins in the port environment.
The default check compares freshly harvested inputs with both committed
vector files. It stages the harness in `$CARGO_TARGET_DIR/vulkan_processor`
and writes the run's evidence.json there. The checkout remains untouched.
Use `./check.sh record` to regenerate the extended vectors and sample CSV
in the staged checkout/processor/oracle directory. Use `./check.sh bench`
for timing and `./check.sh build` for the Rust-free native and Wasm builds.
The latter reads only the manifest, K sources and environment, including
K_PIN. It writes standalone/evidence.json under the same target directory.
The release comparisons check computed NaNs by class and other values
by bits. Distinct calls are kept in first-seen order.

## Using the observations

Stage the siblings `processor_sample.lsrk` and `processor_record.lsrk`
from [shared](../shared/) beside the concatenated [join list](join.txt).
The shared declarations must precede local bodies. The production
build needs no Rust sources. Run from this directory with the group
environment set. The lead's root build uses the same manifest.

* [Numeric vectors](oracle/vectors) cover frequency snapshots and
  floating columns. [Typed vectors](oracle/observations) add all nine
  calls from [observations.lsrk](observations.lsrk) and
  [record.lsrk](record.lsrk). Each JSON line holds the symbol, input
  words, returned words and status. See [the adapter](oracle/adapter/)
  for field order. A consumer provides fresh zeroed result slots,
  except that the initial missing rank is u64::MAX. An independent
  presence flag distinguishes a missing current core from usize::MAX.
  Word 1 of the mean and record inputs selects release wrapping (0)
  or checked arithmetic (1). The adapter passes the same setting as
  the test build's overflow-checks. Mean codes 4 and 5 restore the Rust
  addition and multiplication panics. Word 2 of the block input carries
  the native max(-0, +0) sign rule for off-time subtraction.
* A record's first three words are completed blocks, held-core detail
  and frames per block. Core metadata, counter availability and block
  observations use tags 0, 1 and 2. K retains offsets into the loan
  through the call. Core identifiers retain the full usize range. Core metadata
  uses a presence word. Block flags encode held in bit 0 and missing
  start and end observations in bits 1 and 2. A process key is local to the record. The set key includes
  the workload, held state and executor. Status 0 accepts the prefix.
  Status 1 through 13 selects the first [diagnostic](oracle/adapter/record.in).
  The completed count locates its source line. Codes 14 and 15 reject
  malformed transport or storage exhaustion. Code 16 signals checked
  overflow when summing frame counts.
* `gv_processor_order` receives a count slot, N result slots, then N
  five-word headers (process, workload, executor, held state and printed
  block number). The result gives the length of the accepted prefix
  and its first-seen set indices. Code 17 signals bad numbering.
* `gv_processor_summary` reads a 32-word header, N scratch words and N
  22-word observations. The [conversion](oracle/adapter/sets.in) lists
  their order. Word 31 carries checked overflow in bit 0 and the sign
  convention for invalid floating operations in bit 1. Result word 0
  marks the eight present spreads and three present pairs. Words 1
  through 24 hold median, minimum and maximum bits per column. Words
  25 through 30 hold thread extrema and both user/system totals.
  Code 16 signals a checked total overflow.
* [GvSample rows](oracle/samples.csv) give the 96 whole cycle observations
  of the synthetic two-executor record. Keys 0 through 3 denote free
  Vulkan, free wgpu, held Vulkan and held wgpu. Blocks start at one.
  Elapsed is running nanoseconds, equal to enabled time in this record.
  Count is cycles per block. There is no byte workload, so bytes is zero.
  [The consumer](oracle/samples.lsrk) reads the frozen public type.
* The native suite compares the complete passing test list on stock
  Rust and the overlay. The [stager](oracle/prepare.py) changes only
  processor support in scratch. Rust owns text precision,
  rendering, file and thread operations, and the judge. Live Linux or
  Android observations and the lead's dependent run remain outstanding.

## Scaffolding

The numeric oracle has 38 Rust lines. The typed harness has 471 Rust
lines of additional inputs and 454 lines of Rust adapter fragments
including their comparison branches. The benchmark adds 39 Rust lines.
Local Python staging and checks total 619 lines and K test helpers
264 lines. Counts exclude common Vulkan infrastructure, generated
bindings, generated replay code and copied Exact3 sources.

## Timing

The benchmark workload is the two-frequency policy change from the
seeded refusal test. Time equal batches of optimized Rust and native K
including the ABI, alternating order after warmup. Record raw paired
nanoseconds, repeated Rust controls and working storage. This is a
baseline for one calculation. Shipping Rust stays in place.
