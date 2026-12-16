# Stable file-host K interfaces

Import named declarations from their defining modules. Stage the listed
siblings with the unchanged `types.lsrk` at the crate root. See
`oracle/links.py` for the copy rule. An arena is borrowed only inside one
K invocation. For an owner kept across host requests, retain its returned
record and the initialized bytes it indexes. A false result preserves the
owner unless specified otherwise. Never reconstruct state from file names.

## Directory sessions

* `shared/name_session.lsrk` exports `NameSession`, `names_open`,
  `names_find`, `names_insert` and `names_publish`. A session binds a
  directory token to one `FhNames` control and one `NameJournal`. The
  lookup miss is the current arena length. Insert rejects duplicate tokens.
  Publish checks both the token and a previously latched stop.
* `shared/name_journal.lsrk` exports `NameJournal`, `NameRow`,
  `name_journal`, `name_row`, `name_held`, `name_removed` and
  `name_barrier`. Keep rows in removal order. Row bounds select the raw
  Unix path from the session's byte loan. Four outstanding names are
  allowed normally, five under the fifth-unlink seed. The journal counts
  other syncs separately from syncs made by retirement.
* `shared/name_ops.lsrk` exports `NameJob`, `name_next`, `name_event`.
  A new job starts at op zero. Use the kind and effect tags documented
  there. Assign the returned op to the frame before resuming. Supply
  one successful completion per call. On I/O refusal discard only the
  frame. On op 1 grow the loan to `required` and preserve its prefix.
  An external directory sync is reported only after it succeeds.

Import nested records directly, including `FhNames` from `types.lsrk`.
The executable bridge in `handles/directory.lsrk` sets the next operation
and compares paths by Unix components. Its Rust driver keeps the returned
ABI data opaque between calls. The remaining native directory code has
not yet adopted the entire session table.

## Shared modules by adoption priority

The modules below provide the listed operations. For a type imported from
`types.lsrk`, use that same declaration at every call site. Tokens for the
API, web, faults and other providers are opaque to file-host. A miss in a
numbered map returns u32::MAX as an index. File numbers themselves can
use the full u32 range. Keep the companion arena with its owner.

### native::Volume

[`shared/volume_owner.lsrk`](shared/volume_owner.lsrk) exports `VolumeSession`, `volume_blank`, `volume_find`, `volume_register`, `volume_begin`, `volume_end`, `volume_anchor`.

Use volume_blank and volume_register for Volume::blank and the session table. Pair volume_begin and volume_end around a call. Publish the root and head indices with volume_anchor after the last required barrier.

### Lease

[`shared/lease_owner.lsrk`](shared/lease_owner.lsrk) exports `LeaseState`, `lease_start`, `lease_advance`, `lease_find`.

Use lease_start and lease_advance for the selector and symlink probes, blocking or nonblocking acquisition and Drop. A held lease releases its lock before closing its file.

### Names.failed and stopped

[`shared/failure_text.lsrk`](shared/failure_text.lsrk) exports `FailureText`, `failure_empty`, `failure_save`, `failure_reset`.

Use failure_save for Names::fail with the two save bits from fh_names_state. Keep separate byte loans for the first error and the stop message. Only failure_reset clears the call error.

### Volume.files (Entry and Contents)

[`shared/entry_map.lsrk`](shared/entry_map.lsrk) exports `entry_find`, `entry_put`, `entry_forget`, `entry_truncated`.

Replace files.get, insert and remove with entry_find, entry_put and entry_forget over FhEntry. Use entry_truncated after a successful length change. Contents tokens index the run or log owner.

### Log (including Tail and Chained)

[`shared/log_owner.lsrk`](shared/log_owner.lsrk) exports `LogOwner`, `log_blank`, `log_loaded`, `log_resume`, `log_pending`, `log_barrier`.

Use log_blank or log_loaded at construction. Transition from the scan through log_resume or log_pending and call log_barrier on completion. Keep web stream tokens alive throughout.

