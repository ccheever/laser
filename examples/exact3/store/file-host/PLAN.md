# File host join plan

Exact3 fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f. The lead owns core,
the root files, dependency snapshots, aggregate oracle and integration.
[types.lsrk](types.lsrk) is frozen in 2790c8c3, SHA-256
`84cc1c65c854245b5113f47704d5185ccc8d92ea28ad20feef9155393274f43a`.
The original interchange records and their integer tags remain frozen.
Since compiler update 6 the lead publishes additional owners in [shared](shared).
Each new type has one defining module. Use a new record name to change
a published layout. See [EXPORTS.md](EXPORTS.md) for stable imports and
[LEAD-NOTES.md](LEAD-NOTES.md) for the affected groups. Dependencies
keep their original declarations. Private invariants belong to checked
constructors in the implementing module.

Each group in [GROUPS.tsv](GROUPS.tsv) has one writer. Work under the
group directory only, including
its oracle, adapter fragments, check script, research and coverage rows by
Rust path. Use `fh_` for functions, `fh_identity_` etc. for internal helpers,
`FH_` for constants and `test_fh_` for tests. Report missing contracts and
stand-ins to the lead. Test modules stay Rust, including the four r4 files
classified as src in the inventory. Keep the original kind column. A
fixture with no test functions still needs its calling cases exercised.

## Composition

On 2f0700f0, all 36 records and 273 fields passed native import tests
on three arms. All 36 also cross a function boundary as arguments and
results on the three arms and wasm32. Keep types.lsrk separate and
unchanged beside each staged root. Use
`from "types.lsrk" import FhRequest, FhService` with the needed names.
A contract-free public function can take read-only, plain integer
records and return a record in a sibling module. Use imports for these
interfaces in group checks. Stage the same files together for an
explicit wasm32 target. The system library itself targets Unix.

Mutable record arguments, arena parameters and shared private helpers
still require a common implementation module. Stage their providers
first, import the required shared declarations once at its head and
use a single root for native ABI generation. Keep join.txt complete
for the crate-wide link even for functions tested separately. Use unchanged
vendor/api, files, faults, reader, sqlite and web modules as needed.
Join the private/nested types of each dependency once before its functions.
At 57ddbe47c the API provider is vendor/api/store.lsrk, including all
Sapi records. Use the SAPI_ constants and sapi_ functions.
For native file actions use vendor/files/shared/io.lsrk, vendor/files/types.lsrk,
vendor/files/utf8.lsrk and vendor/files/files.lsrk in that order. The
records are SflRequest, SflReply and SflAction. The function prefix is
sfl_. Core uses constants from API and web. It joins the unchanged
vendor/faults/types.lsrk and vendor/faults/disk.lsrk for the numbered
file model. Other consumers can list those same paths in their joins.
For web use its PLAN order, with the same api and files providers.
At f871cbfb9 the web tree has A through J and K's policy file. D adds the
index and E includes tree and edit operations. The sqlite snapshot
adds open, queries and transactions. Its repro directory contains
a compiler example, outside the production join. The
browser_debt path in lib.rs reaches store/web-host outside this inventory.
Only wh_rate is available in vendor/web-host/rate.lsrk. Separate test programs may use stand-ins for
missing callees. Exclude those from integrated evidence.

### Group delivery

Use the directory name exactly as listed. The lead combined the completed
pacing slice with names and faults in core. Log and segments have separate
writers. Segments also takes the cut and image cases. The clean store test
moves to store. Every test file retains its Rust implementation.

