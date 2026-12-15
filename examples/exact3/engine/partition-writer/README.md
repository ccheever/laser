# Partition writer

Experimental port of exact-partition-writer. Shipping code remains in Rust.
[Coverage](coverage.csv) maps the pinned files to the [checks](evidence.json).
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
| Start { directory, path, schema, origin_links, app_id, name } | start moves the launch payload to the worker. |
| SlotKind { Open, Edit, Read, Install, Dismiss, Request }, collection, From | kind and admit map the operation and guard the length before taking a slot. |
| Serve::Work, OPEN_FIRST, epoch, accepts, post, step, unanswered, close | take, post, step, count and close direct calls to the selected service. The service owns work after handoff. |
| ServedWork::Answer, LaunchError, kind, replace_read, answered | kind, retired and release select a payload or answer slot. Generic user implementations remain callbacks. |
| Report, ServedReport (Launched, Answered), ServedStep (Answered, Ran, Owed, Waiting, Idle) | report and wait select publication, wake and backoff. The recipient owns accepted results. |
| Run::serve, Worker::start, start_reporting, start_serving, start_paged | start and run select service launch and admission. Thread, callback invocation and unwinding are host operations. |
| Worker::post, pumped, worker_ended | inbox, wake and ended. K owns queue order, coalescing, readiness and wake suppression under host synchronization. |
| Worker::close, begin_close, close_and_detach, detach_on_drop, Drop | shutdown decides cancellation count, observer notification, lease release and join policy. Host retains callback and thread handles. |
| device_worker example | device_schema supplies the descriptor parameters. device checks launch, open, read and replies. Host supplies arguments, channel and directory. |

## Reproduction

Use the pinned Linux environment. Export LASER, LASER_LEAN_CHECK,
LASER_CACHE_DIR, CARGO_TARGET_DIR, RUST_TREE, RUSTUP_TOOLCHAIN, K_PIN and
EXACT3_PIN. The lane environment supplies these except RUST_TREE, which
defaults to the lane's Rust directory. The harness requires an offline
Cargo cache, Python 3, Node, nm and strace. The sample audit uses kmutate.
Run one command at a time. They share a disposable directory named pw
beside the Cargo target directory.

```bash
./check.sh
./check.sh audit
./check.sh bench
```

The first command builds the K archive, records the original writer's
private decisions in scratch, checks the union of captured and saved
vectors, runs Wasm, seeds targeted faults and runs the integration. It
writes evidence.json only after the dependent and extended suite pass.
The audit samples 40 more changes per implementation file and checks
each accepted change against mutation-survivors.tsv. The benchmark uses
GNU time on Linux and writes raw paired samples. See [research](research.md)
for workload, limitations and initial failures. The full fault walks and
release build can take considerable time.

A normal run starts a fresh stock capture. When rebuilding after a
compiler update, PW_RUST_CAPTURE can point at a previous pw directory
from the same Rust pin, toolchain and instrumentation. Set PW_WORK to a
separate absolute scratch directory in that case. The harness requires
the complete 230-test stock log, checks the lockfile and Rust test files
and copies the observations. Evidence labels this a separate Rust run.
Only stock data is reused. Every K check and the integration run again.
PW_WORK separates scratch files. Use distinct Cargo targets as well if
running two versions of the same suite at once. The cwd tests execute
the test binary again and need its original path to survive.

For shorter development cycles, `./check.sh build` needs no Rust sources.
`./check.sh quick` adds three-arm replay of the committed vectors.
`./check.sh captured` also replays the last local Rust capture, runs Wasm
and tests the targeted faults. None of these writes integration evidence.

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
| 18 u32s per worker inbox | worker and lifecycle. Six tags, six FIFO entries, admission, stop, ended, close owner, observer count and cancellation count. The mutex serializes access. One separate u32 counts consecutive owed steps. |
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
are 828 in local implementation K and 2,015 in vendored K. The adapter
under oracle/adapter has 2,674 lines including Rust public types, doctests,
test-only fault injection, host dispatch and Python installation. The
rest of oracle has 1,306 lines of Rust, K, Python and JavaScript. The
two shell launchers add 29 lines. All harness and adapter lines are
excluded from the ported total.
