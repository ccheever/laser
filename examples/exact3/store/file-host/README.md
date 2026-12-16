# Unix file host in Laser K

Experimental port of exact-store-file-host at fa6a2bcc. See the group tables under [the inventory](GROUPS.tsv)
for implemented scope and [the join plan](PLAN.md) for file assignments,
record tags, failure handling and lifetime rules. The interface below
includes planned entries. The production implementation remains Rust.

## Public interface

The K column uses the `fh_` function prefix. Record names are literal.
Rust's public fields map by name to [types.lsrk](types.lsrk), with vectors
represented by arena references. Rust derives for copying, equality,
formatting and defaults project those same values. A snapshot transfers
to the caller. An open handle retains exclusive ownership until close.

| Rust item | K counterpart | Owner and publication |
|---|---|---|
| Directory, Default, with_options | FhDirectory, directory_default, directory_with_options | Numbered directory owns options and run configuration. |
| Directory as StoreDirectory, Handle, open, open_next, open_next_when | FhHandle, directory_open, open_next, open_next_when | Provisional disk holds the lease while admission inspects the old epoch. Transfer only after acceptance. |
| Directory::close, destroy | close, destroy | Settle writes, release the lease and remove only identified files under exclusion. |
| NativeDirectory, new, with_options | FhDirectory, native_new, native_with_options | Native directory owns partition halves, defaults and explicit overrides. |
| collection_partition, account_collection_partition, NativeDirectory::account_collection_partition | collection_partition, account_collection_partition | K checks borrowed UTF-8 and returns both halves of the partition hash. |
| NativeDirectory::with_families, with_seed, with_slot, with_blocks, with_seal, with_parts, with_calls | native_with_families, native_with_seed, native_with_slot, native_with_blocks, native_with_seal, native_with_parts, native_with_calls | Directory owns family bytes and SwConfig, copied into each store. |
| NativeDirectory::with_descriptors, with_descriptor_seed, with_draws, with_exhaustion | native_with_descriptors, native_with_descriptor_seed, native_with_draws, native_with_exhaustion | Directory sets the descriptor limit, injection counters and draw source. |
| NativeDirectory::prepare_parent, active, create | prepare_parent, native_active, native_create | Directory owns ancestor publication, verified selector and staged incarnation. |
| NativeDirectory as StoreDirectory, Handle, open, open_next, open_next_when, close, destroy | FhHandle, native_open, native_open_next, native_open_next_when, close, native_destroy | A checked lease protects assignment, recovery and invalidation. Rejected admission drops its provisional state. |
| NativeDirectory::take_work, names::Work.by, names::Count | take_work, FhWork, FhCount | Observation owner snapshots and resets eight categories for the calling thread. |
| NativeDirectory::record_file_operations, take_file_operations | record_file_operations, take_file_operations | Directory trace owns ordered native operation payloads until taken. |
| Handle, Store::opened_durable | FhHandle, opened_durable | Handle owns web store, disk, service, options, counters and the backing words of the K debt ledger. |
| Handle as Store, get, get_many, range | get, get_many, range | Handle pins the read generation until delivery, releases on stop and settles errors. |
| Handle as Store, commit, maintain, space | commit, maintain, space | Handle orders admission, publication, worker payment and disk accounting. |
| Handle::commit_held, jump, withdraw | commit_held, jump, withdraw | Handle records waiting requests by class, limits bypasses and clears withdrawn work. |
| Handle::take_io, Io | take_io, FhCounters | Disk snapshots and resets counters, handle adds maintenance slices. |
| Handle::record_reads, take_reads, ReadTrace.extents, advice | record_reads, take_reads, FhReadTrace, FhExtent | Names owns ordered reads and advisory batches until transfer. |
| Handle::log_room_held, log_occupancy, owed_slices, charge_reading, held_slice_bound | log_room_held, log_occupancy, owed_slices, charge_reading, fh_browser_charge | Read-only snapshots of occupancy, service and peak charge. |
| Handle::layout_counts, run_space, service_work, space_binds, value_files, part_files, staged_spares, layout_tables, pace | layout_counts, run_space, service_work, space_binds, value_files, part_files, staged_spares, layout_tables, pace | Handle projects web run state, layout and SwPace. Caller owns returned lists. |
| Handle::witnesses, Witnesses, Retired | witnesses, FhWitnesses, FhRetired | Volume projects ends, four causes, uncarried names, fill bytes and work. An absent frozen_end uses an absent frozen_file. |
| Handle::seed_service, ServiceSeed | seed_service, FhService.seed and FhWitness.seed | Explicit test or observe seed in declaration order. The caller supplies zero in production. |
| Handle::seed_fill, FillSeed | seed_fill, FhFill.seed | None, Off, CommonRoom, InCommit, OverAppended, Refill map to 0 through 5. |
| DescriptorSeed | FhHandles.seed | None, NoEviction, TrustsNames, NoCreateRetry map to 0 through 3. |

