# Gate experiments

The first comparison takes the six CPU readings of the busy budget test
and adds exact boundaries, prefixes, overflow and seeded readings. The
original BudgetMiss method answers every case in a scratch copy of the
module. Laser test agrees on 42 inputs. Three altered predicates disagree.
Neither agreement nor Lean checks prove the surrounding receipt lifecycle.
The K predicate borrows bytes and allocates nothing.

The optimized test harness needed CARGO_PROFILE_RELEASE_DEBUG_ASSERTIONS=true.
The stock release test build fails with E0599 at checks/tests/apple_trace.rs:154
and six further uses of Work::counts, which only exists with debug assertions.
The unchanged predicate still runs optimized. In oracle/baseline.json the median
of nine pairs for 420000 calls was 195334 ns in Rust and 507625 ns through the
K ABI. The process peak was 2998272 bytes for both together. The loop includes
a Rust black box and an FFI call on the K arm. This cannot isolate the code
generation cost or establish gate parity.

The next 81 inputs combine both command tests in day_two with control
operators, comments, quotes, escaped newlines, and invalid step forms.
K checks whole steps before discarding harness flags. A nine-byte decoded
prefix suffices for shell keyword comparisons. The assignment detector
continues through the full word. Command output is scratch until the
length fits. The local parser replaces the gate uses of shlex and the
Cargo separator regex. UTF-8 validation uses base snapshot 007 unchanged.

## Directory, policy and diagnostic comparisons

Rust supplies 24 discovery durations, five interruption strings, the
default file limit and 20 real directory cases. The gate fixture supplies
eleven CPU and wall readings including the busy budget table. The replay
compares measured milliseconds, waiting, time bits, calls, miss count,
class and receipt count. K state probes check stale replies, cancellation
during open, lock contention, error precedence and a smaller directory
when the lock is acquired. Lock and directory effects stay in Rust.

Diagnostic replacement scans validated UTF-8. The host walks serde values
and skips append objects. The Rust expression handles URLs as single
tokens. In addition to examples, the vectors insert every ASCII byte
between possible path components. Invalid UTF-8 has a separate refusal
check because Rust accepts only str here. The generated native comparison
uses the actual regex from the untouched evaluate source.

## Queue and lease

A command leader carries one status and an optional miss. A second queue
segment holds at most one retry per selected row. This allows identical
commands to share a result after all first attempts, with separate
receipt publication. Sorting and finding a command leader are quadratic
in the selection size. Rust uses a sort and ordered maps. The benchmark
above says nothing about this tradeoff.

The index owner retains a held-slot mask through partial acquisition.
K issues a close on every acquired handle on refusal. The listing ends
before creating a fresh temporary directory. A busy live file is closed
without removal. The first error survives later cleanup errors. Tests
check the actual handle order and successful transfer mask. Only these
suboperations use the request protocol. Whole-gate persistence and
cancellation still require the other producers.

## Evidence limits

The pinned checkout has no Git metadata. Tests that construct their own
repositories can still run. The original and projected suites both report
the three failures excerpted in oracle/stock-failures.log. The first
day_two failure does not print the verdict, so its cause is unconfirmed.
Both day_two fixtures embed temporary paths under the lane's home
directory. The second reports revision:home-path. Bun is missing for the
third failure.

The initial sweep did not use the mutated working directory because a
Python default argument retained the original path. Those counts are
discarded. The original six-file runner checked the unchanged copy and explicitly broke
the doc flag in a private copy before invoking kmutate. The corrected
first pass led to added vectors for nested quotes, drive letters,
short UNC prefixes, incomplete file URLs, and exact cost boundaries.

The K state loans use u32 lengths. A single larger input or a concatenated
command store past that limit still needs streaming. The adapter assumes
well-formed catalog projections and unwraps ABI errors. The new debit
operation stages a single step before adding it to running totals.
It returns the index of a checked overflow after applying earlier edits.
The oracle also compares unchecked sums that wrap. Rust supplies elapsed times and controls
when a clock is read. Cancellation tests for suboperations are synthetic.

The separate ignored processor fixture passed in both forms. The ignored
200000-file stress fixture failed in both at build_directory.rs:18, where
read_dir of target/debug/deps returned NotFound on the initial reading.
It never reached the intended comparison. This is additional evidence
outside the default test totals. See oracle/stress-result.txt.

## Mutation results

The original six primary sweeps each seeded 40 changes. The first replay
rejected 224 of 240. Additional queue and index tests rejected 12 more.
The sweep records do not distinguish duplicate operators on one line.
The follow-up tested all matching positions. One short queue test initially
failed to distinguish a missing length check because its cursor was also
invalid. Making the cursor valid isolated the length check.

Four changes preserve behavior. Two assign the existing value on equality,
the queue size equality is refused by the subsequent exact size check,
and the URL terminator cannot itself begin a path. See mutation-survivors.tsv
for locations. This is a sample. It does not establish exhaustive fault
coverage.

## Rerun with the expanded module

The same 420000 calls before the ledger changes took a median of
190833 ns in optimized Rust and 459000 ns through K. The combined
process peak was 3031040 bytes. The respective ranges of 174583–533375
and 456083–803916 ns show substantial variation on the shared machine.
Treat these as predicate measurements only. The experiments do not
justify a production switch.

