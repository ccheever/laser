# Stable Apple tool K interfaces

Vendor the definitions byte for byte. Stage the files as siblings when
compiling separate modules. The joined build resolves the same declarations
once. The existing 97 public records and 646 fields in `types.lsrk` remain
frozen. Their names, owners and public Rust equivalents are indexed in
[README.md](README.md) and [PLAN.md](PLAN.md). New layouts get new names.

## Catalogue stores

| Source | Public name | Contract |
| --- | --- | --- |
| types.lsrk | AtStore | Job-local root path handle, u64 byte budget and 0 or 1 disabled flag |
| shared/store_rows.lsrk | AtStoreTicket | u32 slot and u32 root. Slot 4294967295 denotes allocation failure |
| shared/store_rows.lsrk | at_store_row | Construct an enabled store with an interned root and the caller's budget |
| shared/store_rows.lsrk | at_store_find | Look up a root in a borrowed Arena[AtStore]. A miss returns 4294967295 |
| shared/store_rows.lsrk | at_store_insert | Edit the arena. A duplicate returns the original ticket without changing the row |
| shared/store_rows.lsrk | at_store_try_disable | Edit a single store. Only the first disable returns true |
| shared/store_rows.lsrk | at_store_disable_ticket | Check both slot and root before editing a store. Stale and disabled tickets return false |

Root 4294967295 is reserved. Hold a ticket only for the lifetime of its
owning job. Retain the arena and the referenced path handles until its
last publication releases its lock. Distinct jobs may hold different budgets
for the same physical path. The adapter serializes access to a single row,
and releases that guard before running an effect.

The root check runs `shared/store_tests.lsrk` against the separate modules
on native and wasm32. The tests and evidence files are private to the check.

## Recipe arguments

Stage `shared/recipe_rows.lsrk` beside the frozen AtSpan declaration.
The owning job retains the three arenas for the full batch. All indices
are u32 and all lengths count bytes.

| Name | Contract |
| --- | --- |
| AtRecipeRange | start and count address the argument spans of one command |
| at_recipe_append | Append into Arena[AtRecipeRange], Arena[AtSpan] and Arena[u8]. Input cuts include zero and the final byte count. Reject invalid cuts before editing. Discard the batch on allocation failure |
| at_recipe_word | Return the span at a valid local argument index |
| at_recipe_find | Return the following argument index for the first matching pair. Return 4294967295 when no pair matches |

The first-pair search includes arguments after the option separator.
The configuration search remains separate. Cases in oracle/batch_probe.py
compare the bytes, spans and three flag indices against the 40 archived
Rust argument vectors.

## Ordered recipe sets

Stage `shared/recipe_set.lsrk`, `shared/recipe_rows.lsrk` and `types.lsrk`
as siblings. Retain the argument byte arena for the lifetime of both sets.

| Name | Contract |
| --- | --- |
| AtRecipeMember | The AtSpan of a name and the u32 index of its first recipe |
| at_recipe_lower_bound | Return the insertion index in unsigned byte order |
| at_recipe_set_put | Insert a span into an ordered arena. Equal names keep their first recipe |
| at_recipe_sets | Fill empty package and target arenas. Return 0 on success, 1 for a missing package, 2 for a missing target, 3 on allocation failure |

The caller discards both unpublished arenas on any failure. The collector
finishes the entire package pass before checking targets.

## Catalogue inputs

Use `shared/input_rows.lsrk` with the unchanged AtInputs and AtSettings
definitions. at_inputs_new starts with the settings hash, bypass and
wrapper plus the discovery job's collection handles. at_inputs_refuse
preserves the first reason. at_inputs_bypassed tests its presence.
at_inputs_resolved records the computed digest and host directory.
at_inputs_publish appends an early bypass or a resolved row to
Arena[AtInputs]. at_inputs_get returns a valid row by index. Optional
absence uses 4294967295.

## Recipe read callback

Stage `shared/recipe_read.lsrk` with AtRequest and AtCompletion. AtRecipeRead
holds the pending request, policy, outcome, errno and returned byte loan.
at_recipe_read_begin selects the watch or read operation. Pass the exact
generation, sequence, operation and path handle to at_recipe_read_complete.
A false return rejects the completion without editing the request. Outcome
0 is pending, 1 publishes the byte loan, 2 records tracked-source absence,
and 3 propagates failure. The private policy dispatch selects a named K
predicate for required or optional reads.

## File observations

Use `shared/snapshot_rows.lsrk` and the frozen AtSnapshot. AtWatchedInput
contains path and immutable state IDs. at_snapshot_new creates the descriptor,
and at_snapshot_listing attaches a listing. at_snapshot_find returns the
slot for an interned path or 4294967295. at_snapshot_watch keeps the first
observation even when the state ID is 4294967295, meaning absent.
at_snapshot_present filters valid slots. at_snapshot_first_change takes
valid observation slots in caller order and equal-length current state IDs.
It compares interned IDs and returns the first changed path or 4294967295.

## Publication lifetime