ServiceSeed values in order are None, DebtGate, NoNeed, UnlimitedJumps,
OnePerCommit, PreviousCharge, FlushOnly, UncappedRewrite, EightCalls,
NoCharge, NoSpaceBound, FloorAtIdleOnly, DeadlineInSlices, FloorEverySlice,
UnlinkSynced, FifthUnlinked, IdleKeepsUnlinked and EagerLogFreeze.
The powercut and probe binaries expose no library items.

## Pacing interface

| Private Rust item | K counterpart | Owner |
|---|---|---|
| pool::UNIT, debt constants, native_options | fh_unit, FH_ constants, fh_native_options | Web tear unit and API batch limits feed K policy. Only replay_bytes changes. |
| Request::measure, record, light, admit | FhRequest, fh_begin, fh_measure, fh_record, fh_light, fh_admit | Borrow deduplicated batch lengths synchronously. Check record, entries and charged extent before looking for room. |
| Service::default, charge_state, wait_for_extent, extent_wait, committed, refused, sliced, needs_room, serving, jump | FhService, fh_service_default, fh_service ops 1–11 | Handle owns one service block. Only a settled reply charges debt. Preserve fractional calls between slices. |

## Implemented scope

The core pacing slice owns request measurement, admission, the tear unit and worker
service in K. It uses the API and web constants from the vendored sources.
The Rust adapter passes key and value lengths in windows, translates
status codes and projects K state onto fields that callers still access.
Only Rust constants come from a build-time query. All methods and the
service initializer call K at run time. These operations require no heap
or host effect. The crate targets Unix.

K now selects numbered fault positions and refusals, computes the
torn prefix, classifies names and accounts for observed work. It advances
seeded identity words, latches the first failure and issues the ordered
publication requests in [core/NOTES.md](core/NOTES.md). K also derives
the staging name and parent directory from raw Unix paths. K handles
interrupted, short and zero-length positioned writes. It decides when
optional work may start,
which created names remain after a rename or unlink, and how many bytes
and operations to charge even on failure.

K issues open, read and close requests for whole metadata files and
16-byte kernel identities. It owns loan growth, the cursor, retries and
the EOF decision. The host retains the descriptor and initialized byte
buffer. The native reader uses a u64 offset and passes only the last
effect back to K. The bounded history interface for small byte loans
remains available. It reports status 8 if a full u32 loan cannot
accommodate an EOF probe.

K requests the name observer before metadata lookup or an observed
read. It separates missing files from failed callbacks and latches the
first read failure. Rust retains metadata objects and error text.

K sequences exclusive file creation, resizing, file barriers, directory
creation, removal and directory sync. The test medium and observer
supply individual results in the same order as the original operations.
The kernel holds open descriptors. K decides when creation transfers
one and when an error or cancellation requires a close.

