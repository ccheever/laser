# bench experiment

The initial differential uses unmodified release Rust, fixed fixture values and an LCG seeded in oracle/vectors.rs. Each test reads a length-delimited or fixed-width byte stream. A targeted mutation must make a replay group fail. The host supplied a compatible SDK for this run. The build uses the system archiver with rcs.

## Measurement rule

Run six alternating pairs of one million calls to scramble. Compare checksums and retain raw nanoseconds and process maximum resident bytes. Timer excludes startup, RSS includes it. Both loops use the same optimized harness. This includes K ABI cost. No parity claim.

## Laws and boundaries

The first six parity groups covered 590 cases or packed rows, including the full 60-cell matrix, sparse joins, small partial pages and empty inputs. The first run rejected eight seeded edits. The original six laws also passed in a scratch clone with nine bodies redirected, including both page laws, membership and movement. This exercises the large workloads with actual world counters, including the three fault cases. The Rust simulation, measurement loops, checkpoint queue, payload copies, query iteration and formatting are still present. No dependent of bench exists at this pin. This evidence cannot establish rung 3.

A checked u64 product introduced __multi3 on Wasm. For gb_moves the operands are widened u32 values. For page charges, pages times rows is bounded by entities plus rows and rows times pages divided by 64 satisfies the analogous bound. Explicit wrapping multiplication therefore loses no high bits. For replay the Lean cutpoint check rejected indexing derived from data.len divided by a record stride. A cursor with an explicit remaining-byte check worked.

## Workload comparisons

The journal now writes old rows and full promoted pages into a caller loan.
A short loan returns a failure and an unpublished prefix. The 48 workloads
compare charges with a real warmed Journaled and check the stored word ranges
with distinct synthetic data. The page copy comparison does not inspect
uninitialized Rust padding. The adapter uses K for first writes, old row contents, page scheduling,
byte charges and cadence. Rust still holds physical pages and Sim handles.
The sparse K query matches 32 stock world sums before and after a write and
compares structural counts to the law. The full-size tests use real Rust
queries. The timer asks the host to run and time a call, one sample at a
time. Differential checks count those invocations and the empty minimum.
The deterministic reduction uses synthetic elapsed times because two clock
readings cannot be expected to match bit for bit. The verdict comparison
includes ties, infinity and NaN.

The final adapter also calls K on each ordinary read and write and packs the
scalar fields for the two packed calls. The temporary columns add allocations,
so the adapter is unsuitable for measuring the cost of Rust's original layout.
The hand-written unsafe page reader still belongs to the Rust reference.

## Compiler update 2

The joined source and replay pass the unknown-name and duplicate
checks. The main production join has no eq_at calls, signed i64 slices, arena exports
or nonzero arena budgets. I checked f32 arithmetic against workaround
03. The duration and coefficient calculations that use inline decimal
literals operate in f64. The Wasm library and replay request a one MiB
stack and the runtime checks the heap base. The harness takes the compiler revision from `K_PIN` and records
the executable hash and the output of `rustc --version`.

The adapter gets both compile-time sizes by running the built K library.
At runtime K requests each clocked invocation, receives an elapsed
sample, and decides when the run is done. The host reads Instant and
invokes the supplied closure. Tests check zero runs, decreasing and
nonmonotone samples, final-state idempotence and invalid size ordinals.
All 40 sampled edits to lib.lsrk failed the replay, including changes
to signed-zero tie handling. See oracle/kmutate-lib.tsv. There is no real dependent for the integrated
criterion at this pin, so even the complete lib.rs stays at rung 2.

## Forest replay

The oracle builds 28 real Forest simulations, including incomplete
groups of ten, and records parent ordinals, local transforms and mover
changes after three ticks. K issues the spawn and attachment actions
and computes rotation with the unchanged math turn implementation.
Its measurement state requests warmup, a counted tick, thirty timed
ticks and thirty batches of a thousand idle ticks. The deterministic
completion test includes counter fallback and both minima. Rust owns
the engine, registers the two games and retains the mover handles.