Use `shared/publication.lsrk` with the frozen AtCataloguePublication and
AtStore. at_publication_new creates a row with no builder. File slot zero
is valid. Only 4294967295 denotes absence. at_publication_attach refuses a
second loan. at_publication_ready checks the store identity, stripe loan
and disable bit. at_publication_release consumes the loan exactly once.

## Restore callback

`shared/restore.lsrk` exposes AtStoreRestore, at_restore_begin and
at_restore_advance. Begin with the publication readiness bit and a
builder and destination handle. The action selects a locked read (1),
builder (2), transfer (3) or disable (4). Echo the outstanding action
after validating the outer completion. A false return rejects a stale
or malformed reply. Terminal outcomes 1 through 4 denote hit, built,
builder failure and transfer failure respectively.

## Temporary directory cleanup

Use AtBuilding and `shared/building.lsrk`. at_building_new arms a pending
path. at_building_find locates a live guard in Arena[AtBuilding].
at_building_release returns the original path exactly once, then
4294967295. Cleanup ignores its own failure and preserves the primary
result, including after a successful rename.

### File lock

`shared/lock.lsrk` publishes `AtStoreLock(path, file, held)` and `at_lock_new`, `at_lock_opened`, `at_lock_acquired`, `at_lock_take`, `at_lock_find`. The missing file is `u32::MAX`. Opened files stay with the host until K requests close or ownership transfer. Taking the slot twice yields the missing value on the second call.

## World archive product

`shared/world_product.lsrk` supplies `AtWorldSource` with surface, package, directory, asset and shader name and byte handles. Use `at_world_source_new`, `at_world_source_find`, `at_world_source_attach` and `at_world_source_bundles` in ordered arena storage. A negative bundle count requests a larger loan without writes. `AtWorldArchiveProduct` stores the manifest, archive, isolated object, Darwin flag and published handle. Use `at_world_product_new` and `at_world_product_report` with successful stages 17 and 27. The absent handle is u32::MAX.

## World lockfile selection

`shared/world_lock.lsrk` publishes `AtWorldLockChoice` and `at_world_lock_new`, `at_world_lock_find`, `at_world_lock_path`, `at_world_lock_advance` and the three-word `at_world_lock_step` ABI. The app lockfile wins over the game workspace. An existing output is never replaced. A failed copy propagates its original error.

## World staging

`shared/world_stage.lsrk` publishes `AtWorldStaging(directory, manifest, source, action, failure)`, `at_world_stage_new`, `at_world_stage_find`, `at_world_stage_advance`, `at_world_stage_manifest` and `at_world_stage_path`. The path routine accepts raw Unix bytes. Kinds 1 through 7 select the table directory, manifest, source, output lock, app lock, game lock and isolated object. Negative sizes request a larger buffer with no writes.

## Catalogue entry

`shared/entry.lsrk` publishes `AtCatalogueEntry(recipe, archive, key)` and `AtRecipeDirectory(argument, name)`. Append an existing recipe range and two interned handles using `at_entry_append`. Find the first matching archive with `at_entry_find`. `at_entry_directory` returns the local argument index and a name span into the recipe byte arena. The missing argument is u32::MAX. A present argument with a zero-length name has no final file name.

## Recipe execution

`shared/execute.lsrk` exports `AtRecipeExecution(request, status, payload)`, `at_recipe_execute_begin`, `at_recipe_execute_find`, `at_recipe_execute_complete` and `at_recipe_execute_take`. Operation 19 carries the zero-based recipe, worker and u64 job share. Only matching completions consume the request. Taking the result twice yields u32::MAX. The queue remains with the catalogue inputs scheduler.

## Recipe outcomes

`shared/outcome.lsrk` publishes `AtRecipeOutcome(entry, hit, unkeyable)` and `AtCatalogueTotals(entries, hits, private)`. Use `at_outcome_new`, `at_outcome_verify`, `at_outcome_find`, `at_outcome_append`, `at_outcome_totals`, `at_outcome_join` and `at_outcome_ready`. One arena belongs to one worker. An oversized batch leaves totals unchanged.

## Archive command

`shared/archive_command.lsrk` publishes `AtArchiveCommand(recipe, wrapper, key, position, directory, launcher)`, `at_archive_command_new`, `at_archive_command_add`, `at_archive_command_find`, `at_archive_build_directory` and `at_archive_config`. Supply the four catalogue selector words and decoded target argument. Discard partial byte writes on a negative size. The renderer uses the 16-word TOML provider.

## Host artifact records

`shared/host_inputs.lsrk` uses the frozen `AtHostInputs` and publishes `AtHostArtifact(stream, path)`, `at_host_inputs_new`, `at_host_artifact`, `at_host_offer`, `at_host_record`, `at_host_missing`, `at_host_error`, `at_host_inputs_find` and `at_host_inputs_publish`. Feed decoded Cargo fields in order. Streams 1, 2 and 3 distinguish examples, session and development. A path handle of zero is present. u32::MAX is absent.

## Cargo metadata and workspace membership