For numbered faults K rebuilds the file images from a history of calls
and computes the last reply. The adapter compares every callback with
an independent Rust model and returns K's answer. Rust owns the trace
vectors, test schedules, temporary paths, host calls, error text and the
surrounding store and disk. The native names and fault files are partial.

## Group boundaries

The public interface above is the ownership plan. The following
table lists decisions actually reached through the group adapters.
The Rust crate still owns the store, persistent maps, descriptors,
visitor and admission callbacks, and platform effects. Use the
linked tables for the boundary of each file.

| Group | K ownership |
|---|---|
| [Core](core/coverage.csv) | Request measurement, admission, worker charges, individual file effects and fault replay |
| [Identity](identity/coverage.csv) | Header slot reads and filtering, staged directory iteration and failures, marker checks, ancestor publication and rollback |
| [Disk](disk/coverage.csv) | Numbered directory parser, lock order and accounting |
| [Handles](handles/coverage.csv) | Reopen identity, eviction, gathered reads and retirement |
| [Log](log/coverage.csv) | Header fields, physical growth, repair cutoff and close barriers |
| [Segments](segments/coverage.csv) | Extents, frame coverage, replacement and sync decisions |
| [Recovery](recovery/coverage.csv) | Head slots, write and barrier order, resolution retry, certified ends and reopen choices |
| [Fill](fill/coverage.csv) | Written-room bounds, witness windows and deadlines |
| [Volume](volume/coverage.csv) | Slot read size, layout refusal, epoch selection, log and run names, reservations, admission and failure precedence |
| [Native](native/coverage.csv) | fh_partition_segment for collection_partition and account_collection_partition, missing and reserved partition names, stage and resume checks |
| [Store](store/coverage.csv) | fh_debt_held and fh_bulk_held for commit_held, replay room, post-slice fill and idle control, web-host debt transitions, batch share and held slice bound |
| [Probes](probes/coverage.csv) | Power-cut edit parsing, ordered recovery findings and reader verdicts |

## Code size

`python3 -B checks/summary.py` counts source lines, including comments
and blank lines. Python adapter files include embedded Rust fragments.
The counts exclude fixtures, manifests, generated bindings and vendors.

| Source | Lines |
|---|---:|
| K implementation | 3,413 |
| K oracle | 906 |
| K tests | 1,325 |
| Python adapter | 846 |
| Python oracle and checks | 2,972 |
| Rust adapter | 1,584 |
| Rust oracle and checks | 2,438 |
| Shared declarations | 349 |
| Shell and Node | 112 |

## Joined check

[GROUPS.tsv](GROUPS.tsv) gives the launch order. Core includes the
former A and B groups. Every Rust file has one row in one group's
coverage.csv. The header-only pending.csv has no assignments left.
The root check validates the inventory, compiles argument and return
probes for the frozen records, then verifies and builds one production
library. It runs the group checks in dependency order and records
each evidence hash separately. See [LEAD-NOTES.md](LEAD-NOTES.md).

### Additional groups

Run the executable in each group to verify it independently. The
shared runner in oracle/group.py builds the group's own K with the
private helpers listed in oracle/imports.txt where present. Each
oracle/adapter/cases.py records the replacements in scratch and
specifies the corresponding isolated Rust observations. Only the
replaced decisions are claimed. Every other body remains Rust for
that group's run. No serde adapter is involved.

The bridge checks a thread-local marker written after the generated
binding calls K. One control omits each binding in turn and
requires the matching assertion. Another inverts the result of each
scalar call after a successful K dispatch. The normal Rust comparison
must report a mismatch for that binding. The full integration captures
the first invocation per entry on each test thread. The checker reruns
distinct captured inputs against the pinned Rust fragments before
replaying them on all three arms. Counts can vary with test scheduling
and the host. No count of integrated cases proves full-file replay on
its own. See the individual coverage notes.

