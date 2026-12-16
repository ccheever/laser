# File-host integration notes

Use the names and file assignments in [GROUPS.tsv](GROUPS.tsv). All
groups can start against the frozen interfaces in [PLAN.md](PLAN.md).
The lead is taking unstaffed groups in dependency order. Each group has
its own coverage table. The [publication ledger](shared/history.tsv)
lists all 43 checks in priority order. The current snapshot includes
163 matching provider files. Import SwIo from vendor/web/shared/io.lsrk
when handing a web request to file-host. See checks/web_io_tests.lsrk
for a read that spans the 4 GiB offset.

See [core/NOTES.md](core/NOTES.md) for the implemented publication,
name, fault and accounting interfaces. Use fh_names_state for the first
error latch. The adapter retains the OS error text indicated by its
return flags. Use fh_name_class for raw leaf and parent byte slices.
The native import check exercises every shared record. Keep the frozen
types.lsrk. Update 6 accepts borrowed records, rows, mutable arenas
and named operations across the supported call boundaries. Keep existing
joins for the private helpers. The root check stages sibling modules
and runs the shared probes in addition to each group's check.

## Core path and work operations

Use fh_made with the ordered path loan in core/NOTES.md to publish a
successful create, unlink or rename. Preserve all entries until the
operation succeeds. A rename can leave two occurrences of the same
path in the list. A successful unlink removes every matching entry.
Use fh_name_account for attempted work, including failures. Make one
charge per logical write regardless of the number of write_at calls.
Use fh_write_step for short writes and interruptions. These functions
use the initial FhNames, FhCounters and FhIo layouts.

The directory sync after rename uses fh_parent_len. Use the returned
prefix of the original Unix path. Zero is a valid empty relative
parent. A result of u32::MAX indicates no parent. See core/NOTES.md
for the numbered file history and the two faults provider modules.

## Reads and observed lookups

For sequential host reads, use fh_stream_step. The frame retains
just the last effect. A u64 cursor can cross 4 GiB while the next
byte loan stays small. See core/NOTES.md for the protocol.
Commands 104 and 105 of fh_read_step read small metadata files and
16-byte kernel identities. Op 2 with zero flags opens for reading.
Each op 12 requests a single sequential read. The descriptor remains
owned until op 3. Preserve the byte loan across resumes.

Command 106 of fh_metadata_step distinguishes absent entries from
observer failures, including a callback that reports NotFound. Command
107 records a read and updates the error latch. See core/NOTES.md for
the flag bits and payloads. Only a negative platform lookup permits
publication to continue with no old staging file.

## File and directory operations

Use fh_control_step for create, resize, mkdir, rmdir and file or
directory sync. Preserve the request across completions. Resize and
file sync borrow a descriptor. A directory sync always releases its
own descriptor. An exclusive create transfers ownership to its caller
only after the observer succeeds. The observer and instrumented medium
are independent flags. See core/NOTES.md for the op and flag values.
The new function takes the original FhIo and six-word completions.
All shared layouts are unchanged.

## Shared providers at 57ddbe47c

API merged its public types and implementations in vendor/api/store.lsrk.
Use that file once and remove the five former modules from your join.
The latest upstream rename uses Sapi for records, SAPI_ for constants
and sapi_ for functions. Using the previous SA_ constants now produces
LSR0102 in the integrated build. The five constants consumed by core
have unchanged types and values.
The files provider now prefixes records with Sfl and functions with
sfl_. List vendor/files/types.lsrk, vendor/files/utf8.lsrk and
vendor/files/files.lsrk in order. Keep file-host records in the shared
types.lsrk. No layout changed in this crate.

## Provider additions at aa1a78cb3

The new web D and E files are available under vendor/web. The
SQLite open, query and transaction modules are also available.
Exclude the SQLite repro directory from production lists. Delivery
now documents directory parent and child frames. Keep each handle
bound to its outstanding frame through close. The 18-source core
join was unchanged and all 80 vendored files match their providers.

## Identity, disk and handles

[Identity](identity/NOTES.md) issues ancestor requests and rollback in
completion order. [Disk](disk/NOTES.md) checks the namespace lease
and classifies inventory entries. Keep the lease active through use of
the file descriptors. [Handles](handles/NOTES.md) checks metadata on
reopen and calculates eviction and retirement. A metadata error must
reach the owning volume before it changes a map.

## Logs and reopening

[Log](log/NOTES.md) advances written ends and orders close barriers.
[Segments](segments/NOTES.md) checks extents and determines the prefix
that must already be durable before a freeze. [Recovery](recovery/NOTES.md)
preserves the first, durable and retained heads, then limits certified
ends without losing a named frame. The Rust volume still owns the
actual maps and web group buffers.

## Worker windows

[Fill](fill/NOTES.md) has separate decisions for room shortage and
witness deadlines. A new file or sync point resets the window.
The reply observing a new debt does not spend a request. Keep the
maintenance byte counter distinct from the number of slices.

## How to verify a join