A group supplies an executable check.sh, coverage.csv and NOTES.md in
its directory. Put requests for shared declarations under `## For the lead`.
Read [LEAD-NOTES.md](LEAD-NOTES.md) after each merge. The lead publishes
the aggregate results. Each group including core publishes only its assigned
paths in its own coverage.csv. The
lead keeps the other assignments in pending.csv and retires the
corresponding untouched rows when a group's own ledger lands.
The combined check validates the union against the 110 assignments.
Maintain join.txt with one group-relative production
K path per line in dependency order. List no oracle, test, vendor or
stand-in files. For an external production prerequisite list the unchanged
root-relative vendor path beginning with vendor/. The combined join puts
all vendor sources ahead of the group bodies, retaining first-use order
within the providers and the planned order within the groups. This lets
a later group activate a full provider of constants used by core.
Components share a single
types.lsrk. Declare imports of the shared records on one line, or leave
them to the joined root. Names of private helpers must be unique per group.
Use the directory names as prefixes. Use the frozen field loans to start
even where a provider still needs implementation. Use private fixtures
to test against specific completions in isolation.

## Owners and lifetime

* Directory owns immutable options, part configuration, family starts,
  partition identity, draw stream and observation settings. A pending open
  holds the lease, marked ancestors, selector candidate and provisional
  files. It transfers the lease only on accepted open. Unwind only its own
  names on refusal. Destroy rechecks identity and exclusion before removal.
* Handle owns a web native store, disk reference, browser debt, FhService,
  slice count and peak. Commit measures deduplicated entries. A refusal
  records the waiting class. Withdraw clears that class. Only a settled
  native answer accrues service charge. A maintenance call pays once,
  including continuation and idle rules. Close settles, then drops the
  store and disk. The last disk reference releases the lease.
* Disk owns one of Legacy or Volume. Legacy owns ordered file numbers,
  lengths, stopped error and directory obligations. Volume owns selector,
  slots, roots, heads, manifests, layout and maps of file and segment
  numbers. It loans specific fields to the helpers below. Never share a
  mutable arena between independent owners.
* Names owns failure, armed state, temporary creations, fault cursor, draws,
  counts and read trace. Preserve the first error through cleanup. Handles
  owns LRU and in-call pins, revalidates identity on reopen and closes on
  eviction, rejection and teardown. Retire owns removed names and lengths
  until a successful directory sync carries them. Observation transfers
  only the requested snapshot and resets only those counters.
* Log owns the frame group, scanned chain or pending floor, physical,
  allocated, synced and durable ends. Segments own logical bytes, repair
  ranges and staged replacement. Keep the old mapping through sync and
  publication. Heads owns the generation reservation and unresolved class.
  Recovery validates both ends before publishing. Fill owns eligibility,
  room and attempts. Witness owns deadline, debt window and payment.
* The guest owns ledger actions, rows, promised and strict prefixes.
  Probes own their samples and release mappings and descriptors on exit.
  Each private arena rolls back uncommitted suffixes on ordinary refusal.
  After a trap discard unpublished work, mark the charge unknown and
  reopen from disk. Completed operations may already be visible.

## Values and host protocol

Use u32 indices and lengths, u64 byte totals and offsets, low/high u64
identity halves, and 4294967295 for an absent arena index. Range means
start plus count. Preserve raw Unix path bytes, validate UTF-8 at text
boundaries. Integer flags use 0 or 1. Service, descriptor and fill seeds
follow Rust declaration order from zero. A zero extent or filled amount
means absent since records and flush denominators are positive. Disk
formats are 1 and 2. Entry kinds Empty, Run, Log and tails Scanned,
PendingFloor, Ready start at zero. Opened Read and Recovered are 0 and 1.
Status is store/api (0 succeeds, 3 batch bounds, 5 busy). Durability is
0 strict and 1 relaxed. Keep detail, recorded epoch and reason bytes.

Follow delivery and filesystem. Each operation starts with an empty
completion log, private progress and initialized byte loan. Return one
FhIo. Op 0 ends with FhProgress. Op 1 asks for a larger loan of at least
a bytes preserving the prefix, with no log entry. For effects the shim
performs the indexed request once, retaining read bytes at a, length b,
offset at, handle and flags as requested. Append six u64 words (signed
result bits, errno, mode, size, device, inode). Resume the identical
operation with that history, never reissue a recorded effect. K decides
short transfers, retries, refusal, ordering and cleanup. Cancellation
still drains required releases. A cut drops transient state without
cleanup. File-layer commands use vendor SflRequest/SflReply. The core group owns
the effect op table, including callbacks, locks, sync variants, clocks,
draws and allocation. The OS holds kernel objects only.

