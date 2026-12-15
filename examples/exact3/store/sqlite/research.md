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
The final full check passed all six schema cases in 778.99 seconds.