Run `./check.sh build` for the record imports and static library.
Use the default `./check.sh` for the independent group checks as well.
`python3 -B checks/overlay.py preflight` verifies that the replacements
still apply together in a scratch copy. Omit the preflight argument to
run all adapters against the same library, followed by the selected
observe tests. The extra run writes overlay.json. Its results are
separate from the individual checks and their omission controls.

## Volume, directory, store and power cuts

[Volume](volume/NOTES.md) uses the core decimal helper in the joined
source. [Native](native/NOTES.md) supplies both halves of the partition
hash and supports unframed long names for publication as well as app
and account partitions. [Store](store/NOTES.md) preserves the order
of the post-slice probes. [Probes](probes/NOTES.md) includes the guest
as a test module. Its byte-state parser works on individual edit
tokens. The external recorder, action list and prefix search stay in
Rust.

The current compiler pin is 3214567e. Run `./check.sh build` for the
joined native library, shared parity checks, retirement comparison
when RUST_TREE is available, and optimized wasm32 replay. The full
`./check.sh` repeats the standalone Rust integrations. Set FH_RESUME=1
to reuse a matching local input fingerprint and result.

## Shared imports by waiting group

The first adoption is the Names operation frame and its Unlinked and
Retired journal in src/native/retire.rs. This completes the 145-line
retirement file. Identity uses header_accept for slot selection.
Recovery imports resolve_class and resolve_take to select the target
of a head restatement. It retains the layout with the live Rust
volume and restores the class on failure. Volume imports sw_slots_length
from the web provider. Store uses the web-host rate, debt ledger, query and batch share
for maintenance and the observe bound. The remaining 39 shared interfaces are published.
The per-directory NameSession table is ready for the other callers.
The counts in [SEAMS.tsv](SEAMS.tsv) describe the backlog at discovery.
They overlap and stay fixed as adoption proceeds. Published means a
tested K interface is available. Adopted means a production path in the
joined integration uses it. The coverage ledgers alone count whole files.
Read [EXPORTS.md](EXPORTS.md) for the module and ownership contract and
[NEEDS.md](NEEDS.md) for types owned by other crates. In the notes below
each path is relative to store/file-host. Copy the siblings into one
module directory before importing them.

### core

In src/native/names.rs use `shared/name_session.lsrk` names_open and names_publish for Names::default and the mutable state of each call. Apply fh_names_state to control and retain the journal when resetting a call. A stop survives until reopen.

### identity

In src/native/kind.rs and src/native/publication.rs use `shared/name_session.lsrk` names_find and names_publish for the Names loan used by legacy_version and collect_ancestors. Keep the same owner across marker and ancestor operations.

### handles

In src/native/retire.rs `handles/directory.lsrk` imports name_next and name_event from `shared/name_ops.lsrk` and name_row from `shared/name_journal.lsrk`. These replace retire, retired_length, carry_unlinked, idle_unlinked, rest_unlinked, carried, swept_sync, unlinked_bytes and retired. The driver performs each requested effect and converts the public reply. In src/native/handles.rs report a successful sync_directory with name_event 4, own false. Never carry names on a failed open or barrier.

### log

In src/native/log.rs borrow the Names control with names_find from `shared/name_session.lsrk` for put, place_floor, seal, witness and close. Use names_publish on error too. A file sync cannot discharge a directory unlink.

### segments

In src/native/segments.rs use `shared/name_ops.lsrk` name_next with the same journal at the two retire sites in replace and drop_segment. A sync before removal consumes the old list even if the removal then fails.

### recovery

In src/native/heads.rs keep put_head and sync_and_witness on one session from `shared/name_session.lsrk` names_find and names_publish. In src/native/open.rs call `shared/name_ops.lsrk` name_event 2 for rest_unlinked at close and 3 for swept_sync. Carry only after a successful directory barrier.

### fill

In src/native/fill.rs use `shared/name_session.lsrk` names_find for the optional operations, without publishing an ordinary failure. In src/native/witness.rs use `shared/name_ops.lsrk` name_event 1 for idle_unlinked and `shared/name_journal.lsrk` name_row for the observed names in witnesses.

### volume

In src/native/volume.rs bind blank to names_open and names_insert in `shared/name_session.lsrk`. In remove, drive `shared/name_ops.lsrk` name_next before forget. Use name_event 5 in held and space. The adapter currently routes those methods through the retirement driver.

### native

In src/native/mod.rs use `shared/name_session.lsrk` names_open for NativeDirectory::names, copying the shared observer tokens and the identity sequence. Use names_insert once per incarnation. Keep the staging directory and active directory distinct until the rename succeeds.

## Other imports by group

These are the original call sites in SEAMS.tsv. The retirement driver now
accepts file and log arguments by value from its caller. That caller can
use the new maps without another change to the driver. The other rows
keep their coverage status until their adapters invoke the shared owners.

### core

