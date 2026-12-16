# Processor evidence limits

K owns the median, extrema, total ordering and mean_khz for typed snapshots. The check runs the unmodified processor tests with those calculations redirected to K. A computed NaN median is compared by class. Every other result, including signed zeros, is compared by bits. Only distinct numeric calls are replayed across the three K builds.

The pinned tests also exercise cpuinfo parsing, record validation and host counters. The numeric adapter does not cover those paths. The identity-only case exercises no numeric entry. Live affinity, perf and procfs evidence needs a Linux or Android host. The original text reader and writer remain Rust controls.

The host check is reproducible from the Rust workspace with the command in
README.md. Only the rows with measured K comparisons receive rung 2.

The new snapshots cover repeated frequencies, no elapsed policy time,
counter regression and release-mode sum wrapping. The column owner uses
in-place insertion sort. This favors the short block columns used by
the fixtures. Rust uses a faster general sort for long unsorted inputs.
No speedup is claimed. No K entry decodes text or raw counter records.

## Baseline

On Darwin arm64, `./check.sh bench` ran the documented paired policy
workload. [Raw samples](oracle/baseline.txt) include the Rust repeat.
Median batches were 246,000 ns Rust and 636,833 ns K for 100,000 calls.
Both borrow 64 bytes of input payload with no heap growth in the loop.
K also uses a 16-byte header and result. This is a storage count, not
peak RSS. The external call and checks are included. A preliminary
measurement using the bypass-instrumented bridge (3.99–8.34 ms K) was
confounded by an environment lookup. The benchmark now links the
unaltered generated binding. There is no parity claim.

## Independent perf counters

The pinned processor test opens a file for cycles and refuses instructions.
K receives each endpoint's availability and all three native words. A
differential build retains the original expression from Ended::drained.
Seeded pairs with distinct enabled and running times detect swapped output
and wrapping errors that the equal-time fixture misses. The file remains
with Rust and no K state survives the synchronous delta call.

## CPU observations and whole counts

The typed stage now reaches all nine processor cases. K ranks allowed
cores and selects the first mismatch by column and core. Capacity ties
use numeric core ID, while hybrid performance ties use allowed order.
The parser supplies name tags and interned values. In particular the
flags of a part lacking a processor still contribute guest evidence.
K scratch arenas sort the whole-count columns. Computing the floor
median as the low endpoint plus half the distance avoids losing a
carry when both counts approach u64::MAX. A separate bit retains .5.
Sampling follows Rust's conversion to f64 before addition. The original
formatter and assertions check the reconstructed text.

## Process and sample tables

Each checked record now sends its parsed prefix to the K owner. K
allocates the published GvProcessRecord and GvProcessorBlock arenas,
updates process evidence in order, and reports how many blocks precede
the first refusal. The parser reports a later syntax error only after
that prefix passes. Repeated process metadata keeps prior capacity
evidence unless a new list was supplied. Generated guards exercise
truncated transports, repeated keys and reservation failure. The first
trial imported the shared types after a helper and failed. Moving the
importing fragment first fixed the build.

The original 59 passing test names also pass in the adapter workspace.
Only private support is replaced. The suite uses both admission records
and runs the processor cases with Rust comparison bodies removed. The
separate harvest stage keeps the Rust bodies for comparison. Live drain
time changed from run to run. The derived-value loan now carries only
its actual inputs (CPU, wall and optional MHz). The record check still
consumes every parsed drain time.

## Mutation findings

The first 40 changes per new unit exposed four missing tests. Disabling
negative off-time clamping, skipping the capacity-presence comparison
or dropping the held core histogram check survived for record.lsrk.
Starting in the flags field survived for observations.lsrk. Added
negative off-time, absent evidence in both directions, an empty held
histogram, a repeated held core and an orphan flag token. The repeated
campaign refused all 80 changes. The separate inherited numeric sweep
keeps its historical compiler and its two equivalent changes.