`shared/cargo_metadata.lsrk` exports `AtCargoRange(first, count)`, `at_cargo_range`, `at_cargo_fits` and `at_cargo_slot` for checked slices of a job arena. `AtCargoMetadata(packages, resolve, members)` has `at_metadata_new`, `at_metadata_include`, `at_metadata_member`, `at_metadata_publish` and `at_metadata_find` by resolve slot. Membership deduplicates IDs and only the tail set can grow. Failed lookup returns u32 MAX.

## Cargo package rows

`shared/cargo_package.lsrk` exports `AtCargoPackage(id, name, version, source, manifest_path, targets)` and `at_cargo_package_new`, `at_cargo_package_append`, `at_cargo_package_local`, `at_cargo_package_find`. String and path handles share the job’s intern table. u32 MAX marks absent source or lookup failure. Empty strings remain present. Targets are checked against their typed arena before publication.

## Cargo targets and source normalization

`shared/cargo_target.lsrk` exports `AtCargoTarget(kind, src_path)`, `at_cargo_target_new`, `at_cargo_target_append`, `at_cargo_target_find` by path within a package, `at_cargo_target_probe`, `at_cargo_target_normalize` and `at_cargo_target_kind`. Two absent canonical identities compare equal. Accepted kind bytes are lib, rlib, staticlib, custom-build and proc-macro.

## Cargo resolution ranges

`shared/cargo_resolve.lsrk` exports `AtCargoResolve(nodes)`, `at_cargo_resolve_new`, `at_cargo_resolve_add`, `at_cargo_resolve_publish`, `at_cargo_resolve_find` by contained node and `at_cargo_resolve_node` by index. The range is contiguous, and lookups return u32 MAX on a miss.

## Cargo graph nodes

`shared/cargo_node.lsrk` exports `AtCargoNode(id, deps, features)`, `at_cargo_node_new`, `at_cargo_node_append` and `at_cargo_node_find`. Both child ranges are validated at append. The last duplicate ID wins within the requested resolution. Missing IDs return u32 MAX.

## Cargo dependency rows

`shared/cargo_dependency.lsrk` exports `AtCargoDependency(name, pkg, dep_kinds)`, `at_cargo_dependency_new`, `at_cargo_dependency_append` and `at_cargo_dependency_find`. Empty kind ranges are legal. Missing pairs return u32 MAX. Lookup is restricted to the given node.

## Cargo dependency kinds

`shared/cargo_kind.lsrk` exports `AtCargoKind(kind, target)`, `at_cargo_kind_new`, `at_cargo_kind_append`, `at_cargo_kind_find` by exact optional pair, `at_cargo_kind_used` and `at_cargo_kinds_used`. Missing kind is eligible. The empty string and absence remain distinct in pair lookup.

## Archive verification inputs

`shared/archive_inputs.lsrk` exports `AtArchiveInputs(hash, roots, watch, listing)`, `at_archive_inputs_new`, `at_archive_inputs_scope`, `at_archive_inputs_publish` and `at_archive_inputs_find` by hash. Empty path selections clear the listing. Empty scoped names can still belong to a present listing. Invalid ranges and unknown listing slots cannot be published.

## File observations and optional digests

`shared/file_state.lsrk` exports `AtFileState`, `at_file_state_new`, `at_file_state_digest`, `at_file_state_publish`, `at_file_state_find` and `at_file_state_write`. Digest words are little endian. The destination receives the existing 12-word or 16-word observation including presence and link identity. Short output returns zero unchanged. A missing slot returns u32 MAX.

## Discovery settings

`shared/settings.lsrk` uses the frozen `AtSettings(hash, bypass, wrapper, sysroot, host)` layout. `at_settings_new` starts with an unresolved hash, `at_settings_bypass` retains the first reason, `at_settings_publish` stores a copy with the final digest and `at_settings_find` searches by digest handle. Slot zero is valid throughout.

## Compiler loader dispatcher

`shared/dispatcher.lsrk` exports `AtDispatcher(target, executable, parent)`, `at_dispatcher_new`, `at_dispatcher_executable`, `at_dispatcher_publish`, `at_dispatcher_find` and `at_dispatcher_options`. Missing handles use MAX. Loader bits 1, 2, 4 and 8 indicate a dispatcher, its executable parent, a configured target and HOME respectively.

## Package name lookup

`shared/input_names.lsrk` exports `AtInputName(key, value)` with `at_input_name_new`, `at_input_name_put` and `at_input_name_find`. Borrow the key spans from the same byte arena. Rows stay in lexicographic byte order and retain the first key span and last value on duplicate keys. Values must name existing rows. This map orders strings and single path components. Full paths require component ordering.

## Path coverage by package roots

`shared/covered_inputs.lsrk` exports `AtCoveredInput(path, root)`, `at_covered_new`, `at_covered_include`, `at_covered_find` and `at_covered_matches`. The job interns paths using component equality. Duplicate edges are idempotent. Known missing files stay in the watch set but do not satisfy the coverage predicate.

## Target library inputs

