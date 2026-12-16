# Collections audit response

## F1 — standalone staging

I reproduced the missing `cli` import with the audited collections
tree from 03cc742837 and the lead's oracle from that same revision.
With PYTHONPATH unset, the build stopped at shared.py line 6 with
`ModuleNotFoundError: No module named 'cli'` after checking base.

Commit 4a78960da7 already put the lead's oracle directory first during
staging. The launcher now unsets PYTHONPATH on every invocation, so
an inherited path cannot conceal a missing dependency. The join also
saves and restores the caller's join, cli and parity_report modules.
It loads shared.py and runs the three staging helpers within the same
import scope. Each helper resolves the files in the selected checkout.

I reran `check.sh build` from outside the repository with PYTHONPATH,
CL_LOWER, RUST_TREE, EXACT3_BASE, LANE_ROOT and LANE unset. The build
passed. The ordinary check uses that same staging path.

## Scope of the review

F1 was the sole finding. The auditor confirmed all seven coverage
rows, rejected M1 through M8 and the Rust-answer substitution, and
reported zero differences in 2,000,074 independent comparisons.
There was no mismatching result or accepted mutation to reproduce.
The reviewed snapshot predates the checked file, scope and type work.
The current results and remaining dependencies are in REPORT.md.

## Verification on the fixed checkout

The default check started from a clean Git export of 42a030fc27
with PYTHONPATH, CL_LOWER, LANE_ROOT and LANE unset. A separate staging
test preloaded unrelated cli and parity_report modules and verified
that staging restored both modules, join and the search path.
The Rust-free build and the default run produced identical K source
and native archives. This rerun used Linux x86-64 and Rust 1.100.1.
The scripts also parse with the Python 3.9 grammar. This is not a
second macOS run.

* 458 tests passed on all four backends. All 70 explicit mutations
  and all 81 adapter bypasses failed their required tests.
* The 408 vectors matched and 20,000,014 generated inputs passed.
  All 218 active lower tests and 177 active dependent tests passed.
* The new attribute selector rejected all 18 mutations generated for
  it. Source hashes and sampled lines were checked for the other
  sixteen K files. Their original sample results and pins are retained.
* All 19 shared base files matched 007. The stale-base list has no
  entry for the group. All seven Rust paths remain unique in coverage.

## Prior audit history

The independent review found no discrepancy in the Rust and K results.
It identified one driver failure, stale evidence, five missed mutations
and a scaling problem. The original seven coverage classifications
still apply. The two production rows remain partial.

### F1 — Python 3.9

The reviewer saw `TypeError: zip() takes no keyword arguments` on
Python 3.9.6. In oracle/check.py, suite now checks the length of each
vector against its labels before calling positional zip. A malformed
row raises ValueError with the vector number and operation. This keeps
the strict arity check.

All group Python scripts passed parsing with the Python 3.9 grammar.
The scratch replay driver also generated the suite with a zip function
that accepts only positional arguments and rejected a short reach row.
The complete driver ran on Linux x86-64. Python 3.9 and macOS arm64
were unavailable here.

### F2 — Snapshot and evidence

The group uses the parent vendor/base. There is no group copy to
refresh. At integration 3b5476346 all 19 shared K files match snapshot
006 byte for byte. The driver reports those matches and rejects
unpublished files. A scratch edit to number.lsrk stopped the build
with `unpublished base file number.lsrk`. The current hashes include
both the shared refresh and the new group code.

The check regenerated all 389 reference vectors without drift. It
produced fresh evidence.json and oracle/theme-evidence.json from the
joined source and native source with shared record imports. The native
library builds with both RUST_TREE and EXACT3_BASE unset.

### F3–F6 — Tests for accepted mutations

The full check now seeds all five changes in addition to the earlier
45. The following tests in oracle/limits.lsrk pass on the original
program and fail on the indicated mutation on all three engines.

