# Processor observations

The group owns two test paths. The [evidence](evidence.json) covers
nine original processor tests, the numeric and typed oracles, and the
release adapter. It retains the lead's top-level numeric data so the
linked runner can still validate the original call stream. The
`observations` object records the extended stage independently.
The release compiler approved 252 of 505 sites in the full processor
graph with Lean. The other 253 retain runtime checks.

The 63 numeric vectors cover repeated frequencies, no elapsed time,
counter regression, release-mode wrapping and floating total order.
The 458 typed vectors include 96-block records and their refusals.
The three K builds and Wasm each passed 16 numeric tests, 80 typed
tests and four shared sample consumers. The sample inputs project
existing columns and add no distinct vectors. All eleven entry bypasses
were detected. After removing the oracle expressions, the nine original
tests also detected result corruption after each of the eleven successful
K calls, one symbol at a time. The [per-test calls](evidence.json) distinguish original
cases from extra boundaries and seeded data.

## Baseline

On Darwin arm64, `./check.sh bench` ran the documented paired policy
workload. [Raw samples](oracle/baseline.txt) include the Rust repeat.
Median batches were 246,000 ns Rust and 636,833 ns K for 100,000 calls.
Both borrow 64 bytes of input payload with no heap growth in the loop.
K also uses a 16-byte header and result. These counts describe payload storage. The external call and checks are included. A preliminary
measurement using the bypass-instrumented bridge (3.99–8.34 ms K) was
confounded by an environment lookup. The benchmark now links the
unaltered generated binding. There is no parity claim.

The [second run](oracle/baseline-repeat.txt) also measured process
memory in fresh launches of the same binary, one batch per engine.
Both peaked at 1,589,248 bytes RSS. The paired timing medians were
234,792 ns Rust and 477,500 ns K with a Rust repeat of 233,250 ns.
Noise and the common process image limit the memory comparison. K's
call boundary remains in the measurement. Both short-column sorts
use insertion sort and may regress against Rust on long input.

The [audit run](oracle/baseline-audit.txt) includes the checked-mode
branch with wrapping arithmetic selected. Median time was 444,334 ns
Rust, 1,204,667 ns K and 447,292 ns Rust repeat. Both peak RSS readings
were 1,605,632 bytes. Timing varied substantially across launches.

## Arithmetic and refusal order

The audit found two representation problems. usize::MAX could be mistaken
for a missing current or held core, and the off-time calculation could
preserve a negative zero when native Rust selected positive zero. Separate
presence bits and a host tie rule resolve them. The adapter checks all
eight combinations of signed zero for CPU, wall and printed off time.
The guard for malformed exact-count columns now has its own seven-word
input. An eight-word ranking header is a valid exact column.

The [mode probes](oracle/modes.in) compare stock and adapter results
with overflow checks enabled and debug assertions disabled, then vice
versa. K checks ticks, product and running sum in order, and checks the
core histogram sum after the time checks. The adapter turns the returned
codes back into panics. Both probes also check the empty spread panic.
Release arithmetic wraps. The default Cargo run uses release settings.

A [seeded stream](oracle/generated.in) compares one million synthetic
cpuinfo strings, one million block header sequences, one million
two-block summaries and one million typed records with Rust. The
header oracle uses the original set key and numbering rule. For
summaries it checks both raw columns and the original rendered row. Inputs are valid Rust strings. K consumes token and record
words. The Rust test parser still owns raw text. The stream reaches
acceptance and all 13 block diagnostic codes. The fixed tests also apply
the 78 pairs of defect injections after a good block and before a later
defect. Mutually exclusive faults in the same cell can overwrite one
another. Rust supplies the expected first result for each combination.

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

The shared process record now indexes an owned K evidence arena.
An update to the held core can preserve a previous list of capacities.
Repeated metadata appends new values and updates the row's offsets.
The entire arena is released when the record returns. The first-seen
ordering and block numbering for each process, workload, executor and
held state now come from `gv_processor_order`. The parser consumes
indices as it encounters block lines. An earlier block refusal therefore
still wins over a later numbering error. Bad numbering takes precedence
over a malformed cell on that line.

The summary now stores shared block rows, including estimates, then
computes eight spreads, the thread bounds and four time totals in K.
K only sums complete columns. In checked mode, an absent final reading
must suppress an earlier overflow in the same column. A borrowed scratch
prefix lets each column use the same K sort as triple. The input values
remain after the prefix. The test with 34 blocks checks scratch reuse
across the output header. Table insertion and sorting can both take
quadratic time.

A native comparison exposed a negative NaN in the wrong extremum.
Converting to bits canonicalized the sign before total ordering. K now
retains the input sign through the sort and canonicalizes NaNs on output.
For an invalid arithmetic operation the adapter supplies the native
invalid-operation sign convention. Tests cover both sign conventions,
explicit negative NaNs, zero frames and a non-finite wall time.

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
campaign refused all 80 changes. The later audit ran all three units
on 3214567e. The shared record work changed only record.lsrk. Its first
sweep exposed a missing test for the sign of an explicit wall NaN.
The added test overrides each invalid-operation convention with the
opposite explicit sign. The repeated two-job Wasm-first sweep refused
39 of 40. Running the per-counter mismatch checks even when presence
already agrees is equivalent. The unchanged numeric and observation
sweeps retain 39 and 40 refusals respectively. The numeric survivor
repeats NaN canonicalization. See the [equivalence arguments](mutation-survivors.tsv).

## Scope and integration limits

The ledger leaves processor.rs partial. The test parser still tokenizes
cpuinfo and tab-separated records, interns strings, reconstructs sets
and compares formatted rows. Rust owns frame accumulation, attempt
publication and discard, sampling from files and clocks, affinity,
counter opens and cleanup. No new Exact3 or external dependency was
needed. The frequency-to-f64 helper remains local. The record arenas
use the lead's two modules unchanged. The directory and layout graph
examples informed the choice of temporary arena ownership. Neither
example is a dependency.

The lead owns the final Linux gpu-census link. Its Vulkan dependency
is disabled on Darwin and the processor helpers are private to the
test executable. The 59-test result cannot establish rung 3. Actual
sysfs, affinity and live perf behavior also need an appropriate host.
[Lead notes](NOTES.md) retain the root inventory failure and the
separate build probe with corrected paths. No shipping replacement is proposed.