| Rust path | Import | Change at the call site |
|---|---|---|
| `src/native/names.rs` | [`shared/lease_owner.lsrk`](shared/lease_owner.lsrk) | Use lease_start and lease_advance for the selector and symlink probes, blocking or nonblocking acquisition and Drop. A held lease releases its lock before closing its file. |
| `src/native/names.rs` | [`shared/failure_text.lsrk`](shared/failure_text.lsrk) | Use failure_save for Names::fail with the two save bits from fh_names_state. Keep separate byte loans for the first error and the stop message. Only failure_reset clears the call error. |
| `src/native/names.rs` | [`shared/read_trace.lsrk`](shared/read_trace.lsrk) | Use trace_read for Io read counters and extent recording. Call advice_record once per offered set and io_take to sample and reset. |
| `src/fault.rs` | [`shared/disk_owner.lsrk`](shared/disk_owner.lsrk) | Use disk_open to bind the format, volume and lease. Pair disk_clone with disk_drop. On the final reference, close the selected volume before releasing the lease. |
| `src/fault.rs` | [`shared/directory_owner.lsrk`](shared/directory_owner.lsrk) | Use directory_new and directory_configure for the Directory builder. Use directory_native to choose the construction branch and retain the web options with their provider. |
| `src/fault.rs` | [`shared/handle_owner.lsrk`](shared/handle_owner.lsrk) | Use handle_open and handle_find for per-generation state. Use handle_charge for peak held bytes and handle_slices for the take-and-reset counter. |
| `src/native/names.rs` | [`shared/made_names.lsrk`](shared/made_names.lsrk) | Use made_add, made_rename and made_remove after successful publication effects. Intern path tokens by fh_same_path. A rename may leave duplicates. |
| `src/native/names.rs` | [`shared/work_counts.lsrk`](shared/work_counts.lsrk) | Use work_start to initialize the eight Work.by rows. Save an fh_tally result with work_put and consume it with work_take. |
| `src/native/names.rs` | [`shared/name_events.lsrk`](shared/name_events.lsrk) | Use event_begin and event_record for the trace and observer queues. The trace takes priority. Use event_take to drain the indicated events and keep NativeOp payloads with faults. |
| `src/native/names.rs` | [`shared/medium.lsrk`](shared/medium.lsrk) | Use medium_find and medium_change for each inode charge and release. Use medium_sync for counted barriers. A pinned inode retains its allocation. |
| `src/native/names.rs` | [`shared/name_latch.lsrk`](shared/name_latch.lsrk) | Use latch_issue before the operation. Use latch_finish for latch and optionally after the host return. Forward a requested failure to Names::fail. |
| `src/fault.rs` | [`shared/fault_trace.lsrk`](shared/fault_trace.lsrk) | Use trace_begin and trace_call for the recorded file operations and injection ordinal. Keep the faults provider responsible for the operation payload. |
| `src/fault.rs` | [`shared/observer.lsrk`](shared/observer.lsrk) | Use observer_bind and observer_take for the scoped callback slot. Call observer_end on return and on scope exit. A nested observation cannot borrow a busy slot. |

### identity

| Rust path | Import | Change at the call site |
|---|---|---|
| `src/native/publication.rs` | [`shared/lease_owner.lsrk`](shared/lease_owner.lsrk) | Use lease_start and lease_advance for the selector and symlink probes, blocking or nonblocking acquisition and Drop. A held lease releases its lock before closing its file. |
| `src/native/kind.rs` | [`shared/work_counts.lsrk`](shared/work_counts.lsrk) | Use work_start to initialize the eight Work.by rows. Save an fh_tally result with work_put and consume it with work_take. |
| `src/native/kind.rs`, `src/native/publication.rs` | [`shared/native_directory.lsrk`](shared/native_directory.lsrk) | Construct NativeDirectory with native_directory. Use native_instrument to install the descriptor limits, exhaustion token and shared trace before opening. |
| `src/native/publication.rs` | [`shared/ancestors.lsrk`](shared/ancestors.lsrk) | Use ancestor_seen and ancestor_queue for collect_ancestors. Intern equivalent paths and pass depth and PathBuf order to the queue. |
| `src/native/kind.rs` | [`shared/header_accept.lsrk`](shared/header_accept.lsrk) | identity/header.lsrk uses header_accept for the checked_header version filter after web decoding. The named predicates select all versions or native versions two through four. Stop at the first matching slot. |

### disk

| Rust path | Import | Change at the call site |
|---|---|---|
| `src/disk.rs` | [`shared/volume_owner.lsrk`](shared/volume_owner.lsrk) | Use volume_blank and volume_register for Volume::blank and the session table. Pair volume_begin and volume_end around a call. Publish the root and head indices with volume_anchor after the last required barrier. |
| `src/disk.rs` | [`shared/lease_owner.lsrk`](shared/lease_owner.lsrk) | Use lease_start and lease_advance for the selector and symlink probes, blocking or nonblocking acquisition and Drop. A held lease releases its lock before closing its file. |
| `src/disk.rs` | [`shared/disk_owner.lsrk`](shared/disk_owner.lsrk) | Use disk_open to bind the format, volume and lease. Pair disk_clone with disk_drop. On the final reference, close the selected volume before releasing the lease. |
| `src/disk.rs` | [`shared/fault_trace.lsrk`](shared/fault_trace.lsrk) | Use trace_begin and trace_call for the recorded file operations and injection ordinal. Keep the faults provider responsible for the operation payload. |
| `src/disk.rs` | [`shared/observer.lsrk`](shared/observer.lsrk) | Use observer_bind and observer_take for the scoped callback slot. Call observer_end on return and on scope exit. A nested observation cannot borrow a busy slot. |
| `src/disk.rs` | [`shared/numbered.lsrk`](shared/numbered.lsrk) | Use numbered_insert, numbered_find and numbered_remove for Legacy.numbers. Apply numbered_resize only after a successful length change. |

