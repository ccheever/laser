# Collection host in Laser K

This is an experimental port of exact-collection-host. The table maps the
interface. See [coverage.csv](coverage.csv) for the status of each file. Shipping
Rust stays in place. Run `./check.sh` with RUST_TREE pointing at Exact3
and LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR and CARGO_TARGET_DIR set.
Use `./check.sh bench` for paired price measurements.

## Interface and lifetime

| Rust surface | K counterpart | Owner |
|---|---|---|
| lib::queue, PROJECTED, slab root | queue module, ch_projected, ch_slab | build chooses canonical or projected |
| build::main, schema::SCHEMA | ch_admit, ch_build, ch_directive, ch_schema | K descriptor and admission, host invokes linker |
| LIGHT, Kind::{Read,Apply,Barrier} | CH_LIGHT, CH_READ, CH_APPLY, CH_BARRIER | K constants |
| Request { ticket, kind, bytes } | ChNode, lane and byte chain | queue from successful push through final dispatch or cancellation |
| Step::{Idle,Progress,MaintenanceRefused,Reply} | ch_drive final statuses and ticket | queue transfers one reply to caller |
| Applied::{Deferred,Busy,Answer { reply, packet }} | apply completion tag, opaque reply and optional u64 size | store transfers reply to queue, queue releases or publishes |
| Store::Reply, read, barrier, apply, debt, maintain, reclaim | ch_drive commands and completions | external store performs exactly the requested operation, caller holds opaque reply storage |
| Queue::default, push, settle, step | ChQueue owner, ch_push, ch_control, ch_drive | K owns FIFO links, request storage, retry, read budget, debt decisions and payment |
| Queue::held_mut, close, end_source | ch_held, ch_control | K retains ticket through early payload transfer and clears source work separately from barriers |
| Price {packet,record}, Over {actual,limit}, price | ch_price, two u64 output words | K folds lengths and checks cap, caller lends distinct pairs |
| RESUME, LOOKUP, APPLY, COVERAGE, BEGIN_PAGE, CANCEL_PAGE, Answer | ch_source request and status codes | K selects operation and diagnostic, caller lends wire bytes |
| Commit::{None,Accepted,Oversize}, SourceStore::take_commit, batch_price | ch_take_commit, ch_apply, ch_price | carrier publishes one commit, K consumes once |
| Source::open, read, apply, apply_with_schema, coverage, begin_page, cancel_page, engine, end_grant, reclaim | ch_open, ch_source, ch_apply, ch_reply, ch_record_reply, ch_grant, ch_service and engine commands | K controls dispatch, repetition, probing, refusal and uncertainty, collection engine owns rows, grants and tickets |
| OPEN_VIEW, MOVE_VIEW, CLOSE_VIEW, RETURN_CREDIT, CANCEL_VIEW, OPEN_PROJECTED_VIEW, Answer, ViewPort::{default,lease,read,take} | two u64 port words, ch_view, ch_packet, ch_record_reply | K owns correlated identity and lease, engine issues receipts |
| Combined, collection_new, collection_drop, collection_raw, collection_open | ChQueue and 24 borrowed backend words, ch_reset, ch_open | K queue and control state, host owns raw session and address lifetime |
| collection_input, collection_push, collection_refusal | ch_input, ch_header, ch_kind, ch_push, ch_refusal | K framing, admission and templates, host lends linear memory |
| collection_control, collection_step, collection_ticket, collection_receipt, collection_result, collection_preparation | ch_control, ch_grant, ch_refresh, ch_step, ch_ticket, ch_receipt, ch_result, ch_preparation | K controls publication, host holds opaque replies and reports fields |
| included web-host session_new, input, details, options, pool, served, open, maintain, debt, rate, close, destroy | external raw session commands | separate web-host session owns store, pool, debt and host resources |
| internal Carrier, Backend, Reply and Payload | ch_commit, ch_take_commit, ch_service, ch_poll, ch_stage, ch_delta | K selects effects, raw store and host own I/O and backing allocations |

Byte loans end at return. A store operation is synchronous. The adapter may
only complete the current command before resuming the owner. Refusals are
values. A trap discards the owner and leaves the charge unknown.

## Build and verification

For a standalone K build run the following from this directory. The
script checks the catalog for both targets before building the admission,
queue owner, source and worker units. It produces four native libraries
and two freestanding Wasm modules with Lean. The K build has no Rust
input. Use a fresh output directory.

```sh
python3 -B oracle/build.py "$CARGO_TARGET_DIR/collection-k"
```

For differential and integrated checks use Bash with the environment
above, a populated offline Cargo registry, the pinned Rust toolchain
including wasm32-unknown-unknown, Python 3, Clang, wasm-ld and Node.

```sh
./check.sh
./check.sh bench
```

The runner compares fresh vectors with the committed files. It writes
[evidence.json](evidence.json) only on success. Its command list uses
`$WORK` for the temporary directory inside CARGO_TARGET_DIR. Repeated
test commands include the seeded source edits listed in the Python
drivers. See [research.md](research.md) for what each run measures.

Queue dispatch returns 4 through 10 to request a synchronous operation.
The adapter copies the current request, invokes the indicated store
operation and reports the completion. Codes 11 through 13 control the
opaque reply slot. No pointer to a Rust request survives a call. The
view port has two words for identity and lease. The worker's separate
backend loan holds the current, pending and held payload descriptors.
The Wasm checks cover portable operations. They do not link a replacement
worker to the browser or provide the raw web-host session.

## Evidence boundary

The workspace lists no dependent of this crate. A real dependent is
required by PORTING.md for rung 3. The Rust seed tests compile mutations
of included Rust source independently of the linked library.

The Rust harness has 519 lines outside the adapter. The Rust adapter
directory contains 613 lines including a 155-line schedule driver. Other
test and build scaffolding in oracle/ comprises 473 Python lines, 49
JavaScript lines and 222 K test lines. All are excluded from port totals.
The generated Rust bindings and original Rust tests are excluded too.
