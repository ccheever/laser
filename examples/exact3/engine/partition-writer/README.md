# Partition writer

Experimental port of exact-partition-writer. Shipping code remains in Rust.
[Coverage](coverage.csv) maps the pinned files to the [checks](evidence.json).
K calls use the pw_ prefix. An opaque mutable word slice belongs to one
writer or inbox, never to its clients. Zero starts a session. The driver
lends disjoint typed payload slots and transfers ownership only on the
action returned by K. Capabilities and callbacks need no representation in
K other than slot identity. Byte totals and epochs are u64. Individual loans and slots use u32. Descriptor and row cursors use u64. A trap invalidates unpublished state and its charge.

| Public Rust surface | K counterpart and owner |
|---|---|
| OriginLinks, ProjectedOrigin | Collection reexports. The immutable descriptor owns projection links. |
| Partition { schema, app_id, name, origin_links } | select and launch borrow catalog and names, retain the chosen IDs for one writer. |
| Posted::Origin, Answer::Origin | post and step transfer the operation, capability and result in a single slot. |
| Refused { Store, Partition, Origin, ReadLimit, Full, Ended, MigrationRequired, SourceMigrationRequired, NotServed }, Display | select, admission, admit, inbox and message. K chooses the refusal. Nested diagnostics belong to the dependency. |
| READ_LIMIT, SLICES | PW_READ_LIMIT, PW_SLICES. K charges each busy edit for its own slices. |
| Step { Answered, Ran, Owed, Waiting, Idle } | step returns the publication or wait decision and retains pending work. |
| PostRefused { why, work }, NotPosted | post rejection returns ownership to the poster. |
| Writer::launch, epoch, fenced, reopen, close | launch, writer_epoch, fenced, reopen, close. A single owner claims the epoch after admission and releases the handle on fence or close. |
| Writer::post, step, replaced_read | post, step, retired. K owns open priority, read retirement, edit retry, served grants, waits and reconciliation. |
| paged, PageCommit, PageAck | Door reexports. advance and ack consume checkpoint metadata and publish the authoritative head. |
| PageRefusal { Writer, Store, DifferentRows }, From, Display | page_error and message preserve the distinction between writer and storage failures. |
| PagedWriter::launch, read, post_page, maintain, close | batch, pages, access, after, advance, committed, finish_page and recover. One paged owner retains attempt identity and liveness through recovery. Collection owns staged rows and the durable checkpoint. |
| PagedWriter::answer | door checks opening, name and cut before a read or commit. |
| Start { directory, path, schema, origin_links, app_id, name } | start checks the first path byte for the Unix root separator. The host moves the launch payload. |
| SlotKind { Open, Edit, Read, Install, Dismiss, Request }, collection, From | kind and admit map the operation and guard the length before taking a slot. |
| Serve::Work, OPEN_FIRST, epoch, accepts, post, step, unanswered, close | take, post, step, count and close direct calls to the selected service. The service owns work after handoff. |
| ServedWork::Answer, LaunchError, kind, replace_read, answered | kind, retired and release select a payload or answer slot. Generic user implementations remain callbacks. |
| Report, ServedReport (Launched, Answered), ServedStep (Answered, Ran, Owed, Waiting, Idle) | wake and wait select publication, wake and backoff. The recipient owns accepted results. |
| Run::serve, Worker::start, start_reporting, start_serving, start_paged | start and run select service launch and admission. Thread, callback invocation and unwinding are host operations. |
| Worker::post, pumped, worker_ended | inbox, wake and ended. K owns queue order, coalescing, readiness and wake suppression under host synchronization. |
| Worker::close, begin_close, close_and_detach, detach_on_drop, Drop | shutdown decides cancellation count, observer notification, lease release and join policy. Host retains callback and thread handles. |
| device_worker example | device_schema supplies the descriptor parameters. device checks launch, open, read and replies. Host supplies arguments, channel and directory. |

## Reproduction

Run from a full Laser checkout or its Git archive, on Linux x86-64
or macOS arm64. Use the pinned environment for LASER, LASER_LEAN_CHECK,
LASER_CACHE_DIR, CARGO_TARGET_DIR, RUST_TREE, RUSTUP_TOOLCHAIN, K_PIN and
EXACT3_PIN. RUST_TREE defaults to EXACT3_BASE for the Rust modes. Use
absolute paths. The harness needs Python 3.9 or newer, Node, nm and
offline Cargo dependencies. The Linux dependent tests also use strace.
The sample audit needs kmutate. The benchmark uses the time executable
on PATH with host-specific reporting flags.

```bash
./check.sh
./check.sh audit
./check.sh bench
```

The first command verifies the saved mutation sample, checks vendored
digest and text against the latest base snapshot and compares nine
other copies to the upstream files. It builds the K library, records a
fresh Rust capture and runs the native integration. Rust stock and extended tests
run concurrently in separate trees with separate Cargo targets. The
two walks can take hours. The driver also compares generated byte
inputs, checks the union of live and saved vectors on three K builds
and Wasm, seeds behavioral faults and challenges every direct binding
with a Rust consumer. The other two commands rerun the per-file
mutation audit and measure admission respectively.

