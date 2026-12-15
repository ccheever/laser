# Partition writer

Experimental port of exact-partition-writer. Shipping code remains in Rust.
This is the interface plan. See coverage.csv for what has actually run.
K calls use the pw_ prefix. An opaque mutable word slice belongs to one
writer or inbox, never to its clients. Zero starts a session. The driver
lends disjoint typed payload slots and transfers ownership only on the
action returned by K. Capabilities and callbacks need no representation in
K other than slot identity. Byte totals and epochs are u64. Slot numbers
and lengths are u32. A trap invalidates unpublished state and its charge.

| Public Rust surface | K counterpart and owner |
|---|---|
| OriginLinks, ProjectedOrigin | Collection reexports. The immutable descriptor owns projection links. |
| Partition { schema, app_id, name, origin_links } | select and launch borrow catalog and names, retain the chosen IDs for one writer. |
| Posted::Origin, Answer::Origin | post and step transfer the operation, capability and result in a single slot. |
| Refused { Store, Partition, Origin, ReadLimit, Full, Ended, MigrationRequired, SourceMigrationRequired, NotServed }, Display | status and message. K chooses the refusal. Nested diagnostics belong to the dependency. |
| READ_LIMIT, SLICES | PW_READ_LIMIT, PW_SLICES. K charges each busy edit for its own slices. |
| Step { Answered, Ran, Owed, Waiting, Idle } | step returns the publication or wait decision and retains pending work. |
| PostRefused { why, work }, NotPosted | post rejection returns ownership to the poster. |
| Writer::launch, epoch, fenced, reopen, close | launch, epoch, fenced, reopen, close. A single owner claims the epoch after admission and releases the handle on fence or close. |
| Writer::post, step, replaced_read | post, step, retired. K owns open priority, read retirement, edit retry, served grants, waits and reconciliation. |
| paged, PageCommit, PageAck | Door reexports. advance and ack consume checkpoint metadata and publish the authoritative head. |
| PageRefusal { Writer, Store, DifferentRows }, From, Display | page_error and message preserve the distinction between writer and storage failures. |
| PagedWriter::launch, read, post_page, maintain, close | launch, page, advance, close. One paged owner retains attempt identity and liveness through recovery. Collection owns staged rows and the durable checkpoint. |
| PagedWriter::answer | door checks opening, name and cut before a read or commit. |
| Start { directory, path, schema, origin_links, app_id, name } | start moves the launch payload to the worker. |
| SlotKind { Open, Edit, Read, Install, Dismiss, Request }, collection, From | kind and admit map the operation and guard the length before taking a slot. |
| Serve::Work, OPEN_FIRST, epoch, accepts, post, step, unanswered, close | take, post, step, count and close direct calls to the selected service. The service owns work after handoff. |
| ServedWork::Answer, LaunchError, kind, replace_read, answered | kind, retired and release select a payload or answer slot. Generic user implementations remain callbacks. |
| Report, ServedReport (Launched, Answered), ServedStep (Answered, Ran, Owed, Waiting, Idle) | report and wait select publication, wake and backoff. The recipient owns accepted results. |
| Run::serve, Worker::start, start_reporting, start_serving, start_paged | start and run select service launch and admission. Thread, callback invocation and unwinding are host operations. |
| Worker::post, pumped, worker_ended | inbox, wake and ended. K owns queue order, coalescing, readiness and wake suppression under host synchronization. |
| Worker::close, begin_close, close_and_detach, detach_on_drop, Drop | shutdown decides cancellation count, observer notification, lease release and join policy. Host retains callback and thread handles. |
| device_worker example | device checks launch, open, read and replies. Host supplies arguments, channel and directory. |

## Reproduction plan

Run ./check.sh with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR,
RUST_TREE and both pin variables exported. The dependent is exact-origin-start.
Run ./check.sh bench for alternating optimized samples of slot admission
on mixed operation tags and boundary read sizes, comparing checksums and
peak process RSS. Timings include the K call boundary. No speed claim follows.
