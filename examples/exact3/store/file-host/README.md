# Unix file host in Laser K

Experimental port of exact-store-file-host at fa6a2bcc. See [coverage](coverage.csv)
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
| Handle, Store::opened_durable | FhHandle, opened_durable | Handle owns web store, disk, service, browser debt, options and counters. |
| Handle as Store, get, get_many, range | get, get_many, range | Handle pins the read generation until delivery, releases on stop and settles errors. |
| Handle as Store, commit, maintain, space | commit, maintain, space | Handle orders admission, publication, worker payment and disk accounting. |
| Handle::commit_held, jump, withdraw | commit_held, jump, withdraw | Handle records waiting requests by class, limits bypasses and clears withdrawn work. |
| Handle::take_io, Io | take_io, FhCounters | Disk snapshots and resets counters, handle adds maintenance slices. |
| Handle::record_reads, take_reads, ReadTrace.extents, advice | record_reads, take_reads, FhReadTrace, FhExtent | Names owns ordered reads and advisory batches until transfer. |
| Handle::log_room_held, log_occupancy, owed_slices, charge_reading, held_slice_bound | log_room_held, log_occupancy, owed_slices, charge_reading, held_slice_bound | Read-only snapshots of occupancy, service and peak charge. |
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
| Request::measure, record, light, admit | FhRequest, fh_measure, fh_record, fh_light, fh_admit | Borrow deduplicated batch lengths synchronously. Check record, entries and charged extent before looking for room. |
| Service::default, charge_state, wait_for_extent, extent_wait, committed, refused, sliced, needs_room, serving, jump | FhService, fh_service and accessors | Handle owns one service block. Only a settled reply charges debt. Preserve fractional calls between slices. |

## Running

Source the lane environment and run `./check.sh` here for correctness and
`./check.sh bench` for paired timings. The target crate is Unix-only.
The OS provides file, lease and directory operations. The remaining
unported Rust bodies, including the store engine, still execute in any
partial integration. Scaffolding and vendored code earn no coverage.