### Io and ReadTrace

[`shared/read_trace.lsrk`](shared/read_trace.lsrk) exports `AdviceCall`, `advice_record`, `trace_read`, `io_empty`, `io_take`.

Use trace_read for Io read counters and extent recording. Call advice_record once per offered set and io_take to sample and reset.

### Disk (Legacy or Native)

[`shared/disk_owner.lsrk`](shared/disk_owner.lsrk) exports `disk_open`, `disk_clone`, `disk_drop`, `disk_empty`.

Use disk_open to bind the format, volume and lease. Pair disk_clone with disk_drop. On the final reference, close the selected volume before releasing the lease.

### Fill

[`shared/fill_owner.lsrk`](shared/fill_owner.lsrk) exports `fill_new`, `fill_admitted`, `fill_schedule`, `fill_written`, `fill_finish`.

Use fill_admitted and fill_schedule for the eligibility and due bits. Apply fill_written after the successful barrier and fill_finish after the optional resize.

### Directory

[`shared/directory_owner.lsrk`](shared/directory_owner.lsrk) exports `directory_new`, `directory_configure`, `directory_native`.

Use directory_new and directory_configure for the Directory builder. Use directory_native to choose the construction branch and retain the web options with their provider.

### Handle

[`shared/handle_owner.lsrk`](shared/handle_owner.lsrk) exports `handle_open`, `handle_find`, `handle_charge`, `handle_slices`.

Use handle_open and handle_find for per-generation state. Use handle_charge for peak held bytes and handle_slices for the take-and-reset counter.

### Names.made

[`shared/made_names.lsrk`](shared/made_names.lsrk) exports `made_add`, `made_rename`, `made_remove`.

Use made_add, made_rename and made_remove after successful publication effects. Intern path tokens by fh_same_path. A rename may leave duplicates.

### Volume.segs (Seg)

[`shared/segment_map.lsrk`](shared/segment_map.lsrk) exports `NumberedSegment`, `segment_find`, `segment_install`, `segment_number`, `segment_drop`.

Use segment_find and segment_install for the segment map. Use segment_number for the current or frozen slot. Retire the file returned by segment_drop only when the last reference disappears.

### Work.by

[`shared/work_counts.lsrk`](shared/work_counts.lsrk) exports `work_empty`, `work_start`, `work_put`, `work_take`.

Use work_start to initialize the eight Work.by rows. Save an fh_tally result with work_put and consume it with work_take.

### Handles.open

[`shared/use_order.lsrk`](shared/use_order.lsrk) exports `FileUse`, `use_forget`, `use_place`, `use_victim`.

Use use_place and use_forget for Handles.open in increasing use order. Pass the call boundary to use_victim during each close pass.

### Descriptor

[`shared/descriptor_owner.lsrk`](shared/descriptor_owner.lsrk) exports `descriptor_new`, `descriptor_close`, `descriptor_install`.

Use descriptor_close to detach a file and retain its device and inode. Use descriptor_install to validate a reopened descriptor before transferring ownership.

### OpenReader and range visitor

[`shared/inspect.lsrk`](shared/inspect.lsrk) exports `Inspection`, `inspect_begin`, `inspect_next`.

Use inspect_begin and inspect_next for OpenReader::inspect. Dispatch the selected lookup and feed back each range visitor decision. Settle every successful begin even after lookup failure.

### NativeDirectory

[`shared/native_directory.lsrk`](shared/native_directory.lsrk) exports `native_directory`, `native_instrument`.

Construct NativeDirectory with native_directory. Use native_instrument to install the descriptor limits, exhaustion token and shared trace before opening.

### Witness.window

[`shared/window.lsrk`](shared/window.lsrk) exports `witness_new`, `witness_observe`, `witness_complete`.

Use witness_observe to open or reset the debt window. Pass the previous debt to the deadline calculation and charge a successful payment with witness_complete.

### Volume.roots and heads