### handles

| Rust path | Import | Change at the call site |
|---|---|---|
| `src/native/handles.rs`, `src/native/retire.rs` | [`shared/volume_owner.lsrk`](shared/volume_owner.lsrk) | Use volume_blank and volume_register for Volume::blank and the session table. Pair volume_begin and volume_end around a call. Publish the root and head indices with volume_anchor after the last required barrier. |
| `src/native/handles.rs` | [`shared/failure_text.lsrk`](shared/failure_text.lsrk) | Use failure_save for Names::fail with the two save bits from fh_names_state. Keep separate byte loans for the first error and the stop message. Only failure_reset clears the call error. |
| `src/native/handles.rs`, `src/native/retire.rs` | [`shared/entry_map.lsrk`](shared/entry_map.lsrk) | Replace files.get, insert and remove with entry_find, entry_put and entry_forget over FhEntry. Use entry_truncated after a successful length change. Contents tokens index the run or log owner. |
| `src/native/retire.rs` | [`shared/log_owner.lsrk`](shared/log_owner.lsrk) | Use log_blank or log_loaded at construction. Transition from the scan through log_resume or log_pending and call log_barrier on completion. Keep web stream tokens alive throughout. |
| `src/native/handles.rs` | [`shared/read_trace.lsrk`](shared/read_trace.lsrk) | Use trace_read for Io read counters and extent recording. Call advice_record once per offered set and io_take to sample and reset. |
| `src/native/handles.rs`, `src/native/retire.rs` | [`shared/name_journal.lsrk`](shared/name_journal.lsrk) | Use name_removed after successful unlink and name_barrier on a successful matching directory sync. Use name_held for the outstanding total and name_row for observation. The retirement driver already uses this journal. |
| `src/native/handles.rs`, `src/native/retire.rs` | [`shared/work_counts.lsrk`](shared/work_counts.lsrk) | Use work_start to initialize the eight Work.by rows. Save an fh_tally result with work_put and consume it with work_take. |
| `src/native/handles.rs` | [`shared/use_order.lsrk`](shared/use_order.lsrk) | Use use_place and use_forget for Handles.open in increasing use order. Pass the call boundary to use_victim during each close pass. |
| `src/native/handles.rs` | [`shared/descriptor_owner.lsrk`](shared/descriptor_owner.lsrk) | Use descriptor_close to detach a file and retain its device and inode. Use descriptor_install to validate a reopened descriptor before transferring ownership. |
| `src/native/handles.rs`, `src/native/retire.rs` | [`shared/opening.lsrk`](shared/opening.lsrk) | Use opening_new and opening_request to preserve the selected operation. Call opening_result after each attempt and run descriptor relief only when requested. |
| `src/native/handles.rs` | [`shared/name_latch.lsrk`](shared/name_latch.lsrk) | Use latch_issue before the operation. Use latch_finish for latch and optionally after the host return. Forward a requested failure to Names::fail. |

### log

| Rust path | Import | Change at the call site |
|---|---|---|
| `src/native/log.rs` | [`shared/log_owner.lsrk`](shared/log_owner.lsrk) | Use log_blank or log_loaded at construction. Transition from the scan through log_resume or log_pending and call log_barrier on completion. Keep web stream tokens alive throughout. |
| `src/native/log.rs` | [`shared/segment_map.lsrk`](shared/segment_map.lsrk) | Use segment_find and segment_install for the segment map. Use segment_number for the current or frozen slot. Retire the file returned by segment_drop only when the last reference disappears. |
| `src/native/log.rs` | [`shared/segment_image.lsrk`](shared/segment_image.lsrk) | Call image_resize for repair truncation or zero extension with one byte arena and record range table per segment. Keep published log bytes separate. |

### segments