The default root check runs the groups in ledger order. Set
`FH_JOBS=4` for up to four independent group runs using separate
scratch targets. Two file locks limit concurrent mutation runs to
two. The root collects evidence in ledger order and checks all group
traces beyond core. Each group still runs its own Rust suites.

The targeted K mutations use only the positive fixed vectors. The
runner checks the compiler and checker digests, host, joined source,
generated tests, mutation tables, stored vectors, scripts, imports,
vendored K and result digest before accepting a previous sweep.
`FH_FORCE_MUTATIONS=1 ./check.sh` repeats these edits even on identical
inputs. `python3 -B checks/mutation_inputs.py` regenerates the source
and tests and verifies the saved results without running Rust.

The store adapter also sends batch lengths and a 14-word ledger
to the web-host K provider. The differential checks every edited word
and query after each transition. It omits and separately corrupts each
of four bindings. `python3 -B checks/ledger_sweeps.py record` runs
the independent store sweep with kmutate. The root check verifies the
recorded inputs and edits on that compiler. Other compiler builds omit
that historical result and run their own targeted checks.

For successive lead joins, `FH_RESUME=1 ./check.sh` checks the
inventory, imports, Lean and native join again and reuses only locally
validated group runs with unchanged program, harness, reference,
compilers and evidence. It records every group reuse under
joined.reused. Per-module proof reuse requires the same source,
imported graph, tools and proof driver. A clean target has no stamps.

For the separate independent mutation sweep, substitute the group
and file in this command.

```sh
kmutate identity/ancestor.lsrk --root . --max 40 --jobs 2 \
  --fast 'python3 -B checks/sample.py identity' \
  --run 'python3 -B oracle/group.py identity mutant'
```

## Running

In this lane source the lane environment and run these commands here.
In another checkout set LASER and LASER_LEAN_CHECK to the pinned tools,
LASER_CACHE_DIR and CARGO_TARGET_DIR to writable scratch directories and
RUST_TREE to the pinned Exact3 root. LASER_PIN can supply the compiler
revision when the coordinator’s compiler-pin file is unavailable. The
driver records the binary digest and checks rustc against rust-toolchain.toml.
Cargo needs the registry packages in oracle/Cargo.lock cached
under CARGO_HOME. The driver uses Python 3, rustc, Cargo and a native
toolchain. On macOS it also uses xcrun for the system linker.

* `./check.sh build` stages the imports in [EXPORTS.md](EXPORTS.md),
  verifies the production modules and builds the native library. It
  tests shared operations on three native and interpreter arms and
  replays all committed group vectors on optimized wasm32 with Node.
  With RUST_TREE set it also compares the retirement adapter against
  the pinned Rust method, including skipped calls and changed answers.
  Without the Rust tree it uses the committed retirement recordings.
  See [LEAD-NOTES.md](LEAD-NOTES.md) for the call sites and
  [NEEDS.md](NEEDS.md) for outstanding provider requests.
* `./check.sh` rebuilds, checks the captured answers, runs all three K
  test builds and the mutations, then runs the unmodified file-host and
  SQLite suites through the adapter. It also runs the normally ignored
  hourly service and error exploration cases. A separate copy tests
  observer errors against the 45 Rust answers in core/oracle/lookup.txt
  and checks 74 file and directory operations against the captured Rust rows.
  A seeded generator compares one million pairs of Unix paths with
  Rust. A separate instrumented test binary checks every required
  adapter entry and suppresses each K call in turn. It requires both
  the observed result and the underlying call in the positive run.
  See [evidence.json](evidence.json). Set FH_RESUME=1 to reuse a
  standalone group result only when both the result digest and the
  fingerprint of its inputs still match. Each run rebuilds the join
  and executes the native and wasm32 shared probes.
* `python3 -B checks/mutate.py shared/name_ops.lsrk` runs an independent
  sweep of the specified implementation against its test graph. Pass
  more source paths to include additional modules. See
  [shared/sweeps.tsv](shared/sweeps.tsv) for the source digests and
  [shared/mutation-survivors.tsv](shared/mutation-survivors.tsv) for
  equivalent changes.