The implemented publication commands, effect tags, cleanups and flags
are in [core/NOTES.md](core/NOTES.md). Those commands read an initialized
byte loan. Consumers must keep their original input for every resume.
A pending request carries the next completion index. Command-local state
is provisional until a terminal reply. The actual six-word completion
stores a signed result as bits, errno, mode, size, device and inode.
The streaming reader retains a compact frame instead of a history.
Return just the previous effect and that effect's count and errno.
The caller binds each result to its outstanding frame. Never give a
completion from an earlier frame to a newly opened handle.

## Dependency order and offered interfaces

Helpers take read loans unless marked edit. Stateful steps return a pending
FhIo or final FhProgress. Callers can drive fixtures at these boundaries
before integration. The steps below split the Rust impl Volume across
field loans. The disk group implements legacy operations first and its format dispatch
joins after volume. The core group supplies primitive effects independently
of disk lease policy.

| Group | Needs | Contract |
|---|---|---|
| core | - | fh_unit(), fh_native_options(replay), fh_begin(), fh_measure(edit FhRequest, lengths: Slice[u32]), fh_record(bytes, entries), fh_light(bytes, entries), fh_admit(FhRequest, FhBounds, mode), fh_service_default(), fh_service(edit FhService, op, FhRequest, FhCharge, flag) for extent, refusal, commit, slice, jump and queries. fh_names_step(edit FhNames, FhIo, completions, bytes), fh_stage_path(path, edit dst), fh_parent_len(path), fh_control_step(FhIo, completions), fh_metadata_step(edit FhNames, FhIo, completions), fh_read_step(FhIo, completions, bytes), fh_stream_step(cmd, last, value, errno, cancel), fh_write_step(FhIo, completions, bytes), fh_same_path(left, right), fh_made(edit FhNames, op, paths, offsets, edit order), fh_name_account(edit FhCounters, op, start, amount), fh_tally(edit FhCount, op, bytes), fh_fault_step(edit FhFault, call, file, range), fh_fault_model(calls, data, edit reply) |
| identity | core | fh_before_native, fh_before_numbered, fh_prepare_parent, fh_resolve_partition, fh_recover_ancestors on path bytes and edit Names. Return status and verified path |
| disk | core,identity | fh_lease, fh_disk_open, fh_legacy_step, fh_disk_serve, fh_disk_step, fh_disk_close on edit FhDisk and FhLegacy or native dispatch, numbered requests and lease tokens |
| handles | core | fh_handles_begin, fh_descriptor, fh_handles_end, fh_retire, fh_carried on edit FhHandles, FhEntry, descriptor and unlinked arenas, FhRetired |
| log | core,handles | fh_log_load, fh_log_append, fh_log_cover, fh_log_settle on edit FhLog, FhSeg and SwGroup with web frame inputs |
| segments | core,handles,log | fh_segment_step, fh_compact_log on edit FhLog, FhSeg, SwGroup, SwSlot and segment maps |
| recovery | core,handles,log,segments | fh_head_slot, fh_resolve_heads, fh_write_head, fh_sync_head, fh_settle_open, fh_close_logs on edit slot arrays, FhResolution, log and generation state |
| fill | core,handles,log,segments,recovery | fh_fill_admitted, fh_owes_fill, fh_fill, fh_served, fh_idle, fh_witnesses on edit FhFill, FhWitness, log, head and retirement loans |
| volume | core,handles,log,segments,recovery,fill | fh_volume_step, fh_stage_runs, fh_reserve_runs, fh_publish_layout, fh_seal, fh_volume_settle on edit FhVolume, file maps, SwLayout and file requests |
| native | identity,disk,volume | fh_collection_partition, fh_account_collection_partition on text, fh_native_new, fh_native_create, fh_native_active, fh_native_open_next_when, fh_native_open, fh_native_destroy on FhDirectory and path, returning a checked handle or failure |
| store | core,disk,volume,native | fh_directory_open, fh_open_next_when, fh_close, fh_destroy, fh_get, fh_get_many, fh_range, fh_commit_held, fh_jump, fh_withdraw, fh_commit, fh_maintain, fh_space on edit FhHandle plus owned arenas, including observation and callback delivery |
| probes | native,store | fh_ledger_step(edit FhLedger, FhAction, edits), fh_guest_step, fh_store_probe, fh_collection_probe, fh_size over guest input and measurement requests. Isolate platform-only operations |