`shared/target_inputs.lsrk` exports `AtTargetInputs(hash, directory)`, `at_target_inputs_new`, `at_target_inputs_publish` and `at_target_inputs_find`. A host target takes the common host digest without adding another directory. A non-host target missing its directory yields an unpublished row. The map borrows the same byte arena as other input name maps.

## Snapshot file map

`shared/snapshot_files.lsrk` combines `AtWatchedInput` and `AtFileState` in two job-owned arenas. `at_snapshot_capture` retains only the first visit, including absence. `at_snapshot_observation` returns 0 for known absence, 12 or 16 for a present observation, −1 for a missing key or invalid state slot and −2 for a short buffer.

## Library directory snapshots

`shared/library_directories.lsrk` exports `AtLibraryDirectory(path, files)`, `at_library_directory_new`, `at_library_directory_capture`, `at_library_directory_find` and `at_library_directory_same`. A replacement updates the directory slot and leaves earlier loans valid. Empty directories have a present zero-length range. An empty filename fails capture.

## Manifest set verification

`shared/manifest_set.lsrk` exports `at_manifest_name`, `at_manifest_collect` and `at_manifest_same`. Terminal dot components and redundant separators are ignored only to recognize the filename. The keys retain the original UTF-8 spelling. NUL-delimited listings may have a final terminator. The set uses `AtInputName` from `shared/input_names.lsrk`.

## Common input membership

`shared/input_paths.lsrk` exports `AtInputPath(path)`, `at_input_path_new`, `at_input_path_add`, `at_input_path_find` and `at_common_files`. The common set includes precisely the present files already watched at settings completion except the root manifest. Duplicate path IDs are idempotent. Lookup returns a slot or u32 MAX.

## Source root ordering

`shared/source_roots.lsrk` exports `at_path_order_key` and `at_source_root_add` on `AtInputName` rows. The keys preserve Unix component order, including root, leading dot, parent components, non-UTF-8 bytes and prefixes. Repeated separators and internal dot components compare equal. The set retains the original ID of the first spelling. Discard unpublished storage on NUL or allocation failure.

## Local source ownership

`shared/source_owners.lsrk` exports `AtSourceScope`, `at_source_owner_add`, `at_source_nearest` and `at_source_scope`. Nearest returns the first owning ancestor, the original parent on a miss, or UINT32_MAX on empty input. Scope sets bit 0 for selection and bit 1 for ownership. The selected ID wins when both spellings represent one directory.

## Locked package identities

`shared/lock_identities.lsrk` exports `AtLockIdentity`, `at_lock_identity_new`, `at_lock_identity_find`, `at_lock_identity_insert`, `at_locked_digest` and `at_locked_find`. Identity compares name, version and source. Absent source resolves to the interned empty string. Insert returns 0 on success, 1 on duplicate and 2 for an invalid record or storage failure. Both lookups use UINT32_MAX for a miss.

## Shared path watches

`shared/watch_list.lsrk` exports `AtPathList`, `at_path_list_new`, `at_path_list_add`, `at_path_list_get`, `at_path_list_find`, `at_shared_watch` and `at_watch_path`. Only the final range can grow. Shared watches copy the ordered set’s IDs. Get, find and key lookup return UINT32_MAX on a miss. Discard a failed capture.

## Canonical exempt roots

`shared/exempt_roots.lsrk` exports `AtExemptRoot`, `at_exempt_new`, `at_exempt_include` and `at_exempt_find`. A failed canonicalization is omitted on insert. A hit requires two component prefixes under the same root. The first matching index wins. Failure to resolve or a miss returns UINT32_MAX.

## Loader path capture

`shared/loader_paths.lsrk` exports `at_loader_capture` and `at_loader_find` over `AtPathList` rows. A retained path needs a valid ID. Order, repetitions and empty paths are significant. Mismatched lengths and nonbinary masks fail before publication. A missing or invalid range returns UINT32_MAX.

## Snapshot source listing

`shared/source_listing.lsrk` exports `AtSourceListing`, `at_source_listing_new`, `at_source_listing_publish`, `at_source_listing_find` and `at_source_listing_verify`. Match argument ranges exactly. Verification returns 0 for equality, 1 for a manifest change, 2 for byte drift including reordered paths, or 3 for a bad saved span. A miss returns UINT32_MAX.

## One-shot metadata resolution

`shared/metadata_call.lsrk` exports `AtMetadataCall`, `at_metadata_call_new`, `at_metadata_call_take` and `at_metadata_call_finish`. The stored provider selects Cargo (1) or a recording (2) on take. A bypass or repeated take returns 0. Finish checks the generation, recipe, loader and arena bound. Phase 2 holds metadata, 3 an error, 4 a bypass.

## Snapshot watch requests

`shared/watch_call.lsrk` exports `AtWatchCall`, `at_watch_begin` and `at_watch_complete`. Op 0 needs no host call. Op 4 requests metadata. Check generation, sequence, path and op before consuming a completion. ENOENT records absence. Other I/O errors close the request in phase 2. Discard the job on a failed storage append.

## Catalogue storage