## Six-file comparison before Update 7 work

The baseline module spanned six K files. Lean approved 343 sites and
retained 174 runtime checks per target. Each of the three laser test
arms passed 366 cases. The same 366 entry points passed in Wasm. There
were 351 recorded inputs and 15 state or boundary probes. The follow-up
suite reran those 15 probes alongside three new ones. All 23 named K
changes failed a test. All 23 default-answer adapter bypasses failed the
contract. The contract addresses delegated calls directly in some cases,
so a bypass count alone cannot establish integrated ownership.

The native generator exercised build derivation, preparation and path
replacement on a million iterations each. It found 46706 accepted builds,
166557 build-only preparations and 99968 invalid byte sequences. Invalid
sequences are refusal probes on the command inputs. The path corpus is
valid UTF-8 after lossy conversion. Each valid input is checked against
the corresponding stock function.

Both original runs had 81 passes, three failures and four ignored cases.
One Linux-only case is excluded on Darwin. The separate stress check is
recorded above. Cases in the assigned files also call unported services
and three default cases fail. No test file is credited as
fully replayed. Cargo metadata found zero dependent packages.

## Typed table and command results

The compiler in the lane environment was already at 3214567e. The pre-edit
check reproduced the six-file counts above. Importing LoSpan from the
unchanged shared module worked in a local arena row. The ledger uses one
in-place heap sort for two tables. On early return, the input is the
reported units across all five verdict lists. A binary search for each
selection avoids building a Rust HashSet. The result preserves repeated
unreported names in gate order followed by hourly order. On failure-file
retention, the comparison is signed Unix seconds, nanoseconds and finally
the path component. All parents are identical. The host only submits
names of regular gate JSON files. A temporary file is published after the
selected removals. Rust still holds OS paths and performs the I/O.

When a shared command fails, K stores a one-based failure index in the
queue slot previously reserved for a pending miss. Any later confirmation
of that command must use the failed outcome. It only needs a nonzero
marker to bypass receipt reuse before consulting the outcome. The original
command and reason survive in the append-only verdict and are copied into
the new finding at publication. The adapter no longer keeps a duplicate
failure cache.

The formatter takes whole seconds and subsecond milliseconds separately.
This represents Duration::MAX without overflowing a u64 millisecond total.
The confirmation note and the final failure share a writer. The full log
stays with the caller while the published tail is cut at a Unicode scalar
boundary by the shared process module. Wall, timeout and confirmation
integration cases passed in the focused run.

The generated probes compile unedited Rust statement ranges in small
projections. This tests the arithmetic and collection behavior apart from
the rest of the gate. In the debit oracle both binary64 inputs receive
positive and negative zero, infinities, NaNs with payloads and subnormal
values. The result and the four integer accumulators are compared after
a caught Rust panic as well as after normal completion. The ordinary
gate fixtures also run through the full Rust types.

The two new sweeps were isolated from the six recorded sweeps. The
ledger fast stage caught 28 changes and the remaining guards caught
seven. The supplemental probes rejected four more, including a dropped
NaN payload and a lost wall-bound check. The seconds comparison can use
either strict or inclusive order after excluding equality. The message
fast stage caught 34 changes and its guards caught another five. Its
last change concerns an unreachable twenty-first decimal digit. These
are the two equivalences added to mutation-survivors.tsv.

The parent ledger still prevents its full check from launching. A separate
scratch assembly used the parent joined.py group_source and probe for all
seven present groups. Laser check accepted the resulting 16 modules with
zero diagnostics. The graph includes the 89-record and 503-field probe.
This was a type check. It did not run the parent's combined adapter.

The new predicate benchmark in oracle/bench-result.txt has medians of
282917 ns in Rust and 452291 ns through the K ABI over nine paired runs
of 420000 calls. The process peak RSS was 2981888 bytes. Both implementations
ran in the same process. This is a stale-declaration microbenchmark and
does not measure the table, formatter or full gate.

## Eight-file comparison on 3214567e

The full run passed 468 cases on each of optimized native, the
forced-check sanitizer, Pilot and Wasm. Each release build recorded
514 Lean approvals and 326 residual checks. The new code and shared
process module add sites to both totals. The 102 new cases include 52
ledger and 36 message projections from the stock statements. Fourteen
more exercise refusal and state boundaries.

The native differential compared a million inputs apiece for the three
original command and path operations, reported-name selection and file
retention. Another million command cases produced 750000 failure strings
and 499998 confirmation notes, all byte-identical. Debit comparisons
used one million inputs per overflow setting. The 9901 checked panics
agreed on the committed prefix. The wrapping comparison had no panics.

All 25 discovered bindings failed their contract on a skipped first call
and on a poisoned first scalar return. The correct first answer masked
the poison in each of the 25 negative controls. Seven answers came from
the unmodified Rust functions and 18 were fixed interface projections.
The contract probes some bindings directly. It cannot rule out an
independent Rust computation in an untested caller.

Stock and adapter agreed by name on 81 passes, three failures and four
ignored cases. The extra real-processor test passed on both sides.
The extra dependency-directory case failed at the same first read in
both runs. The seeded worktree still requires a Git HEAD. No coverage
row was raised.