| Finding | Fault | Test | Observable difference |
|---|---|---|---|
| F3 | M2, reject 127 tokens | test_cl_col_pointer_limit | 127 copies of /a succeed and 128 refuse field one. The generated differential also includes both validly escaped boundaries. |
| F4 | M4, reverse end column order | test_cl_col_end_column | Two otherwise identical spans ending at columns 10 and 20 resolve to ordinals 0 and 1. |
| F4 | M5, skip end column equality | test_cl_col_end_column | A lookup at 9 misses the single entry ending at 10. The case also checks gaps and past-end lookups. |
| F5 | M6, drop the infinity check | test_cl_col_finite_points | The greatest finite f64 returns 22 and positive infinity returns 16. Negative infinity, NaN, negative zero and a positive subnormal are checked separately. |
| F6 | M8, ignore draft field zero | test_cl_col_draft_key | [1, 2] and [3, 2] collide modulo five but produce distinct type IDs 10 and 11. Repeated lookups retain each ID. |

### F7 — Draft and read indexes

cl_col_draft now probes a K hash index over the complete ordered vector.
The arena owns each key once. A hit checks length and every field.
A miss reserves the proposed ID and appends the key. K requests growth
at half occupancy. The caller doubles the bucket storage and K rebuilds
the index on retry. The ordinary path has expected cost proportional to
key length. Collisions can still require probing other occupied buckets.
The new index argument and retry contract are documented in NOTES.md.

cl_col_read_index builds a second K index once per selected declaration.
cl_origin_subject probes it using all four coordinates. The adapter
retains immutable spans and the index for the generation. The original
Rust HashMap and HashSet are used as independent oracles in oracle/index.rs.
One million operations per index check misses, hits, growth, duplicates
and results. K tests cover collisions, wraparound, short arenas, growth
requests, stale offsets, malformed row lengths and short code buffers.

The driver records elapsed nanoseconds for insertion batches in
`draft_insert_ns` and verifies every ID in reverse order afterward.
The measurements are observations on a shared machine. No timing
threshold is used to establish correctness.

### Continued port

For collection.rs, K now reduces ternary point restrictions and chooses
the order of expanded main-axis inset sides. Rust still projects syntax
and type facts, expands classes, calls kernel style and formats errors.
For origin.rs, K owns both indexes and the draft growth decision. Rust
still supplies typed object storage, builds expressions, runs the
account callback and calls Plan admission and encoding. The remaining
eleven integration cases stop in parsing, type checking, earlier
validation or formatting. No additional full-file credit was claimed.

The merge at 3b5476346 includes the ordinary Plan writer. It needs
the typed K tables and arenas from the entry job. The bridge still
looks up the order field in the Rust schema. Account and paged Plan
constructors remain absent. The post-merge Rust-free build reproduced
the native and joined K inputs from the archive byte for byte.

### Final results

The Linux x86-64 archive at 6ea21c86a used compiler 9d7587d8. It passed
the Rust-free native build, 421 tests on all three engines and 421 on Wasm, ten million
generated comparisons, all 50 explicit mutation checks and 56
individual binding bypass tests. The original lower suite passed
205 cases and the dependent suite passed 177. Twelve additional
Work and binding tests passed. Five upstream cases were ignored.

The seed-13 sample in oracle/mutations.tsv covers 40 changes in each
of seven modules. Of 280 samples, 277 were refused and two preserved
the results. The first two rows in mutation-survivors.tsv explain these
changes. The remaining seven document equivalent changes from earlier
runs. The one timeout changed binary search from `lo<hi` to `lo<=hi`.
At convergence the interval no longer shrinks. This run hit the
120-second limit and is counted separately.
Earlier samples motivated checks for empty schemas, exact key storage,
flow vocabulary, collisions, ordering and refusal precedence.

| Distinct draft keys | Insertion time on this host |
|---:|---:|
| 1,000 | 0.079 ms |
| 2,000 | 0.142 ms |
| 16,000 | 1.296 ms |
| 64,000 | 6.918 ms |