| Rust path | Import | Change at the call site |
|---|---|---|
| `src/native/segments.rs` | [`shared/volume_owner.lsrk`](shared/volume_owner.lsrk) | Use volume_blank and volume_register for Volume::blank and the session table. Pair volume_begin and volume_end around a call. Publish the root and head indices with volume_anchor after the last required barrier. |
| `src/native/segments.rs` | [`shared/entry_map.lsrk`](shared/entry_map.lsrk) | Replace files.get, insert and remove with entry_find, entry_put and entry_forget over FhEntry. Use entry_truncated after a successful length change. Contents tokens index the run or log owner. |
| `src/native/segments.rs` | [`shared/log_owner.lsrk`](shared/log_owner.lsrk) | Use log_blank or log_loaded at construction. Transition from the scan through log_resume or log_pending and call log_barrier on completion. Keep web stream tokens alive throughout. |
| `src/native/segments.rs` | [`shared/fill_owner.lsrk`](shared/fill_owner.lsrk) | Use fill_admitted and fill_schedule for the eligibility and due bits. Apply fill_written after the successful barrier and fill_finish after the optional resize. |
| `src/native/segments.rs` | [`shared/name_journal.lsrk`](shared/name_journal.lsrk) | Use name_removed after successful unlink and name_barrier on a successful matching directory sync. Use name_held for the outstanding total and name_row for observation. The retirement driver already uses this journal. |
| `src/native/segments.rs` | [`shared/segment_map.lsrk`](shared/segment_map.lsrk) | Use segment_find and segment_install for the segment map. Use segment_number for the current or frozen slot. Retire the file returned by segment_drop only when the last reference disappears. |
| `src/native/segments.rs` | [`shared/descriptor_owner.lsrk`](shared/descriptor_owner.lsrk) | Use descriptor_close to detach a file and retain its device and inode. Use descriptor_install to validate a reopened descriptor before transferring ownership. |
| `src/native/segments.rs` | [`shared/slot_map.lsrk`](shared/slot_map.lsrk) | Initialize root and head arrays with slots_start. Publish a completed write with slot_record and use slot_latest for the newest image. The web codec owns the immutable images. |
| `src/native/segments.rs` | [`shared/pending.lsrk`](shared/pending.lsrk) | Use pending_insert, pending_find and pending_remove for file numbers waiting for their first write. Keep the set ordered independently of the file table. |
| `src/native/segments.rs` | [`shared/segment_image.lsrk`](shared/segment_image.lsrk) | Call image_resize for repair truncation or zero extension with one byte arena and record range table per segment. Keep published log bytes separate. |
| `src/native/segments.rs` | [`shared/log_call.lsrk`](shared/log_call.lsrk) | Use log_call after borrowing the descriptor in Volume::with_log. Reject a non-log before arming. Dispatch the selected cover, segment or append operation. |

### recovery

| Rust path | Import | Change at the call site |
|---|---|---|
| `src/native/heads.rs`, `src/native/open.rs` | [`shared/volume_owner.lsrk`](shared/volume_owner.lsrk) | Use volume_blank and volume_register for Volume::blank and the session table. Pair volume_begin and volume_end around a call. Publish the root and head indices with volume_anchor after the last required barrier. |
| `src/native/open.rs` | [`shared/failure_text.lsrk`](shared/failure_text.lsrk) | Use failure_save for Names::fail with the two save bits from fh_names_state. Keep separate byte loans for the first error and the stop message. Only failure_reset clears the call error. |
| `src/native/open.rs` | [`shared/entry_map.lsrk`](shared/entry_map.lsrk) | Replace files.get, insert and remove with entry_find, entry_put and entry_forget over FhEntry. Use entry_truncated after a successful length change. Contents tokens index the run or log owner. |
| `src/native/open.rs` | [`shared/log_owner.lsrk`](shared/log_owner.lsrk) | Use log_blank or log_loaded at construction. Transition from the scan through log_resume or log_pending and call log_barrier on completion. Keep web stream tokens alive throughout. |
| `src/native/open.rs` | [`shared/name_journal.lsrk`](shared/name_journal.lsrk) | Use name_removed after successful unlink and name_barrier on a successful matching directory sync. Use name_held for the outstanding total and name_row for observation. The retirement driver already uses this journal. |
| `src/native/open.rs` | [`shared/segment_map.lsrk`](shared/segment_map.lsrk) | Use segment_find and segment_install for the segment map. Use segment_number for the current or frozen slot. Retire the file returned by segment_drop only when the last reference disappears. |
| `src/native/open.rs` | [`shared/work_counts.lsrk`](shared/work_counts.lsrk) | Use work_start to initialize the eight Work.by rows. Save an fh_tally result with work_put and consume it with work_take. |
| `src/native/heads.rs`, `src/native/open.rs` | [`shared/slot_map.lsrk`](shared/slot_map.lsrk) | Initialize root and head arrays with slots_start. Publish a completed write with slot_record and use slot_latest for the newest image. The web codec owns the immutable images. |
| `src/native/heads.rs`, `src/native/open.rs` | [`shared/resolution.lsrk`](shared/resolution.lsrk) | Use resolve_class to capture the two indices and layout. Use resolve_take to borrow them during publication and resolve_complete to restore the class on failure. |
| `src/native/open.rs` | [`shared/segment_image.lsrk`](shared/segment_image.lsrk) | Call image_resize for repair truncation or zero extension with one byte arena and record range table per segment. Keep published log bytes separate. |

### fill