[`shared/slot_map.lsrk`](shared/slot_map.lsrk) exports `SlotImage`, `slots_start`, `slot_record`, `slot_latest`.

Initialize root and head arrays with slots_start. Publish a completed write with slot_record and use slot_latest for the newest image. The web codec owns the immutable images.

### Volume.manifests

[`shared/manifests.lsrk`](shared/manifests.lsrk) exports `ManifestPair`, `manifest_empty`, `manifest_write`, `manifest_show`, `manifest_read`.

Use manifest_write to stage an immutable byte range and manifest_read to copy it back. Use manifest_show to replace both visible slots with one generation.

### Names.events and trace

[`shared/name_events.lsrk`](shared/name_events.lsrk) exports `EventLog`, `event_begin`, `event_record`, `event_take`.

Use event_begin and event_record for the trace and observer queues. The trace takes priority. Use event_take to drain the indicated events and keep NativeOp payloads with faults.

### Volume.pending

[`shared/pending.lsrk`](shared/pending.lsrk) exports `pending_find`, `pending_insert`, `pending_remove`.

Use pending_insert, pending_find and pending_remove for file numbers waiting for their first write. Keep the set ordered independently of the file table.

### open_next_when admission

[`shared/admission.lsrk`](shared/admission.lsrk) exports `AdmissionCall`, `admission_begin`, `admission_empty`, `admission_read`, `admission_synced`.

Use admission_empty for the initial creation decision and admission_read after the guarded reread. Pass a sync refusal to admission_synced and keep the API batch with its provider.

### Resolution

[`shared/resolution.lsrk`](shared/resolution.lsrk) exports `PendingClass`, `resolve_class`, `resolve_take`, `resolve_complete`.

Use resolve_class to capture the two indices and layout. Use resolve_take to borrow them during publication and resolve_complete to restore the class on failure.

### Volume.opening

[`shared/opening.lsrk`](shared/opening.lsrk) exports `Opening`, `opening_new`, `opening_request`, `opening_result`.

Use opening_new and opening_request to preserve the selected operation. Call opening_result after each attempt and run descriptor relief only when requested.

### Medium

[`shared/medium.lsrk`](shared/medium.lsrk) exports `Instrument`, `Charge`, `medium_sync`, `medium_find`, `medium_change`.

Use medium_find and medium_change for each inode charge and release. Use medium_sync for counted barriers. A pinned inode retains its allocation.

### publication pending and seen paths

[`shared/ancestors.lsrk`](shared/ancestors.lsrk) exports `Ancestor`, `ancestor_seen`, `ancestor_queue`.

Use ancestor_seen and ancestor_queue for collect_ancestors. Intern equivalent paths and pass depth and PathBuf order to the queue.

### Seg.image and repair

[`shared/segment_image.lsrk`](shared/segment_image.lsrk) exports `image_resize`.

Call image_resize for repair truncation or zero extension with one byte arena and record range table per segment. Keep published log bytes separate.

### Volume.uncovered

[`shared/uncovered.lsrk`](shared/uncovered.lsrk) exports `uncovered_find`, `uncovered_insert`, `uncovered_remove`, `uncovered_sync`.

Use uncovered_insert and uncovered_remove for staged names. Use uncovered_sync to clear the set only on a successful covering barrier.

### Volume.unheaded

[`shared/unheaded.lsrk`](shared/unheaded.lsrk) exports `RunHeader`, `unheaded_find`, `unheaded_insert`, `unheaded_remove`.

Use unheaded_insert and unheaded_find to retain the run classification until the first header lands. Then call unheaded_remove.

### Names.latch and optionally

[`shared/name_latch.lsrk`](shared/name_latch.lsrk) exports `latch_issue`, `latch_finish`.

Use latch_issue before the operation. Use latch_finish for latch and optionally after the host return. Forward a requested failure to Names::fail.

### Fault.trace

[`shared/fault_trace.lsrk`](shared/fault_trace.lsrk) exports `trace_begin`, `trace_call`.