Run these commands one at a time. Set PW_WORK to a dedicated scratch
directory, defaulting to pw beside CARGO_TARGET_DIR. Without a Cargo
target the launcher creates a temporary one. All outputs stay in scratch.
The files evidence.json, mutation-runs.tsv and samples.json there are the
new results. The corresponding committed reports are snapshots. The
check never replaces them. See [research](research.md) for what ran on
the available host, limitations and failures.

The full check recomputes the [sample fingerprint](mutation-runs.tsv)
from the checked-out sources, vectors and replay code plus the recorded
compiler and generated replay hashes. It verifies all nine
[logs](oracle/mutations), totals and documented survivors. These results
belong to the recorded compiler and host. After a sweep, keep its
mutation-runs.tsv and the nine *.lsrk.tsv logs together when refreshing
the report. The live targeted faults always run on the current host.

For shorter development cycles, `./check.sh build` needs no Rust sources.
`./check.sh quick` adds three-arm replay of the committed vectors.
`./check.sh captured` also replays the last local Rust capture, runs Wasm
and tests the targeted faults. None of these writes integration evidence.

### How the bypass check can fail

[The consumers](oracle/consumers.tsv) name one Cargo test or example
for each distinct K entry used by Rust. Each must pass on stock Rust
and through the adapter. A separate process changes that entry's first
successful return or writable buffer. If the consumer still passes, the
gate fails. The check also rejects build and execution errors, missing cases
and timeouts. Separate paired probes inspect the grant offered to the
engine, the live bit supplied to admission, slot transfer, parking,
wait duration, joining and the writer's pending count.

Two controls then return a known-good response for the identical input.
One skips the call. One calls K and overwrites the changed result.
Each must let the consumer pass and cause the dependency check to
reject the bypass. The response includes all mutated buffers and comes
from the baseline adapter call that passed the stock test. It is a
fixture for that call. Finally the check builds an adapter in which
Writer::unanswered calls K and counts actual Rust payloads itself.
That build must fail the same check even with a recorded K call.
[Audit response](AUDIT-RESPONSE.md) details the scope.

## What crosses the boundary

The nine K files form one library. Its entry points are a private protocol
for the typed caller. Do not supply client data as a state slice or
completion. The caller initializes each array and keeps it exclusive until
the corresponding writer, service or worker is dropped. It must keep each
outstanding payload alive until K returns, retires or reschedules it.

| Storage | K owner and publication rule |
|---|---|
| 24 u64s per Writer | writer and served. Words 0–2 own the work slots. Words 3–9 keep open, pass, budget, authority and epoch. Words 10–17 keep grant, uncertainty, slices, supersession and waits. The tail retains the active operation and reconciliation progress. |
| 8 u64s per PagedWriter | paged. Commit records an attempted successor before lost authority forces a reopen. A recovery clears that attempt once. |
| 15 u64s per page check | load. Only a retry candidate asks for the row comparison. The ack names the committed head. |
| 3 u64s per paged service | serve. Slot values are tag plus one. Zero is free. Read retirement transfers the earlier capability to the poster. |
| 19 u32s per worker inbox | worker and lifecycle. Six tags, six FIFO entries, admission, stop, ended, close owner, two-word observer count and cancellation count. The mutex serializes access. One separate u32 counts consecutive owed steps. |
| 9 u64s and a 64-byte tail | load. Feed borrows chunks of each Wire row and retains the partial SHA-256 block until a retry comparison finishes. |
| Temporary cursors | effects. Walk a source or row at a time. The view and batch continuations order receipt acquisition, cleanup, restoration and publication. |
| One device step and ten schema words | device. Each response permits the next post or ends the example. |

The Rust facade retains typed handles, borrows, callback boxes and payload
storage. It translates variants and performs the requested thread, lock,
wait, wake, join, path, directory and engine operations. Unwind isolation
and the lifetimes of Rust values stay there. Dependency-owned catalog
validation, row Wire serialization, Engine, OriginPort, PagedCollection and
the store implementations still run in their own Rust crates. The writer
implementation files themselves are replaced in scratch. The experiment
does not establish an all-K storage stack or a Wasm thread host.

### Following a request

Start with `pw_post` and `pw_step`. A successful post makes K responsible
for returning that capability once. Step stores its selected tag at word
18 and emits a request. The adapter matches it against the typed capability
and supplies its result to `pw_dispatch`. Requests 6–8 call the origin,
10–11 query and run maintenance, 12 reopens, 13–14 open or read a served
collection, and 15–18 rank rows, check a prior outcome, fetch the head
or apply. A reply is published only on finish. A parked operation returns
to its own slot. The worker's separate inbox releases a read on transfer
and the other slots on answer. A stop drains posted slots under lock.
Retired values and close callbacks are released outside the lock.

## Source sizes

Physical lines, excluding generated bindings, data and documentation,
are 873 in local implementation K and 2,308 in vendored K. The adapter
under oracle/adapter has 2,753 lines including Rust public types, doctests,
test-only fault injection, host dispatch and Python installation. The
rest of oracle has 2,267 lines of Rust, K, Python and JavaScript. The
two shell launchers add 38 lines. All harness and adapter lines are
excluded from the ported total.
