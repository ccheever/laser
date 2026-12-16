## First differential

The pinned release Rust tests passed (85 cases, 10 ignored in the two
packages together). The first replay uses explicit u32 lengths, borrowed
bytes and fixed-width wrapping arithmetic. See evidence.json for counts.
No replacement timing claim follows from scalar tests. Shipping Rust stays.

## Marker walker and cell placement

The marker oracle observes actual checked admission on temporary
directories. The three K builds replay 78 images, including interrupted
staging, torn checksums and the seventh slot, plus 48 writes whose
storage class comes from the live database. Integration swaps kind.rs
and the cell predicate out of a scratch copy of the production crate.
Caller-owned filesystem completions keep native descriptors in Rust.
The six-word scan state has no allocation. Nested iteration is one level
deep. Synthetic probes cover permission fallback and a lost directory entry.

The benchmark alternates nine pairs after a warmup. One million record
decisions took median 1.87 ms for the original predicate and 2.85 ms for K.
Both requested zero heap bytes. Raw samples are in oracle/baseline.csv.
This includes the K ABI on every cell. It excludes SQL execution and is
a regression on this host. Keep shipping Rust.

## SQLite policies

The pinned native.rs is also compiled as a private module in the oracle
example. The harness appended to that module calls the private functions.
It records the statements from the SQLite trace callback for new body,
update, return to inline, delete and repeated delete. The trace distinguishes
reads from writes. Two calls that run identical SQL share a trace tag.
Some successful completion inputs are inferred from the next statement.
The unmodified tests exercise real change counts, damaged cells, rollback
after both tables were edited, and retry. The static release file-host
tests hit both the marker walker and writes.

The stamp toggles even on an empty strict batch. Failure before commit
still exits via the transaction guard in rusqlite. A missing referenced
row is a K refusal. Host failure text, the connection, statement cache,
VFS and locks remain native. SQLite is the implementation of the query
engine, so claiming complete coverage of native.rs would overstate this
experiment. The ABI has no direct sqlite3 owner. Source joins include the
unchanged API files from store/api. The record-only import trial cannot
transport SaResult through a call. No Rust reimplementation of the K
API helpers or new shared utility is required.

The mutation table includes allocation decisions, WAL credit, failure
mapping, header and selector checks, and statement order. Compiler proof
counts include the vendor code and residual checks remain enabled.
The marker harness also tests the permission fallback sequence with a
synthetic completion. Its host error is synthetic because real permission
results depend on the user running the tests.

All six normally ignored schema cases passed serially on the adapted
release build. That includes the warm point/gather/range timings and
the large matrix. The matrix checks the production schema before its
direct SQL comparisons. The comparison schemas, byte meter and page
reader remain Rust controls. The inter-kind race reports simultaneous
admissions and failures without asserting exclusivity across kinds.
Passing this case establishes execution only. The K-backed driver
and exclusive schedule passed separately. See evidence.json for the
commands and overlapping counts. The matrix is sensitive to host load.

One audit found a missed transition. A NotFound from entry metadata
during enumeration must select the staged sibling. The first version
changed the action to inspect the sibling and then immediately consumed
the same failure again. The new synthetic test injects NotFound at the
metadata call and again during the sibling scan. The second loss must
finish the search. The mutation named entry disappears restores the bug.

Fixing that transition also revealed a gap in the original sibling
mutation. Changing the first directory error from NotFound to
NotADirectory was rescued by the new outer NotFound handling. All 229
cases passed on the mutant. A fourth synthetic check supplies
NotADirectory on the original path and requires the error to propagate.
The original mutation stays in the table.

## Timing variation on repeated integration

The first serial schema run passed all six cases. A later run passed
five and failed small_commit_elapsed_stays_within_a_quarter. The
control median was 2.171 ms. Empty and populated body tables took
2.891 and 2.942 ms. The same test run alone on the same binary passed
with 3.044, 3.197 and 3.687 ms. The 25 percent budget is unchanged.
The failure output is in the lane report. Timing remains a risk.
The check runs the matrix last and returns failure on an assertion.
The earlier full check passed all six schema cases in 778.99 seconds.

## Host requests and completions

The new integration replaces the production body of native.rs instead
of splicing individual decisions into it. The scanner, open, destroy,
transaction, credit, gather and cursor drivers all run at the ABI.
The host supplies operation results and retains the actual descriptors,
SQLite objects, borrowed rows and error strings. Fixed SQL lives in K.
Sixteen statements are compared byte for byte with the private Rust
constants. Additional traces exercise suspension and failure, including
an empty-directory recheck, release after a failed prepare, loss after
publication, a sticky failure on retry and nested snapshot reads.
Synthetic completions isolate policy. They cannot establish filesystem
atomicity or the lifetime of a foreign column loan.

The audit checks names and the unsafe compiler cases before building.
SQL identifiers inside literals first looked like unresolved calls.
Stripping string contents before scanning calls fixed the false alarms.
The build mode uses the committed K alone. No generated SQL is needed.
The original placement benchmark still describes the same operation.