`shared/catalogue_rows.lsrk` exports `AtCatalogue`, `at_catalogue_new`, `at_catalogue_rows_put`, `at_catalogue_find`, `at_catalogue_entry` and `at_catalogue_read`. Publish checks the input slot and entry range. Find uses the key and platform-specific directory and returns UINT32_MAX on a miss. Read returns 1 for bypass, 2 for directory verification, 3 for snapshot verification 4 for a stale input slot and 0 for success. Entry returns UINT32_MAX for an invalid index or overflow.

## Store opening callback

`shared/open_store.lsrk` exports `AtOpenStore`, `at_open_store_new`, `at_open_store_take` and `at_open_store_finish`. Take returns 1 for the machine, 2 for a fixture and 0 when dispatch is disallowed. Finish validates generation, slot and root. Phases 2 through 5 hold a store slot, error ID, bypass reason or reuse decision respectively.

## Borrowed snapshot rows

`shared/snapshot_slice.lsrk` exports `at_snapshot_slice_find`, `at_snapshot_slice_present`, `at_snapshot_slice_watch` and `at_snapshot_slice_first_change` over caller-owned `Slice[AtWatchedInput]`. Path equals the stable insertion slot. Lend the initialized prefix for reads and one additional row for append. A missing file has a valid slot and state UINT32_MAX. Change returns -1 on an invalid loan, UINT32_MAX on equality or the first changed slot in supplied order.

## Discovery byte storage

`shared/discovery_bytes.lsrk` exports `AtDiscoveryBytes`, `at_discovery_bytes_new`, `at_discovery_bytes_add`, `at_discovery_bytes_find` and `at_discovery_bytes_release`. Byte ranges and slot counts survive ABI returns. Empty payloads have distinct slots. Stale generations, exhausted storage and invalid spans return UINT32_MAX. Failed appends leave byte and row loans unchanged. Release invalidates the job and clears the cursors.

## Controls and selection handoff

Use the original AtControlHooks, AtEmission, AtRequiredLinks and
AtOriginCollection declarations from types.lsrk. No new layout is
needed for either group. Keep the private implementations in the
order files owned by the two writers.

* controls/order provides at_emit_textarea_type, at_emit_control_hooks,
  at_gesture_bridge_c_header and at_emit_pan. Pass the starting byte
  offset and writable loan. A negative required end leaves the loan
  unchanged. at_is_gesture_commit and at_plan_uses_gesture_commits take
  one event or a borrowed event sequence.
* selection/order provides at_selection_wire_sources,
  at_selection_wire_links, at_selection_wire_registry and
  at_selection_wire_diagnostic. Keep the Format 7 input alive until
  the last result copy. See selection/README.md for the row buffers
  and error tags. The at_selection_scan_required_links result feeds
  at_selection_required_rows.

## Lockfile table projection

`shared/lock_projection.lsrk` exports `AtLockRecord`, `at_lock_project_common`, `at_lock_project_package` and `at_lock_document`. Operate on one private parsed TOML tape. A zero array handle indicates absent or non-array package. Package status 1 is a non-table, 2 a bad name, 3 a bad version and 4 a bad source. Zero accepts the record. Render only after removing dependencies. A short buffer returns the required count.

## Root Cargo manifest projection

`shared/root_manifest.lsrk` exports `at_catalogue_manifest(s, events, text, dst)`. Supply separate writable TOML event words, text scratch and output. A nonnegative result gives the canonical length. Negative results give the negated error length except -4294967297, which requests larger scratch. Grow short output to the absolute length and retry with the original bytes. No output loan escapes.

## Archive compiler callback

`shared/compile_call.lsrk` exports `AtCompileCall`, `at_compile_copy`, `at_compile_new`, `at_compile_take` and `at_compile_finish`. Argument copies share immutable bytes and isolate edits. The tag selects archive compilation (1) or a fixture (2). Invalid ranges and zero jobs cannot be taken. Finish checks the generation and entry, retaining an output in phase 2 or error in phase 3.

## Compiler input coverage

`shared/audit_paths.lsrk` exports `AtAuditPath`, `at_audit_path_new`, `at_audit_known`, `at_audit_exempt` and `at_audit_path_check`. The named coverage predicate accepts known or exempt paths, subject to the earlier unresolved-parent check. Results are 0 accepted, 1 enumerate, 2 unresolved and 3 unkeyed. The owner keeps each referenced byte and package range alive through the audit.

## Cargo JSON message rows

`shared/cargo_messages.lsrk` exports `AtCargoMessage`, `at_cargo_messages`, `at_cargo_message_find` and `at_cargo_field`. Rows contain a source byte offset and a canonical JSON span. Invalid lines are skipped. False means discard the private attempt and retry with more room. A missing lookup returns 4294967295.

## Resident lock lifetime

`shared/resident_inputs.lsrk` provides `AtResidentRelease`, `at_resident_hold`, `at_resident_find`, `at_resident_reopen`, `at_resident_configure` and `at_resident_release` for the frozen `AtResidentInputs`. The row takes the held file from `AtStoreLock` once. A missing marker means clear unverified intermediates. A released row cannot reuse a file.

## Resident lock waiting callback

