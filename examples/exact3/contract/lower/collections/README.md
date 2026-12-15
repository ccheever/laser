# Collection lowering

This group owns the seven rows in [coverage.csv](coverage.csv). The table
is the interface plan. Coverage records which parts have executable evidence.

| Rust interface | K counterpart | State and lifetime |
|---|---|---|
| collection::check_collection_port | cl_check_collection_port | Borrow the first two declarations, return the first refusal with a complete diagnostic. |
| collection::check_reveal, row_list | cl_check_reveal, cl_row_list | Borrow view and literal projections during the call. K tracks row ancestry and matches targets. |
| Lowerer::bind_keep_mounted, check_collection | cl_bind_keep_mounted, cl_check_collection | Borrow types, attributes, expanded children and style resolutions. K selects the property, flow constraint and earliest failing span. |
| origin::FinalizeAccount | ClRequest op 7 and ClCompletion | Entry lends the mutable candidate to the finalizer once. K owns request identity, cancellation and publication. |
| origin::Origin, state, finalize_account | ClCollectionOrigin.state, .finalize_account | One job owns the descriptor and optional pending operation until return. |
| Origin::new, OriginState::new | cl_origin_new | K selects a single declaration. The input generation retains syntax and spans. |
| OriginState | ClOriginState | K owns reads, writes, status allocation, outcomes by authored span, entities, draft shapes, sites and window. Entry releases private storage on rejection. |
| OriginState::serves, set_paging, set_action | cl_origin_serves, cl_origin_set_paging, cl_origin_set_action | Selected descriptor owns the source and current paging and action IDs. |
| OriginState::has_write, list_pitch, set_region | cl_origin_has_write, cl_origin_list_pitch, cl_origin_set_region | Span tables belong to the generation. The descriptor keeps the last matching estimate and region. |
| Lowerer::declare_origin | cl_declare_origin | K walks actions, bounds each path, allocates outcomes once per named write and prepares schema and status rows. |
| Lowerer::origin_subject, origin_status, origin_write | cl_origin_subject, cl_origin_status, cl_origin_write | K orders arguments, slots, marker bytes, local saves, loads and releases. The expression builder owns nested code and the plan owns completed rows. |
| Origin::encode, OriginState::encode | cl_origin_encode | K selects authority, order, served mapping, partition and frame. On success the caller owns the admitted plan and bytes together. |
| work::Work and declaration, schema_fields, bounded_sites, argument_fields, status_slots, status_reads, window, sites, encodes | cl_col_work, nine u64 counters in that order | K charges visits through ordinary failure. A trap discards the job and leaves charges unknown. |

The work helpers `source`, `visits`, `counted`, `admitted` and
`compile_account_work` use cl_col_fixture and cl_col_trial. K requests
the syntax, type, analysis, lowering and Plan operations in order,
checks the site count and decode comparison and chooses retries or
repeated passes. The host keeps Rust objects live and measures elapsed
time. cl_col_filter_visits and cl_col_rescan perform the adverse
traversals. cl_col_descriptor_bound and cl_col_admission_bound decide
the bounds. See [the adapter](oracle/adapter/work.rs) for the requests.

Build in the order of [PLAN.md](../PLAN.md). Join foundation and its
dependencies once before this group's files. Run `./check.sh` with
RUST_TREE set to the Exact3 checkout and the tool and cache variables
from PORTING.md. The performance command is `./check.sh bench`. Its
workload checks the first declaration on a target without a port.
Compare alternating optimized elapsed samples and peak process RSS on
the same input. No production performance threshold is inferred.

## Current boundary

The table describes the target. Today the flat K calls in
[NOTES.md](NOTES.md) borrow checked data for one generation. Each call
writes only to caller-supplied scratch or job state. K selects the
declaration, bounds action paths, indexes the named results, computes
entity flags, derives the argument and local order, writes site and
status bytes, validates source pointers, and selects the envelope frame.
K checks the list axis, layout, keys, reveal, nested bounds, template
shape, insets, point ranges and stability across resolved theme modes.
It chooses matching length entries and alias requests and normalizes
the tagged dimensions supplied by the kernel. K stably sorts field
pointers and chooses the first span for overlap diagnostics.

The hosted adapter still allocates typed Rust storage, projects syntax
and type facts, expands classes, looks up scopes, executes kernel style calls,
formats flow errors and asks the expression and Plan builders to create
typed rows. It also executes the existing account callback. The Plan
dependency admits and serializes the final candidate. K does not yet
publish an entire lower result. The Plan, types and theme producers are
discussed in [research.md](research.md).

## Reproduction

Run `./check.sh` from this group. In the lane, source the environment
first. Elsewhere provide RUST_TREE, LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR
and CARGO_TARGET_DIR. Set K_PIN and EXACT3_PIN when the corresponding
pin file and Git checkout are absent. Keep the Rust toolchain at 1.100.1.
The check uses offline locked Cargo, rustc, Python 3 and Node. It builds
the unmodified reference, compares vectors, verifies and builds K, runs
three-arm parity and seeded mutations, runs the Wasm tests and builds
a scratch Exact3 tree against the generated static ABI. The original
Rust test files stay unchanged. Eight work cases are also run against
the alternate K helpers. Binding tests are counted separately from
the Cargo suites. Each binding in oracle/adapter/entries.txt must
return from K in a positive run. A second run of a selected case
bypasses that binding. The selected test must fail and its trace must
show the skip. The per-binding outcome is in evidence.json, written
after the checks pass. Diagnostics and the build tree stay in the printed directory.

* `./check.sh replay` needs no Rust checkout. It tests committed vectors.
* `./check.sh record` regenerates the JSON lines from the reference.
  Review the diff before accepting new vectors.
* `./check.sh bench` runs the two implementations with alternating order.
* `python3 -B oracle/adapter/audit.py BUILD` replays each assigned test
  separately using the Cargo executables in BUILD's contract-lower.log.
  Compare its output with [the trace table](oracle/reach.tsv). A dash
  means no traced stage. A trace proves that stage ran at least once
  in that test. It does not imply every input reached every stage.

The seeded input check covers reach lengths, GraphQL root names, served
fetches, field pointers and duplicate declarations. The companion
`python3 -B oracle/theme.py BUILD` in the main check compares complete
theme expressions and aliases with the private Rust function. It uses
the build's Cargo JSON, K archive and generated binding. The results
are in [theme-evidence.json](oracle/theme-evidence.json). This also
checks numeric narrowing, including the zero sign after rounding.

To repeat the mutation sample, set CL_LOWER to the absolute path of
the parent group directory, set TMPDIR to writable scratch and set
CL_MODULE to the file stem. For each production file use

```sh
count=4
if [ "$CL_MODULE" = work ]; then count=40; fi
kmutate "$CL_MODULE.lsrk" --root . --max "$count" --timeout 90 \
  --run '. "$LANE_ROOT/lane-env.sh" && ./check.sh probe' \
  --out "$TMPDIR/$CL_MODULE.tsv"
```

Outside the lane omit the environment sourcing inside the command.
The focused probe retains the functions reached by the selected vectors
and private tests. The ordinary parity test includes the whole join.

## Size

The seven production K files total 1,239 physical lines. The adapter,
including its installer, wrapper, work replay and binding audits,
contains 1,790 lines. The remaining oracle programs and check scripts
total 1,905 lines including 558 in the K replay. The reproducers add
71 lines. Counts exclude data, generated bindings and reports.
Only production K counts toward the port. The four Rust integration
files and the original work test module run from the reference tree.