## Audit on the second compiler update

The compiler now checks unresolved calls. The scan found five literal
eq_at needles, no f32 arithmetic, duplicate names, Arena exports or
signed 64-bit slices. The joins still carry record results and target
builds so the plain-record import feature cannot replace them.

An independent kmutate sample took 12 faults with seed 1 from each of
the five implementation files. It accepted three of the 60. The old
cases missed exactly 32 WAL bytes, the 72-byte identity prefix and
acceptance of an empty staged file. The new native_edges case checks
both sides of these decisions and the three edits remain in the explicit
mutation suite. The query checks now cover all 28 IDs, the first unknown
ID and a loan one byte too short.

The prior integrated check passed five of six schema cases in 521.39 s.
The warm small-value gather ratio reached 1.421 against 1.26 and the
forward range ratio reached 1.492 against 1.23. The single unchanged
case passed separately in 1.91 s. The repeat matrix was interrupted
after the same case failed again. Running all five schema laws on a
single CPU passed in 137.63 s. The current SQLite check was launched
on one CPU to reduce migration. These measurements do not establish
stable performance on a shared host.


The expanded sample and the separate replay of each survivor are in
oracle/kmutate.tsv. The replay edits one line in a fresh source copy
and runs `./check.sh mutate`. A dash means the initial check already
refused the edit. The recheck refused every behavior-changing survivor.

## Third compiler update

The shared compiler changed while the earlier checks were running.
The replacement runs use a byte-identical scratch copy of the binary
named by the environment so that every invocation uses the same pin.
The update accepts more record imports and checks edits of fields and
elements. The crate already uses local variables or writable slices.
The existing source join preserves the original vendored files, their
private helper names and the single ABI used by the adapter.

The full run on 2f0700f0 passed all six unmodified schema cases on
CPU 76 in 878.95 seconds. The wall-clock and read-time caveats above
still apply. Nine additional paired samples on that pin are in
oracle/paired-2f0700f0.csv. Placement medians were 3.631 ms Rust and
4.670 ms K. Both sides requested zero heap bytes.

## Archive audit

The seed 1 sample covers 40 faults per production file. Of 200
changes, 192 failed initially. The expanded replay rejected the other
eight, covering the lower ASCII digit, absent staged sibling,
fixed selector and non-file probes, zero range limit, missing old row
and both unbounded endpoint encodings.

The release generator uses the stock Rust byte predicates from the
pinned workspace. It substitutes memory for file and SQL reads, leaving
the CRCs, header validation, journal rules and epoch decoding intact.
It varies the file names, non-UTF-8 bytes, magic, size, version,
checksums, trailing bytes, sectors and epoch stamps. K receives the
actual probe completions. The key and range checks use the stock
validate_key and Range::has_entries, including overlapping invalid
endpoints, reserved prefixes and zero limits. The complete filesystem
and SQLite calls are exercised separately in the Rust suites.

The adapter checks host-sized key and value lengths before converting
them for the ABI. If either endpoint exceeds the ABI width, the same
low-then-high validation order applies. A preceding reserved key still
wins over a later length error.

## Fourth compiler update

The new name vectors use real Rust directory probes, including a valid
inner log. In both paths the adjacent characters f and g separate an
incarnation from an unrelated directory. The old replay accepted both
under the injected fault. The new one rejects that fault. It checks all
serial width transitions separately. See AUDIT-RESPONSE.md for the
remaining findings and the second sample of 200 seeded mutations.

The new caller checks need the numeric results of sq_space and sq_lease.
Stock and adapted probes independently observe the byte total and the
lease transitions. Both probes run in the test module where the private
state is available. The host still owns the live connection, the lease
descriptor and calls to SQLite. Four more decisions now run in K,
covering delete draining, scan direction, cell errors and busy checkpoints.

Nine paired placement samples on 9d7587d8 are in oracle/paired-9d7587d8.csv.
The medians were 4.545 ms for Rust and 5.777 ms for K. Each reported
zero allocated bytes. These measurements cover cell placement only.

The first Linux archive run on 9d7587d8 passed the five schema laws.
The matrix stopped at matrix.rs line 812 with OS error 28 while copying
a database on the shared scratch disk. On the full retry, the test
temporary directory used a filesystem with more space. All six cases
passed in 726.00 seconds, including both unchanged warm time assertions.
Both launches used external CPU affinity 76.

The replay passed 296 cases and rejected 81 explicit faults. Lean
approved 272 sites and retained 127 runtime checks. The ten generated
entries each matched one million Rust results. All 34 altered answers
and all 34 bypasses were detected. The two stock observations passed.

## Fifth compiler update

The nine paired samples in oracle/paired-91ed8193.csv give medians
of 3.629 ms for Rust and 4.740 ms for K. The placement checksum
matches the fourth update and both sides still allocate zero bytes.

The full Linux run passed on 91ed8193. Lean approved 273 sites and
retained 126 runtime checks. All six unchanged schema cases passed
on CPU 76 in 800.04 seconds. The command list, test counts, ten
million generated comparisons and both sets of 34 runtime witnesses
matched the fourth update.