`shared/resident_wait.lsrk` provides `AtResidentWait`, `at_resident_wait_new` and `at_resident_wait_step` over `AtStoreLock`. The stored choice selects quiet or observed waiting. Zero rejects invalid completions and 4 retains the host error.

## Resident archive export

`shared/resident_export.lsrk` exports `AtResidentExport`, `at_export_new`, `at_export_take`, `at_export_finish` and `at_export_path`. Provider 1 copies, 2 runs the fixture. A missing report, missing destination, stale completion or copy error cannot publish the path.

## ReadFiles ownership

`shared/read_files.lsrk` exports `at_read_files_new`, `at_read_files_find`, `at_read_files_ancestor`, `at_read_files_action` and `at_read_files_changed`. The original and ancestor home IDs remain distinct. Action bit 0 watches a config chain and bit 1 copies external config. Directory changes take precedence over changed files.

## Directory watcher ownership

`shared/dir_watch.lsrk` provides `AtDirWatch`, `at_dir_watch_new`, `at_dir_watch_find`, `at_dir_watch_attach`, `at_dir_watch_poll` and `at_dir_watch_close`. Platform 1 closes each Darwin directory handle before the queue. Platform 2 closes the Linux queue only. Poll results 0 to 3 mean done, retry, consume or propagate.

## Watched directory identity

`shared/watched_directory.lsrk` exports `AtWatchedDir`, `at_watched_dir_new`, `at_watched_dir_find`, `at_watched_dir_add`, `at_watched_dir_event` and `at_watched_dir_changed`. A notification remains visible even when a later stat returns the original inode.

## Watched link identity

`shared/watched_symlink.lsrk` exports `AtWatchedSymlink`, `at_watched_link_new`, `at_watched_link_find`, `at_watched_link_add` and `at_watched_link_changed`. Identity includes the device, inode, both change-time fields and target. A missing or replaced link invalidates the observation.

## Frozen Cargo configuration journal

`shared/home_configs.lsrk` exports `AtHomeConfig`, `at_home_mode`, `at_home_name`, `at_home_append`, `at_home_find` and `at_home_link`. Name 1 selects config and 2 config.toml. Spans live in the existing discovery byte store. Empty and repeated reads retain their own slots.

## Loaded configuration key checks

`shared/config_keys.lsrk` exports `AtConfigKey`, `at_config_normal`, `at_config_find`, `at_config_watch` and `at_config_unkeyed`. Only the parent directory is canonicalized. Keys retain the file name. Missing names and parents preserve whole-path identity.

## Device wrapper snapshot

`shared/device_wrapper.lsrk` exports `at_wrapper_new`, `at_wrapper_find`, `at_wrapper_add`, `at_wrapper_bytes`, `at_wrapper_digest` and `at_wrapper_valid` over `AtDeviceWrapper`. A negative result means invalid root UTF-8 (-1) or header (-2). Grow the output loan to the requested count before hashing. Snapshot checks require mode 0555 under mask 0777 and exact file bytes.

## Simulator command and capture ownership

`AtDeviceCommand`, `at_device_command_new`, `at_device_command_spawn`, `at_device_command_wait`, `at_device_command_capture` and `at_device_command_take` own the pending command, child and captures. UINT32_MAX means absent. Keep the directory and environment handles alive through spawn, read stdout first and read stderr only after nonzero exit. A caller can take the envelope once.

## Simulator inventory loans

`at_device_inventory_new`, `at_device_inventory_publish`, `at_device_inventory_find` and `at_device_inventory_release` preserve raw JSON spans with their original spelling. Kind 1 selects pin validation, 2 booted validation, 3 available candidates. Bind each generation to its original storage. UINT32_MAX denotes a lookup miss.

## Native package backing ranges

`at_package_begin`, `at_package_column`, `at_package_finish`, `at_package_find` and `at_package_release` index immutable backing ranges in a shared arena. The receipt and legacy root are optional. An empty legacy directory, invalid lock, missing graph, stale generation or premature handoff cannot publish. Call release on abort or after the final borrow.

## Native package selection from plan tables

`at_package_plan_first` returns the first module or view row whose package begins with local/ or PLAN_NONE. `at_package_plan_flags` returns calls in bit 0 and views in bit 1. Use the original PlanTable, PlanText and generated readers in the joined graph. Both borrowed and materialized strings are supported.

## Native package target and adapter sources

`AtPackageTarget`, `at_package_target`, `at_package_target_path` and `at_package_target_sources` select the iOS or macOS target directory and append matching contribution paths in schema order. Keep the schema's own Target ordinal, 0 through 6. A negative byte count requests growth. Zero rejects a non-tool target.

## Swift package build loans

`at_package_build_add` checks generation and all six storage references before publishing an `AtPackageBuild` into the job arena. Use `at_package_build_find` by output handle. Release the byte table after the final compile and resource copy.

## Swift SDK graph storage

`at_package_graph_add` checks generation and all three map loans before publishing an `AtGraph`. Use `at_package_graph_find` to locate the first row by packages handle. Keep the job's spans and bytes alive through the final link and copy.