* `./check.sh wasm` runs an additional freestanding replay with
  Node.js and the compiler's unoptimized wasm32 target. It reads
  the committed vectors without a Rust tree and records the exact
  exclusions in [wasm.json](wasm.json). Run
  `python3 -B checks/wasm.py` for the full core, including arena
  histories supported since 9d7587d8. It writes wasm-all.json.
  Neither wasm run supplies integrated Unix host evidence.
* `python3 -B checks/overlay.py` links all group replacements
  to one library. It runs file-host and SQLite, checks every
  additional binding for successful calls, and exercises the
  files and descriptors targets with observe enabled. It writes
  overlay.json and requires a successful held slice bound call in the
  strict fill test. Pass `preflight` to check just the source splices.
* The root and handles checks include `checks/descriptor_limits.py`.
  It runs the original parent with all six child modes and requires
  each child to call K. See [limits.json](handles/limits.json).
  The [extended run](handles/extended.json) also checks the ignored
  gather workload and the checked and read_work tests under observe.
* `python3 -B checks/trace.py log` checks the recovery window across
  the log and volume adapters. The same command with `identity`
  verifies all 56 account and successor tests against identity,
  native and volume. Run these after their standalone group checks.
* `python3 -B checks/trace.py native` joins the six direct R4 cases
  with the volume trace. Run it after both standalone checks and
  before the summary. It records the actual lengths and layout
  results in native/r4.json and binds them to both group reports.
* `python3 -B checks/summary.py` verifies group evidence hashes,
  toolchain consistency, the [publication history](shared/history.tsv),
  [subsequent adoptions](shared/adoptions.tsv), public declarations,
  mutation accounting and omission coverage after the full check.
* `python3 -B checks/entries.py` checks every group replay in one
  version 2 test invocation, requiring all entries in order and every
  case passed. Run it with the original group scratch outputs present.
* `python3 -B checks/regressions.py` replays the twenty additional
  boundary edits, checking the positive baseline and the failing
  assertion for each change. `python3 -B checks/web_io.py` tests the
  web provider's SwIo against file-host read accounting on both targets.
* `./check.sh bench` validates each admission, prints paired release
  samples and records the process high-water marks in
  [benchmark.json](benchmark.json).

Each run uses a disposable store workspace with a projected lockfile.
The source tree stays unchanged. The observer, answer oracle and
integration adapter use separate copies. The core adapter bypasses debt.rs,
pool.rs and selected methods of fault.rs and native/names.rs. See
[research.md](research.md) for limitations and failed trials.


## Additional mutation audit

Run the following once for each local file in core/join.txt from this directory.
The mutation command replays the committed Rust fixtures and boundary
vectors and the private-state checks on all three arms in an isolated copy.

```
kmutate core/fault.lsrk --root . --run 'python3 -B oracle/mutate.py'
```

The default gate also seeds specific changes listed in oracle/mutations.tsv
and core/oracle/mutations.tsv. It checks that each mutated program builds
and fails at least one test.

For the scalar and byte-slice groups, `python3 -B checks/sample.py disk`
also builds the committed cases with Lean for freestanding wasm32 and
runs the exported tests in Node. Use the corresponding group name for
the other groups. This gives kmutate a second replay command. The
ordinary check always uses the native, sanitizer and Pilot arms.

After running a group beyond core, use `python3 -B checks/trace.py identity`
with its name to list matched and unmatched test functions. The trace
checks names, success and dispatch separately. A feature-gated, ignored
or ambiguous name cannot establish full replay with this tool.

The disk trace also checks core/evidence.json for the held-request
threshold case. That test calls Request::light directly and never
constructs a disk. The core omission check records it as the witness
for fh_light. Its three vectors are in oracle/vectors.txt. Both suites
must pass for the held_tests.rs row.