## Typed transaction and cursor state

The unchanged check on 335a4d45 passed 296 cases per native arm,
81 explicit mutations and all six schema cases in 734.00 seconds.
The paired placement medians in oracle/paired-335a4d45.csv were
2.273 ms for Rust and 3.242 ms for K. Both allocated zero bytes.

On 3214567e the ABI exposes SqHandle, SqCursor, SqEdit and SqCommit
from transactions.lsrk. No second production K file names those records.
The joined test code uses the same declarations as the generated Rust
bindings. The open result must have 16 words before sq_attached runs.
K records a durability change only after a successful PRAGMA. It latches
an uncertain batch outcome after rollback, keeps the prior setting on
failure and resets the lookup index after validation. The adapter hands
back the original Refusal when K requests it. It holds a single path
while following parent sync requests and no longer caches SQL strings.

The reserve probe borrows lengths from at most the first 33 final entries
of a stock Batch. Its four MiB construction limit bounds both u32 lengths.
K widens them before addition. The million-case comparison calls the
original small_edit on the same batch, including overwrites, deletes,
and values around the entry and byte limits. The new vectors check the
exact stage, path and failure bytes. The publication test runs on both
the stock and integrated stores. It catches a shortened successful
message even with no lease to release during unwinding.

The unchanged K files retain their seed 5 sample and pin. The two
40-edit samples on 3214567e used seed 7. Both unchanged baselines passed
and all 80 edits failed. The per-file pins and the old transaction
sample are recorded in oracle/kmutate-pins.tsv. Of the 240 current
edits, 239 were rejected and one was equivalent. Its explanation is
in mutation-survivors.tsv.

### Native module root

The 17 lines of store/sqlite/src/lib.rs contain the crate attributes,
target check, module declaration and exports of the two Rust host types.
There is no store operation to move. The native64 build verifies the K
library but cannot publish those Rust names. On both compiler updates
the one-line pub use probe still failed at the first token. The whole
module root is retained in the integration workspace.

Lean now approves 326 of 453 sites on native64. One additional residual
is the addition of the two u32 lengths after widening to u64 in sq_credit.
The verifier reports that the cast is not directly linearized. The
runtime check stays enabled. The nine placement pairs in
oracle/paired-3214567e.csv give medians of 4.101 ms for Rust and 5.306 ms
for K, with zero allocated bytes. The placement operation is unchanged.
The benchmark excludes the new transaction and message operations.

The full Linux run passed 341 cases per native arm and rejected 90
explicit changes. All 11 million generated comparisons matched. Each
of the 37 direct entries had a witness for a bypass and a changed
successful result. The three stock observations passed. The unmodified
release and debug suites passed 56 and 62 tests respectively plus
one and two separately run ignored cases. The six serial schema cases,
including all timing assertions, passed in 949.23 seconds on CPU 76.
The dependent checks and extra schedules retained their earlier counts.

## Second independent audit

The reviewer reran aa4e82d684 on macOS arm64. Its filesystem would
not create an invalid UTF-8 name. The new private test runs on both
unmodified Rust and the adapter. Both Linux debug runs printed
raw_names=outer,inner,valid, including the control rename. Both invalid
names also have K replay cases. A fallback marker request no longer
indexes a Rust array. K supplies the requested path component.

All six production files were swept on 3214567e with two jobs, 40
edits each. The unchanged and filtered baselines passed. The fast
replay rejected 239. The only survivor changed op>12 to op>=12 in
sq_create after op==12 already returned. Both programs return the
same result. The full replay also accepts it. The explanation is in
mutation-survivors.tsv. No timeout occurred. The previous ledgers lack
the new input hashes and are retained as history only.

Two Linux runs on CPU 76 failed warm_mixed_value_time at timing.rs:369.
The first permuted gather ratio was 1.121 against 1.10. The isolated
case on the same binary passed at 0.956. The second complete run passed
the permuted comparison at 0.993 and failed the sequential one at
1.257. The other five schema cases passed on both runs. The stock
Rust timing case on CPU 25 passed both comparisons at 1.006 and 0.912.
See the lane report for the outputs and workload details.

The third full run used CPU 25 and the scratch filesystem for the
temporary databases. The three archives had identical file manifests.
All six unchanged schema cases passed in 1,342.74 seconds. The variation
above still prevents a stable timing claim. The check passed 343 cases
per native arm and rejected 94 explicit mutations. Lean approved 332
sites and kept 127 checks. The four stock observations passed, including
the real raw names. Eleven million generated comparisons matched.
All 37 bypasses and 37 changed answers were detected. The unmodified
ordinary, ignored and dependent suites reproduced their earlier counts.

The new nine paired samples in oracle/paired-audit2.csv give median
placement times of 4.363 ms for Rust and 5.616 ms for K. Both allocated
zero bytes. The earlier checksum matched. This benchmark excludes
filesystem and SQL calls.