| Rust path | Import | Change at the call site |
|---|---|---|
| `src/native/fill.rs`, `src/native/witness.rs` | [`shared/volume_owner.lsrk`](shared/volume_owner.lsrk) | Use volume_blank and volume_register for Volume::blank and the session table. Pair volume_begin and volume_end around a call. Publish the root and head indices with volume_anchor after the last required barrier. |
| `src/native/fill.rs`, `src/native/witness.rs` | [`shared/entry_map.lsrk`](shared/entry_map.lsrk) | Replace files.get, insert and remove with entry_find, entry_put and entry_forget over FhEntry. Use entry_truncated after a successful length change. Contents tokens index the run or log owner. |
| `src/native/fill.rs`, `src/native/witness.rs` | [`shared/log_owner.lsrk`](shared/log_owner.lsrk) | Use log_blank or log_loaded at construction. Transition from the scan through log_resume or log_pending and call log_barrier on completion. Keep web stream tokens alive throughout. |
| `src/native/fill.rs` | [`shared/fill_owner.lsrk`](shared/fill_owner.lsrk) | Use fill_admitted and fill_schedule for the eligibility and due bits. Apply fill_written after the successful barrier and fill_finish after the optional resize. |
| `src/native/witness.rs` | [`shared/name_journal.lsrk`](shared/name_journal.lsrk) | Use name_removed after successful unlink and name_barrier on a successful matching directory sync. Use name_held for the outstanding total and name_row for observation. The retirement driver already uses this journal. |
| `src/native/witness.rs` | [`shared/segment_map.lsrk`](shared/segment_map.lsrk) | Use segment_find and segment_install for the segment map. Use segment_number for the current or frozen slot. Retire the file returned by segment_drop only when the last reference disappears. |
| `src/native/fill.rs`, `src/native/witness.rs` | [`shared/descriptor_owner.lsrk`](shared/descriptor_owner.lsrk) | Use descriptor_close to detach a file and retain its device and inode. Use descriptor_install to validate a reopened descriptor before transferring ownership. |
| `src/native/witness.rs` | [`shared/window.lsrk`](shared/window.lsrk) | Use witness_observe to open or reset the debt window. Pass the previous debt to the deadline calculation and charge a successful payment with witness_complete. |
| `src/native/witness.rs` | [`shared/pending.lsrk`](shared/pending.lsrk) | Use pending_insert, pending_find and pending_remove for file numbers waiting for their first write. Keep the set ordered independently of the file table. |
| `src/native/fill.rs` | [`shared/name_latch.lsrk`](shared/name_latch.lsrk) | Use latch_issue before the operation. Use latch_finish for latch and optionally after the host return. Forward a requested failure to Names::fail. |

### volume

| Rust path | Import | Change at the call site |
|---|---|---|
| `src/native/volume.rs` | [`shared/volume_owner.lsrk`](shared/volume_owner.lsrk) | Use volume_blank and volume_register for Volume::blank and the session table. Pair volume_begin and volume_end around a call. Publish the root and head indices with volume_anchor after the last required barrier. |
| `src/native/volume.rs` | [`shared/lease_owner.lsrk`](shared/lease_owner.lsrk) | Use lease_start and lease_advance for the selector and symlink probes, blocking or nonblocking acquisition and Drop. A held lease releases its lock before closing its file. |
| `src/native/volume.rs` | [`shared/failure_text.lsrk`](shared/failure_text.lsrk) | Use failure_save for Names::fail with the two save bits from fh_names_state. Keep separate byte loans for the first error and the stop message. Only failure_reset clears the call error. |
| `src/native/volume.rs` | [`shared/entry_map.lsrk`](shared/entry_map.lsrk) | Replace files.get, insert and remove with entry_find, entry_put and entry_forget over FhEntry. Use entry_truncated after a successful length change. Contents tokens index the run or log owner. |
| `src/native/volume.rs` | [`shared/log_owner.lsrk`](shared/log_owner.lsrk) | Use log_blank or log_loaded at construction. Transition from the scan through log_resume or log_pending and call log_barrier on completion. Keep web stream tokens alive throughout. |
| `src/native/volume.rs` | [`shared/read_trace.lsrk`](shared/read_trace.lsrk) | Use trace_read for Io read counters and extent recording. Call advice_record once per offered set and io_take to sample and reset. |
| `src/native/volume.rs` | [`shared/fill_owner.lsrk`](shared/fill_owner.lsrk) | Use fill_admitted and fill_schedule for the eligibility and due bits. Apply fill_written after the successful barrier and fill_finish after the optional resize. |
| `src/native/volume.rs` | [`shared/name_journal.lsrk`](shared/name_journal.lsrk) | Use name_removed after successful unlink and name_barrier on a successful matching directory sync. Use name_held for the outstanding total and name_row for observation. The retirement driver already uses this journal. |
| `src/native/volume.rs` | [`shared/made_names.lsrk`](shared/made_names.lsrk) | Use made_add, made_rename and made_remove after successful publication effects. Intern path tokens by fh_same_path. A rename may leave duplicates. |
| `src/native/volume.rs` | [`shared/segment_map.lsrk`](shared/segment_map.lsrk) | Use segment_find and segment_install for the segment map. Use segment_number for the current or frozen slot. Retire the file returned by segment_drop only when the last reference disappears. |
| `src/native/volume.rs` | [`shared/use_order.lsrk`](shared/use_order.lsrk) | Use use_place and use_forget for Handles.open in increasing use order. Pass the call boundary to use_victim during each close pass. |
| `src/native/volume.rs` | [`shared/descriptor_owner.lsrk`](shared/descriptor_owner.lsrk) | Use descriptor_close to detach a file and retain its device and inode. Use descriptor_install to validate a reopened descriptor before transferring ownership. |
| `src/native/volume.rs` | [`shared/window.lsrk`](shared/window.lsrk) | Use witness_observe to open or reset the debt window. Pass the previous debt to the deadline calculation and charge a successful payment with witness_complete. |
| `src/native/volume.rs` | [`shared/slot_map.lsrk`](shared/slot_map.lsrk) | Initialize root and head arrays with slots_start. Publish a completed write with slot_record and use slot_latest for the newest image. The web codec owns the immutable images. |
| `src/native/volume.rs` | [`shared/manifests.lsrk`](shared/manifests.lsrk) | Use manifest_write to stage an immutable byte range and manifest_read to copy it back. Use manifest_show to replace both visible slots with one generation. |
| `src/native/volume.rs` | [`shared/pending.lsrk`](shared/pending.lsrk) | Use pending_insert, pending_find and pending_remove for file numbers waiting for their first write. Keep the set ordered independently of the file table. |
| `src/native/volume.rs` | [`shared/resolution.lsrk`](shared/resolution.lsrk) | Use resolve_class to capture the two indices and layout. Use resolve_take to borrow them during publication and resolve_complete to restore the class on failure. |
| `src/native/volume.rs` | [`shared/opening.lsrk`](shared/opening.lsrk) | Use opening_new and opening_request to preserve the selected operation. Call opening_result after each attempt and run descriptor relief only when requested. |
| `src/native/volume.rs` | [`shared/uncovered.lsrk`](shared/uncovered.lsrk) | Use uncovered_insert and uncovered_remove for staged names. Use uncovered_sync to clear the set only on a successful covering barrier. |
| `src/native/volume.rs` | [`shared/unheaded.lsrk`](shared/unheaded.lsrk) | Use unheaded_insert and unheaded_find to retain the run classification until the first header lands. Then call unheaded_remove. |