### Core pacing calling convention

Begin one request per batch. Pass windows of alternating key and value
lengths in bytes. Deletions contribute zero value bytes. A false reply
preserves the whole pre-window request. Admission uses the API durability
tag and returns the API status. Only charge a measured, admitted request.

Start a handle with fh_service_default(). Op 1 sets or clears an extent
according to flag. Op 2 records refusal and op 3 settles a commit using
FhCharge. Op 4 pays a slice with more in flag and read_split in charge.owes.
Those four operations return 1. Op 5 consumes a jump with bulk_waits in
flag and returns success as 1 or refusal as 0. Ops 6–11 read the maximum
extent, need, serving, calls owed, fraction and rewrite_priced in order.
Unused inputs may be zero. A zero flush size represents no flush.

## File assignments

All paths here are relative to store/file-host. GROUPS.tsv uses full
Exact3 paths. Each group can start on the frozen contracts above.
Group readiness describes the start of work, not integrated coverage.

### Group core

3844 Rust lines.

- `src/debt.rs` (src)
- `src/fault.rs` (src)
- `src/native/explore_tests/errors_tests.rs` (test)
- `src/native/explore_tests/medium_tests.rs` (test)
- `src/native/names.rs` (src)
- `src/native/names_tests.rs` (test)
- `src/native/stopped_tests.rs` (test)
- `src/pool.rs` (src)
- `src/service_tests.rs` (test)

### Group identity

3168 Rust lines.

- `src/native/account_tests.rs` (test)
- `src/native/kind.rs` (src)
- `src/native/next_tests.rs` (test)
- `src/native/publication.rs` (src)

### Group disk

1736 Rust lines.

- `src/disk.rs` (src)
- `src/held_tests.rs` (test)
- `src/native/explore_tests/lease_tests.rs` (test)
- `tests/files.rs` (test)
- `tests/process.rs` (test)

### Group handles

4355 Rust lines.

- `src/native/handles.rs` (src)
- `src/native/handles_tests.rs` (test)
- `src/native/joined_tests.rs` (test)
- `src/native/keys_tests.rs` (test)
- `src/native/retire.rs` (src)
- `src/native/retire_tests.rs` (test)
- `tests/descriptors.rs` (test)
- `tests/joined_memory.rs` (test)
- `tests/native/checked.rs` (test)
- `tests/native/read_work.rs` (test)

### Group log

5242 Rust lines.

- `src/native/explore_tests.rs` (test)
- `src/native/explore_tests/format_tests.rs` (test)
- `src/native/explore_tests/masks_tests.rs` (test)
- `src/native/explore_tests/readers_tests.rs` (test)
- `src/native/explore_tests/readers_tests/cells_tests.rs` (test)
- `src/native/explore_tests/readers_tests/hourly_tests.rs` (test)
- `src/native/explore_tests/readers_tests/judge_tests.rs` (test)
- `src/native/explore_tests/readers_tests/window_tests.rs` (test)
- `src/native/first_append_tests.rs` (test)
- `src/native/laws_tests.rs` (test)
- `src/native/log.rs` (src)

### Group segments

4243 Rust lines.