## Host artifact stream selection

`shared/host_streams.lsrk` exports `at_catalogue_host_artifacts`. Supply concatenated stream bytes, four cumulative cuts beginning at zero, private tape words, canonical and decoded buffers of equal capacity, output bytes, three `AtSpan` rows and one `AtHostInputs` row. Status 0 publishes the result, 1–4 use `at_host_error`, 5 requests larger scratch or output and 6 rejects invalid cuts.

## Native module schema declarations

`at_package_declaration` borrows one schema product in the wire format from packages/oracle/adapter/schema.rs. It returns the declaration offset or MS_NONE on malformed input or an absent name. `at_package_subscription` checks the live bit against stream membership for a schema already validated by the provider.

## Swift registry operation loans

`at_package_operation_add` validates a complete group of four UTF-8 fields and appends one `AtOperation`. Read from offset zero, advancing by the returned position until the end of the loan. A negative result refuses the row. `at_package_operation_find` looks up a retained key offset.

## Native protocol route filtering

`at_package_routes` retains the sorted route rows whose keys are absent from the completed callback set. Supply a common byte arena and an empty result arena. Original protocol and callback rows remain immutable through selection.

## Native callback schemes

`at_package_callbacks` extends a sorted set of `AtInputName` rows by exact string spelling. Duplicate names preserve the first key span and distinct case remains distinct. Failed calls discard the unpublished collection.

## Local Swift provider storage

`at_native_provider_find` resolves an interned module to the first provider row. `at_native_provider_add` validates package, bindings, module and directory handles plus the complete source range. IDs are interned by byte spelling in the package job. Keep the source array live until compilation completes.

## Native package purpose strings

`at_package_purposes` merges the validated rows of each provider into an ordered `AtInputName` table. An existing name keeps its first key span and takes the latest value. The value count bounds the job's string slots.

## Simulator session ownership

`at_simulator_bind` starts a borrowed or unbooted session. `at_simulator_lend` writes 27 words for the operation. `at_simulator_commit` copies back ownership and device identity for the matching terminal generation, preserving the four session handles. Device handle zero is reserved for absence.

## Simulator runtime and device type

`at_simulator_pin_add` validates runtime, device_type in that order against a single generation. `at_simulator_pin_find` returns the first row for the runtime handle or u32::MAX. Use the returned slot in AtSimulator.pin. A runtime can support more than one device type, so keep the exact row index from insertion when sharing a runtime.

## Simulator event stream ownership

`AtEventStream` holds `AtEvents` under the generation of the launch. `at_event_stream_lines` lends the receiver while live, stop returns the child once, and reap returns the receiver to drop only after the same child is waited.

## Observed event payloads

`at_observed_push` appends an `AtSeen` with a stable payload slot inside `AtObservedEvent`. App events retain the signed PID. Refusal and alert records clear it. Diagnostic and skip tags publish nothing. Keep message storage live until the consumer has read the event.

## Ordered lease observations

`at_lease_value_push` checks the file range and complete JSON before appending the raw loan. Code 0 retains the value, 1 rejects the span, 2 requests the devices parser diagnostic and 3 signals exhaustion of the caller's row capacity or an allocation failure. The directory job owns immutable bytes through the last serialization.

## Lease file ownership

`at_lease_file_open` binds the host slot to an `AtLease` generation. `at_lease_file_close` transfers the slot exactly once for physical close after a failed claim or after the successful borrower returns it. Removing a failed record still belongs to the devices request machine.

## Child loans during simctl waits

`at_simctl_child_start` initializes the 18-word devices job with the launch generation, physical child slot and absolute deadline. `at_simctl_child_take` checks generation, termination and handle width, preserving the error cells while transferring the slot once. Use a fresh generation for the next child.

## Human simulator inventory

`at_human_simulator_add` validates udid, name, runtime, state, device_type in that order against a single generation. `at_human_simulator_find` returns the first row for the udid handle or u32::MAX. Use the original insertion order for candidate indices. Text comparison for distinct UDID handles belongs to the set lookup.

## Interactive selection loans

`at_human_choice_add` publishes an `AtHumanChoice` containing the checked `AtSelection`, count and substring flag. One chosen index, multiple ordered indices, or the diagnostic prefix remain in the indicated slot. The count uses the units of that buffer.

## Simulator pool ID set

`at_pool_udids_add` inserts into a dedicated ordered AtInputName arena on the caller's byte storage. Empty values are ignored. An invalid range or allocation failure returns false. Enumerate the keys in order or use at_input_name_find for membership. Duplicate strings share one key.

## Installed simulator ID set

`at_installed_udids_add` inserts into a dedicated ordered AtInputName arena on the caller's byte storage. Off macOS and after a failed command the set is unchanged. For a retained key an invalid range or allocation failure returns false. Enumerate the keys in order or use at_input_name_find for membership. Duplicate strings share one key.

## Indexing available simulators

`at_candidate_index` retains offsets and sizes for each complete five-field candidate in arrival order. Retain the original byte loan and use the ordinals returned by `at_rank_rows` to select spans. This checks framing. The inventory writer validates the strings.