### native

| Rust path | Import | Change at the call site |
|---|---|---|
| `src/native/mod.rs` | [`shared/volume_owner.lsrk`](shared/volume_owner.lsrk) | Use volume_blank and volume_register for Volume::blank and the session table. Pair volume_begin and volume_end around a call. Publish the root and head indices with volume_anchor after the last required barrier. |
| `src/native/mod.rs` | [`shared/lease_owner.lsrk`](shared/lease_owner.lsrk) | Use lease_start and lease_advance for the selector and symlink probes, blocking or nonblocking acquisition and Drop. A held lease releases its lock before closing its file. |
| `src/native/mod.rs` | [`shared/failure_text.lsrk`](shared/failure_text.lsrk) | Use failure_save for Names::fail with the two save bits from fh_names_state. Keep separate byte loans for the first error and the stop message. Only failure_reset clears the call error. |
| `src/native/mod.rs` | [`shared/disk_owner.lsrk`](shared/disk_owner.lsrk) | Use disk_open to bind the format, volume and lease. Pair disk_clone with disk_drop. On the final reference, close the selected volume before releasing the lease. |
| `src/native/mod.rs` | [`shared/directory_owner.lsrk`](shared/directory_owner.lsrk) | Use directory_new and directory_configure for the Directory builder. Use directory_native to choose the construction branch and retain the web options with their provider. |
| `src/native/mod.rs` | [`shared/handle_owner.lsrk`](shared/handle_owner.lsrk) | Use handle_open and handle_find for per-generation state. Use handle_charge for peak held bytes and handle_slices for the take-and-reset counter. |
| `src/native/mod.rs` | [`shared/made_names.lsrk`](shared/made_names.lsrk) | Use made_add, made_rename and made_remove after successful publication effects. Intern path tokens by fh_same_path. A rename may leave duplicates. |
| `src/native/mod.rs` | [`shared/work_counts.lsrk`](shared/work_counts.lsrk) | Use work_start to initialize the eight Work.by rows. Save an fh_tally result with work_put and consume it with work_take. |
| `src/native/mod.rs` | [`shared/use_order.lsrk`](shared/use_order.lsrk) | Use use_place and use_forget for Handles.open in increasing use order. Pass the call boundary to use_victim during each close pass. |
| `src/native/mod.rs` | [`shared/inspect.lsrk`](shared/inspect.lsrk) | Use inspect_begin and inspect_next for OpenReader::inspect. Dispatch the selected lookup and feed back each range visitor decision. Settle every successful begin even after lookup failure. |
| `src/native/mod.rs` | [`shared/native_directory.lsrk`](shared/native_directory.lsrk) | Construct NativeDirectory with native_directory. Use native_instrument to install the descriptor limits, exhaustion token and shared trace before opening. |
| `src/native/mod.rs` | [`shared/manifests.lsrk`](shared/manifests.lsrk) | Use manifest_write to stage an immutable byte range and manifest_read to copy it back. Use manifest_show to replace both visible slots with one generation. |
| `src/native/mod.rs` | [`shared/name_events.lsrk`](shared/name_events.lsrk) | Use event_begin and event_record for the trace and observer queues. The trace takes priority. Use event_take to drain the indicated events and keep NativeOp payloads with faults. |
| `src/native/mod.rs` | [`shared/admission.lsrk`](shared/admission.lsrk) | Use admission_empty for the initial creation decision and admission_read after the guarded reread. Pass a sync refusal to admission_synced and keep the API batch with its provider. |
| `src/native/mod.rs` | [`shared/medium.lsrk`](shared/medium.lsrk) | Use medium_find and medium_change for each inode charge and release. Use medium_sync for counted barriers. A pinned inode retains its allocation. |
| `src/native/mod.rs` | [`shared/ancestors.lsrk`](shared/ancestors.lsrk) | Use ancestor_seen and ancestor_queue for collect_ancestors. Intern equivalent paths and pass depth and PathBuf order to the queue. |

