# exact-store-web join plan

The lead owns `types.lsrk`, the crate root, aggregate checks and group A. The lead also takes groups B through K while the other groups are unstaffed.
Shared type freeze at fa6a2bcc (Exact3), SHA-256 of types.lsrk
`2a25f34f586c516441046f5cb5af3e90eeba2fe0f2d9c61fa778fc866ad3ac40`.
Every shared K record and sum in this crate lives there. Dependency types
stay with their unchanged providers. Request new shared layouts from the
lead. Each group has one writer, a directory with its letter, its own
oracle fragments, tests, coverage deltas keyed by Rust path and findings.
The lead joins those rows and commits the consolidated evidence. No
writer edits another group's sources. Rust tests and fixtures stay intact.

## Composition

Join unchanged vendor/api (utf8, bytes, api, batch), vendor/files
(utf8, files), types, then the required groups in the order below,
functions before callers, then the replay. Use sw_ for exported functions,
sw_<group>_ for group-private helpers, Sw for types, SW_ for constants
and test_sw_ for zero-argument tests. No retained slice. Use a single K
owner per live directory or store with explicitly borrowed arenas in
helpers. The following owner names describe bundles of state in that
owner. No reference counting across the ABI. A caller lends byte buffers
and returns host results. K chooses sizes, offsets, work and ordering.

| Owner | Holds and publishes | Refusal, cancellation and release |
|---|---|---|
| Directory | Options, host tokens, leases indexed by raw path, unnamed grant, generation and epoch maxima. Issues one guard per accepted handle. | Drop claim on failed open, rejected admission or close. Keep recorded maxima after last release. Worker grant lifetime belongs to the host. |
| Store | Manifest pair, slot, log, live and frozen rows, runs, request lists, writer fence and sticky refusal. Install a replacement only after its required flushes. | Preserve last published prefix on ordinary failure. Retire a replaced file via finished only after publication. Drop all private builders and lease on close. |
| Codec | Immutable input, synchronous output loan or private arena suffix. Verify integrity before publishing descriptors. | Return status and detail. Ignore unpublished output and discard scratch on refusal. Never retain a loan on yield. |
| Rows and readers | Row owner keeps bytes, ordered handles, replay sort space, longest key and put totals. Cursors borrow a generation and pin blocks through delivery. | Freeze transfers the live generation. Release only after its replacement and readers finish. Stop a visitor immediately, release pins on every exit. |
| Rewrite and quota | Store owns both jobs, their cursors and builders. Quota owns allowance, retired lengths, reservations and pressure. | Spend attempted I/O even on failure. Preserve credit and resume position on yield. Discard failed candidates and release reservations once. Keep retired lengths until confirmed absent. |
| Group and replay | Session owns group copy, barrier, floor debt, witnesses and logical segments. Replay publishes verified segments in log order. | Settle only a successful barrier. Keep debt through refusal. Release candidate segments on invalid chain or cancellation. |
| Native parts | Native store owns listed runs, table roots, list tree, stream spares, identity checks, measured tails and caches. | Evict stale blocks and pages on retirement. Pin a checked identity across a read, hold no host pointer. Release cache and staged files on teardown. |
| Native job | One holder owns plan, cut, merge, value relocation, provisional appends and root candidate. | Reserve all ends before append. Sync before publishing root. Discard private state on refusal, reconcile tails and return spares before retry. |
| Observation | Per-session work counters and job history. Span close charges once. | Take resets only the requested counters. Finish transfers the snapshot and releases recorder storage. |

SwRange is a half-open start/count in one owner arena, SW_NONE an absent
index. Use u32 indices, u64 totals and little-endian low/high SwId words.
Optional log numbers use zero. Check extent by subtraction before slicing.
Use SaResult status and detail at the API boundary, SwProgress across
pauses, SfRequest and SfReply for numbered files, SwRequest for other host
operations. Check completion token before consuming it. Preserve reason
bytes through delivery. Trap discards the candidate with unknown charge.
The host owns path handles, actual I/O, locks, timestamps and callbacks.
Tests use explicit inputs for these completions. No Rust policy callbacks.

## Dependency order and interfaces

A group can start on the frozen input values before its providers land.
Names below are K contracts. A suffix in braces denotes separate calls.
Use edit for the named writer's state, read-only loans otherwise.

| Group | Needs | K contract offered to consumers |
|---|---|---|
| A codec (lead) | vendors | sw_crc32 and sw_checksum over byte slices, sw_header_version, sw_change_header, sw_read_slot and sw_read_slots_by over unit bytes, sw_manifest_files, sw_validate_options. Return status and decoded fields, no host work. |
| B rows | A | sw_rows_{apply,order,get,seek,next} on edit SwRows, byte and handle arenas. SwEdit offsets refer to that generation. |
| C journal | A B | sw_manifest_{latest,write} on two slots and SwFile rows, sw_log_{head,validate,append,repair} on edit SwLog and SwRows. Return next SfRequest or final status. |
| D index | A B | sw_run_{open,seek,next,point}, sw_build_{start,row,finish} using SwFile, SwRun, SwCursor and SwEntry, edit builder and cache arenas. |
| E parts | A | sw_family, sw_plan_{new,next,suspend,restore}, sw_cut_{row,moved,finish,take}, sw_table_{lookup,rewrite,parts,pages} on SwPart and key arenas. Emit SwStep, SwOut and SwRef, request page bytes explicitly. |
| F frames | A C | sw_group_{append,host,barrier,settled,floor,reservation}, sw_replay_by on SwGroup or SwIds and bytes. Return SwReplay with segment and record ranges. |
| G policy | B C D | sw_reserve, sw_space, sw_upcoming, sw_maintenance_step on edit SwQuota, SwRewrite and store loans, yielding SwSlice and SwProgress. |
| H directory | A B C D G | sw_open_begin, sw_open_finish, sw_close, sw_destroy, sw_get, sw_get_many, sw_range, sw_commit, sw_maintain on directory and store. Own the request loop and invoke observation via supplied clock events. |
| I native reads | A D E | sw_blocks_{get,put}, sw_list_{read,rebuild}, sw_values_{decode,gather}, sw_native_{lookup,scan} on checked part windows, SwPointer and SwTree, yielding read and advice requests. |
| J native jobs | E G I | sw_walk, sw_encode, sw_stage, sw_clean, sw_relocate, sw_hold and sw_publish on edit SwHolder, stream and candidate arenas. Yield one SwProgress per slice. |
| K native store | F H I J | sw_native_{new,commit,maintain,space}, sw_opening on SwLayout and SwConfig. Own run file request dispatch and install only a published layout. |