- `src/native/cuts_tests.rs` (test)
- `src/native/explore_tests/images_tests.rs` (test)
- `src/native/explore_tests/images_tests/runs_tests.rs` (test)
- `src/native/explore_tests/images_tests/values_tests.rs` (test)
- `src/native/segments.rs` (src)
- `tests/native/apart.rs` (test)

### Group recovery

5948 Rust lines.

- `src/native/counters_tests.rs` (test)
- `src/native/explore_tests/readers_tests/head_sync_tests.rs` (test)
- `src/native/explore_tests/readers_tests/head_sync_tests/rules_tests.rs` (test)
- `src/native/explore_tests/readers_tests/head_sync_tests/rules_tests/more_tests.rs` (test)
- `src/native/heads.rs` (src)
- `src/native/open.rs` (src)
- `src/native/open_work_tests.rs` (test)
- `src/native/opens_tests.rs` (test)
- `src/native/reopen_histories_tests.rs` (test)
- `tests/native/open_work.rs` (test)

### Group fill

2768 Rust lines.

- `src/native/fill.rs` (src)
- `src/native/fill_tests.rs` (test)
- `src/native/witness.rs` (src)
- `tests/native/fill.rs` (test)
- `tests/native/fill_checks.rs` (test)
- `tests/native/witness.rs` (test)

### Group volume

4854 Rust lines.

- `src/native/fence_tests.rs` (test)
- `src/native/held_tests.rs` (test)
- `src/native/hold_tests.rs` (test)
- `src/native/list_tests.rs` (test)
- `src/native/spares_tests.rs` (test)
- `src/native/volume.rs` (src)
- `tests/native/parts.rs` (test)
- `tests/native/spares.rs` (test)
- `tests/native/threshold.rs` (test)

### Group native

5065 Rust lines.

- `src/native/create_tests.rs` (test)
- `src/native/explore_tests/readers_tests/head_sync_tests/r4_tests.rs` (test)
- `src/native/explore_tests/readers_tests/head_sync_tests/r4_tests/admission_tests.rs` (test)
- `src/native/explore_tests/readers_tests/head_sync_tests/r4_tests/families.rs` (src)
- `src/native/explore_tests/readers_tests/head_sync_tests/r4_tests/frontiers.rs` (src)
- `src/native/explore_tests/readers_tests/head_sync_tests/r4_tests/host_edges.rs` (src)
- `src/native/explore_tests/readers_tests/head_sync_tests/r4_tests/resume_cuts.rs` (src)
- `src/native/mod.rs` (src)
- `tests/native/mod.rs` (test)
- `tests/native_collection.rs` (test)
- `tests/native_conformance.rs` (test)
- `tests/partition/mod.rs` (test)

### Group store

3731 Rust lines.

- `src/lib.rs` (src)
- `src/native/clean_tests.rs` (test)
- `tests/native/clean.rs` (test)
- `tests/native/pace.rs` (test)
- `tests/native/slices.rs` (test)

### Group probes

5498 Rust lines.

- `examples/collection_probe.rs` (example)
- `examples/collection_probe/support.rs` (example)
- `examples/size.rs` (example)
- `examples/store_probe.rs` (example)
- `examples/store_probe/barriers.rs` (example)
- `examples/store_probe/cache.rs` (example)
- `powercut/guest.rs` (src)
- `powercut/ledger.rs` (src)
- `tests/collection_probe.rs` (test)
- `tests/comparison/isolated.rs` (test)
- `tests/comparison/main.rs` (test)
- `tests/comparison/maintenance.rs` (test)
- `tests/comparison/merge_charge.rs` (test)
- `tests/comparison/ratios.rs` (test)
- `tests/comparison/session.rs` (test)
- `tests/comparison/shared.rs` (test)
- `tests/comparison/split.rs` (test)
- `tests/comparison/strict.rs` (test)
- `tests/comparison/values.rs` (test)
- `tests/comparison/vfs.rs` (test)
- `tests/comparison/workload.rs` (test)
- `tests/comparison/write.rs` (test)
- `tests/sqlite_sync.rs` (test)