## Immutable SDK package, framework and bundle maps

`at_sdk_map_slot` returns the immutable framed map for packages (0), frameworks (1) or bundles (2). Initialize each with an empty byte slot. `at_sdk_map_publish` checks the old loan, frame boundaries and byte capacity before changing the selected field of `AtGraph`. The earlier graph still resolves the previous slot.

## Swift sources and SDK directory entries

`at_swift_paths_index` checks the terminal request generation, pending operation, error status and capacity before accepting a path list. Each span addresses one raw path in the immutable framed output. Original order and non-UTF-8 bytes are preserved.

## Framework embedding rows

`AtSdkFramework` contains the original path and string slots plus the fat flag. `at_sdk_framework_add` validates every loan before insertion. The only optional slot is version, where u32::MAX represents absence. The dependency bytes remain in declaration order.

## Assembling Swift host and cache arguments

`at_swift_arguments` owns final argv assembly for host builds. The caller owns the two immutable loans and a distinct destination. A negative size requests growth before writing. A cached command receives no further flags. Retain the result through the Swift process completion.

## Compiler manifest directories

`at_audit_manifest_put` stores a decoded package ID and directory slot in a dedicated map. A later matching ID replaces its directory. Abort the private job on allocation or capacity failure. `at_audit_manifest_find` compares full ID bytes and returns u32::MAX on a miss without changing storage.

## Dependency record and explicit path sets

`at_audit_insert` uses Unix component ordering and retains the first spelling. Return 1 reads a new record or adds a path, 0 skips a duplicate, and 2 aborts the job on storage or key failure. Iterate the explicit path arena in order. Each value identifies the original path loan.

## Pending recipe execution queue

`AtRecipeQueue` and the private `AtRecipeExecution` arena hold dispatch order and the failure latch. `at_recipe_queue_finish` accepts a matching worker and completion once, including previously issued work after a failure. Pass the latch to the scheduler, join by worker, and collect each worker's results in its own dispatch order.

## Shared jobs on 3214567e

Import the indicated module beside the unmodified types.lsrk. All new
handles refer to the issuing session. Generation is u64. Handle
0xffffffff means absent unless the provider explicitly reserves zero.
A returned false never instructs the host to issue the next operation.
See the corresponding *_tests.lsrk file for the full call sequences.

| File in shared | Consumer and lifetime |
| --- | --- |
| link_job.lsrk | Products lends AtSwiftLinkInputs and ordered sources by index. at_link_begin retains the action and output lock. at_link_submit checks the range and the test-only action. at_link_complete takes either failure or an optional product. at_link_release transfers the lock once after completion or before submission. |
| byte_pages.lsrk | at_page_add appends a nonempty contiguous page with a u64 logical start. at_page_find returns the page index. at_page_take bounds a read to the current u32 window. Call again at the advanced offset. The owner retains all page handles. |
| output_stamp.lsrk | at_output_stamp starts a claim. at_output_reply handles mkdir, open, lock and stamp failures. at_output_publish binds a successful product, build record, data app and manifest. at_output_release returns the file to close once on failure or publication drop. Never duplicate a live file across jobs. |
| compiled_origin.lsrk | at_compiled_origin holds the map, plan, declaration, envelope, auth, kept grants, handler range and target. at_compiled_admit preserves account failure before declaration failure. at_compiled_finish retains the link result through cleanup. at_compiled_release invalidates the binding once. |
| provider_session.lsrk | at_provider_select appends extension, view, module, target, schema and grant references in plan order. at_provider_find returns the first index. at_provider_commit checks the receipt against immutable spans and bytes. at_provider_release ends the borrow. Discard a failed private batch. |
| signed_bootstrap.lsrk | at_signed_reply consumes the Delivery validation result while the clock and provider stay alive. Phase 1 keeps six field cuts, grant and capability ranges, and the nine numeric fields in distribution order. Absent minimum schema is 4294967296. The bundle presence bit distinguishes absent and empty. Phase 2 retains the diagnostic span. Release once after publication. |
| device_set.lsrk | Supply a verified private device-set directory and an unbound AtSimulator. at_set_prefix emits simctl, --set and the raw path before the command. at_set_created and at_set_deleted check the directory and generation. Failed deletion keeps ownership. The host must bind the path to the retained handle. |
| host_child.lsrk | at_host_child selects captured, null or detached mode. at_host_reply checks the generation and operation, retaining the first failure during reverse-order cleanup. Retire a failed wait before releasing captures. On successful operation 7 the caller takes the child. |
| resident_tree.lsrk | at_resident_tree takes both path handles. at_tree_reply orders source canonicalization, destination resolution and copy_entries. Compare canonical Unix components and reject self-copy, allowing the original .exact exception only for skip_exact. Operations 4, 5 and 6 end with success, host failure or containment refusal. |

The transfer methods name ownership changes. Passing a file from one
owner to the next always ends the previous owner's ability to close it.
A device-set loan does not grant authority to use a live Simulator.