Use trace_begin and trace_call for the recorded file operations and injection ordinal. Keep the faults provider responsible for the operation payload.

### Observer

[`shared/observer.lsrk`](shared/observer.lsrk) exports `ObserverSlot`, `observer_empty`, `observer_bind`, `observer_take`, `observer_end`.

Use observer_bind and observer_take for the scoped callback slot. Call observer_end on return and on scope exit. A nested observation cannot borrow a busy slot.

### Made

[`shared/made_files.lsrk`](shared/made_files.lsrk) exports `MadeFiles`, `made_file`, `made_synced`, `made_next`.

Use made_file for newly created numbers and made_synced for the release point. On Drop repeat made_next through the end sentinel, including after cleanup errors.

### Service and Request cells

[`shared/service_cells.lsrk`](shared/service_cells.lsrk) exports `ServiceCells`, `cells_open`, `cells_measure`, `cells_service`.

Use cells_open to bind the service state and request. Publish an accepted batch with cells_measure and an attempted service transition with cells_service, even on refusal.

### Ledger.actions (Action and Edit)

[`shared/book.lsrk`](shared/book.lsrk) exports `Recording`, `recording_empty`, `record_action`, `record_ack`.

Use recording_empty, record_action and record_ack for the action sequence and acknowledged prefix. Keep edits in a companion FhEdit arena and retain an unconfirmed last action across cuts.

### Rows

[`shared/recovered_rows.lsrk`](shared/recovered_rows.lsrk) exports `rows_apply`, `rows_equal`.

Use rows_apply for ordered inserts, replacements and deletes. Use rows_equal for the big-endian key and repeated value bytes returned by the guest scan.

### Legacy.numbers (Numbered)

[`shared/numbered.lsrk`](shared/numbered.lsrk) exports `numbered_find`, `numbered_insert`, `numbered_remove`, `numbered_resize`.

Use numbered_insert, numbered_find and numbered_remove for Legacy.numbers. Apply numbered_resize only after a successful length change.

### guest command and receipt

[`shared/guest.lsrk`](shared/guest.lsrk) exports `GuestCommand`, `guest_open`, `guest_draw`, `guest_receipt`.

Use guest_open to bind the decoded command and guest_draw to advance its seed. Drive guest_receipt once per write, flush and recorder reply.

### Volume.with_log

[`shared/log_call.lsrk`](shared/log_call.lsrk) exports `log_call`.

Use log_call after borrowing the descriptor in Volume::with_log. Reject a non-log before arming. Dispatch the selected cover, segment or append operation.

### checked_header accept

[`shared/header_accept.lsrk`](shared/header_accept.lsrk) exports `header_accept`.

identity/header.lsrk uses header_accept for the checked_header version filter after web decoding. The named predicates select all versions or native versions two through four. Stop at the first matching slot.

## Slots file size

* `shared/sw_length.lsrk` exports `sw_slots_length` from the web provider.
  The single operation and three constants come verbatim from
  vendor/web/types.lsrk and vendor/web/A/{format,heads}.lsrk. The
  standalone volume check and the joined check compare every byte of
  these declarations. A supported length returns zero. The previous
  layout returns 65536 plus the version. Other sizes return 131083.

## Numbered store maintenance

* `shared/wh_rate.lsrk` is the unmodified web-host provider. `wh_rate`
  returns the price per byte for the supplied store size. The store
  and combined checks compare the complete module with
  vendor/web-host/rate.lsrk.

* Store joins [the web-host ledger](vendor/web-host/debt.lsrk) with
  [web types](vendor/web/types.lsrk) and the API entry-header constant.
  `wh_entry` accumulates one final batch entry. `wh_share` takes the
  larger of its two proportions. `wh_debt` updates the caller's 14
  words on open, commit, refusal, range and payment. `wh_query`
  borrows those same words. File-host uses the production seed.
  No ledger slice remains live between calls.
