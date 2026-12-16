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
discarded. The runner now checks the unchanged copy and explicitly breaks
the doc flag in a private copy before invoking kmutate. The corrected
first pass led to added vectors for nested quotes, drive letters,
short UNC prefixes, incomplete file URLs, and exact cost boundaries.

The K state loans use u32 lengths. A single larger input or a concatenated
command store past that limit still needs streaming. The adapter assumes
well-formed catalog projections and unwraps ABI errors. K charge addition
uses checked arithmetic. The comparison does not cover wrapping a u64
total in an unchecked Rust build. Rust supplies elapsed times and controls
when a clock is read. Cancellation tests for suboperations are synthetic.

The separate ignored processor fixture passed in both forms. The ignored
200000-file stress fixture failed in both at build_directory.rs:18, where
read_dir of target/debug/deps returned NotFound on the initial reading.
It never reached the intended comparison. This is additional evidence
outside the default test totals. See oracle/stress-result.txt.

## Mutation results

The final six primary sweeps each seeded 40 changes. The first replay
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

The same 420000 calls in oracle/bench-result.txt took a median of
190833 ns in optimized Rust and 459000 ns through K. The combined
process peak was 3031040 bytes. The respective ranges of 174583–533375
and 456083–803916 ns show substantial variation on the shared machine.
Treat these as predicate measurements only. The experiments do not
justify a production switch.

## Final comparison

The production module spans six K files. Lean approved 343 sites and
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