## Audit replay

The new refusal group records three zero-row calls under catch_unwind
and all 64 combinations of packed lengths from zero through three.
An empty or unmatched join visits no division. The replay checks the
failing column, the exact written prefix and the unchanged suffix.
The adapter reconstructs the panic after publishing that prefix.
Counts that exceed the K representation fail at the boundary.

The default kmutate sample across 10 top-level K files produced
260 edits. The native vector runner exited nonzero for 248 and accepted
12. No seed timed out. A nonzero run can include a compiler rejection,
runtime trap or CPU guard. The targeted edits below require an explicit
failing replay group. Each sweep first checks the unmodified copy.
The raw results are in `oracle/kmutate-*.tsv`, including header-only
files where no edit was available. [The survivor table](mutation-survivors.tsv)
records the reason for each unchanged result.

[Sweep pins](oracle/mutation-pins.tsv) identify the compiler for each source file.
Unchanged sources retain their original mutation samples.
[Input hashes](oracle/samples.json) record each sample's revision, compiler,
source, raw TSV and complete set of replay inputs. The check validates
the current checkout digest and distinguishes earlier inputs. The targeted
edits run with two workers. A clean control must return zero. A mutant
must return the index of a failing group or fail a named three-arm test.
A compiler error alone cannot count as a targeted refusal.

## Typed journal and float comparisons

The World lends the old translation, rotation, scale and stamp at each
write. K stores the complete row, records the promotion queue and charges
a page exactly once when the threshold is reached. The adapter still
uses the engine's MaybeUninit page loans and copies physical pages.
It cannot safely read their uninitialized slots as ordinary K values.

The generated check includes the unchanged Rust Journal.note body and
compares 112,704 calls across six page sizes. It checks the bitmap, page
counters, saved order, charge including queued promotions and old bits.
The 96 generated float probes cover packed joins and timer reduction.
Both orders of signed zero use the runtime Rust fold on the pinned host.
Arithmetic NaNs compare by class. Other results compare by bits.

## Report tables

The CLI projects each measurement once into a typed K row. The K baseline
search consumes the prefix seen so far, falling back to the current tick
when no matching uncaptured row exists. The final summary selects the
first matching cells at the larger size. It excludes writes when looking
up join times. Missing observations give NaN. Rust still constructs and
times the engine and formats the results, including per-row
ratios. K chooses the lower of the two scattered costs.

The oracle lifts the original closures from main.rs. It supplies 4,096
generated tables to both implementations and compares all 57,344 final
fields, plus the baseline of each printed copy row. Those tables include
absent and repeated measurements, both signs of zero, both infinities,
NaN and a subnormal. The binary's supplemental test runs only in the
early-return experiment, after the original suite has been counted.

## Recorded run

The full check used Laser 3214567e and rustc 1.100.1 (20ddd0171 2026-11-25).
It passed 12 groups on optimized native, ASan/UBSan, Pilot and Wasm,
with 794 comparison units including fields, records and calls.
All 31 targeted parity edits caused replay failures.
Lean reported 107 approved and 66 residual sites on native64,
and 107 approved and 66 residual sites on wasm32.
Runtime checks remain at residual sites.

The early-return experiment refused 25 skipped runtime calls.
The [audit response](AUDIT-RESPONSE.md) covers the other probes.

| Implementation | Median ns per million calls | Median maximum RSS in bytes |
|---|---:|---:|
| Rust | 472,395.5 | 1,982,464 |
| K | 1,040,833.0 | 1,982,464 |

These measurements include K ABI overhead and whole-process RSS.
They do not predict the cost of a game tick. Both implementations
produced matching checksums in all six pairs.

## Rust integration results

| Run | Passed | Failed | Ignored |
|---|---:|---:|---:|
| Stock bench | 6 | 0 | 0 |
| exact-game-bench with adapter | 6 | 0 | 0 |

Every original law ran. The independent replay does not reproduce all
faults against a K simulation. The pin has no dependent of this crate.