## File assignments

Every path below is relative to store/web. The build row is a Rust module
compiled into the library. It needs a real builder port.

### Group A

- `src/format.rs` (src)
- `src/format/native.rs` (src)
- `src/native/crc_tests.rs` (test)
- `src/native/heads_tests.rs` (test)
- `src/native/mod.rs` (src)
- `tests/native_parts/layout.rs` (test)

### Group B

- `src/rows.rs` (src)
- `tests/checks/replay_law.rs` (test)
- `tests/checks/rows.rs` (test)

### Group C

- `src/log.rs` (src)
- `src/manifest.rs` (src)
- `tests/checks/explorer.rs` (test)
- `tests/checks/headers.rs` (test)
- `tests/checks/open_law.rs` (test)
- `tests/checks/reserved.rs` (test)
- `tests/checks/upgrade.rs` (test)
- `tests/checks/upgrade_fixture.rs` (test)

### Group D

- `src/run.rs` (src)
- `src/run/build.rs` (build)
- `src/run/levels.rs` (src)
- `src/run/points.rs` (src)
- `tests/checks/ahead.rs` (test)
- `tests/checks/entries.rs` (test)
- `tests/checks/levels.rs` (test)
- `tests/checks/pointer_hits.rs` (test)
- `tests/checks/read_buffers.rs` (test)
- `tests/checks/read_checksum.rs` (test)
- `tests/checks/run.rs` (test)
- `tests/checks/run_law.rs` (test)
- `tests/checks/tree_law.rs` (test)

### Group E

- `src/native/parts/cut.rs` (src)
- `src/native/parts/mod.rs` (src)
- `src/native/parts/plan.rs` (src)
- `src/native/parts/table.rs` (src)
- `tests/native_parts/fills.rs` (test)
- `tests/native_parts/jobs.rs` (test)
- `tests/native_parts/mod.rs` (test)
- `tests/native_parts/model.rs` (test)
- `tests/native_parts/tables.rs` (test)

### Group F

- `src/native/group.rs` (src)
- `src/native/group_tests.rs` (test)

### Group G

- `src/maintenance.rs` (src)
- `src/space.rs` (src)
- `tests/checks/asks.rs` (test)
- `tests/checks/churn.rs` (test)
- `tests/checks/cycle.rs` (test)
- `tests/checks/emptied.rs` (test)
- `tests/checks/emptied/long_reservation.rs` (test)
- `tests/checks/full.rs` (test)
- `tests/checks/full_schedule.rs` (test)
- `tests/checks/jobs.rs` (test)
- `tests/checks/jobs/cuts.rs` (test)
- `tests/checks/jobs/long_keys.rs` (test)
- `tests/checks/jobs/policy_cuts.rs` (test)
- `tests/checks/jobs/spared.rs` (test)
- `tests/checks/maintenance.rs` (test)
- `tests/checks/owed.rs` (test)
- `tests/checks/owed/drop.rs` (test)
- `tests/checks/owed/harness.rs` (test)
- `tests/checks/owed/harness/drain.rs` (test)
- `tests/checks/owed/queue.rs` (test)
- `tests/checks/room.rs` (test)
- `tests/checks/six.rs` (test)

### Group H

- `src/lib.rs` (src)
- `src/observe.rs` (src)
- `src/observe/write.rs` (src)
- `src/reads.rs` (src)
- `tests/allocations.rs` (test)
- `tests/checks/conformance.rs` (test)
- `tests/checks/crash_schedules.rs` (test)
- `tests/checks/law.rs` (test)
- `tests/checks/mod.rs` (test)
- `tests/checks/next.rs` (test)
- `tests/checks/read_merge.rs` (test)
- `tests/checks/reads.rs` (test)
- `tests/measure/mod.rs` (test)

### Group I

- `src/native/runs/blocks.rs` (src)
- `src/native/runs/list.rs` (src)
- `src/native/runs/read.rs` (src)
- `src/native/runs/read/chain.rs` (src)
- `src/native/runs/values.rs` (src)
- `tests/native_parts/advice.rs` (test)
- `tests/native_parts/blocks.rs` (test)
- `tests/native_parts/cache.rs` (test)

### Group J

- `src/native/runs/budget.rs` (src)
- `src/native/runs/clean.rs` (src)
- `src/native/runs/hold.rs` (src)
- `src/native/runs/relocate.rs` (src)
- `src/native/runs/slice.rs` (src)
- `src/native/runs/spare.rs` (src)
- `src/native/runs/walk.rs` (src)
- `src/native/runs/write.rs` (src)

### Group K

- `src/native/runs/mod.rs` (src)
- `src/native/runs/policy.rs` (src)
- `tests/checks/parts.rs` (test)
- `tests/checks/parts/burst.rs` (test)
- `tests/checks/parts/density.rs` (test)