### store

| Rust path | Import | Change at the call site |
|---|---|---|
| `src/lib.rs` | [`shared/read_trace.lsrk`](shared/read_trace.lsrk) | Use trace_read for Io read counters and extent recording. Call advice_record once per offered set and io_take to sample and reset. |
| `src/lib.rs` | [`shared/disk_owner.lsrk`](shared/disk_owner.lsrk) | Use disk_open to bind the format, volume and lease. Pair disk_clone with disk_drop. On the final reference, close the selected volume before releasing the lease. |
| `src/lib.rs` | [`shared/fill_owner.lsrk`](shared/fill_owner.lsrk) | Use fill_admitted and fill_schedule for the eligibility and due bits. Apply fill_written after the successful barrier and fill_finish after the optional resize. |
| `src/lib.rs` | [`shared/directory_owner.lsrk`](shared/directory_owner.lsrk) | Use directory_new and directory_configure for the Directory builder. Use directory_native to choose the construction branch and retain the web options with their provider. |
| `src/lib.rs` | [`shared/handle_owner.lsrk`](shared/handle_owner.lsrk) | Use handle_open and handle_find for per-generation state. Use handle_charge for peak held bytes and handle_slices for the take-and-reset counter. |
| `src/lib.rs` | [`shared/inspect.lsrk`](shared/inspect.lsrk) | Use inspect_begin and inspect_next for OpenReader::inspect. Dispatch the selected lookup and feed back each range visitor decision. Settle every successful begin even after lookup failure. |
| `src/lib.rs` | [`shared/native_directory.lsrk`](shared/native_directory.lsrk) | Construct NativeDirectory with native_directory. Use native_instrument to install the descriptor limits, exhaustion token and shared trace before opening. |
| `src/lib.rs` | [`shared/window.lsrk`](shared/window.lsrk) | Use witness_observe to open or reset the debt window. Pass the previous debt to the deadline calculation and charge a successful payment with witness_complete. |
| `src/lib.rs` | [`shared/admission.lsrk`](shared/admission.lsrk) | Use admission_empty for the initial creation decision and admission_read after the guarded reread. Pass a sync refusal to admission_synced and keep the API batch with its provider. |
| `src/lib.rs` | [`shared/made_files.lsrk`](shared/made_files.lsrk) | Use made_file for newly created numbers and made_synced for the release point. On Drop repeat made_next through the end sentinel, including after cleanup errors. |
| `src/lib.rs` | [`shared/service_cells.lsrk`](shared/service_cells.lsrk) | Use cells_open to bind the service state and request. Publish an accepted batch with cells_measure and an attempted service transition with cells_service, even on refusal. |

### probes

| Rust path | Import | Change at the call site |
|---|---|---|
| `powercut/guest.rs` | [`shared/directory_owner.lsrk`](shared/directory_owner.lsrk) | Use directory_new and directory_configure for the Directory builder. Use directory_native to choose the construction branch and retain the web options with their provider. |
| `powercut/guest.rs` | [`shared/handle_owner.lsrk`](shared/handle_owner.lsrk) | Use handle_open and handle_find for per-generation state. Use handle_charge for peak held bytes and handle_slices for the take-and-reset counter. |
| `powercut/guest.rs` | [`shared/inspect.lsrk`](shared/inspect.lsrk) | Use inspect_begin and inspect_next for OpenReader::inspect. Dispatch the selected lookup and feed back each range visitor decision. Settle every successful begin even after lookup failure. |
| `powercut/guest.rs` | [`shared/name_events.lsrk`](shared/name_events.lsrk) | Use event_begin and event_record for the trace and observer queues. The trace takes priority. Use event_take to drain the indicated events and keep NativeOp payloads with faults. |
| `powercut/guest.rs`, `powercut/ledger.rs` | [`shared/book.lsrk`](shared/book.lsrk) | Use recording_empty, record_action and record_ack for the action sequence and acknowledged prefix. Keep edits in a companion FhEdit arena and retain an unconfirmed last action across cuts. |
| `powercut/guest.rs`, `powercut/ledger.rs` | [`shared/recovered_rows.lsrk`](shared/recovered_rows.lsrk) | Use rows_apply for ordered inserts, replacements and deletes. Use rows_equal for the big-endian key and repeated value bytes returned by the guest scan. |
| `powercut/guest.rs` | [`shared/guest.lsrk`](shared/guest.lsrk) | Use guest_open to bind the decoded command and guest_draw to advance its seed. Drive guest_receipt once per write, flush and recorder reply. |
