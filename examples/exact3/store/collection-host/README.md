# Collection host in Laser K

This is an experimental port of exact-collection-host. The table fixes the
interface before implementation. See coverage.csv for what runs. Shipping
Rust stays in place. Run `./check.sh` with RUST_TREE pointing at Exact3
and LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR and CARGO_TARGET_DIR set.
Use `./check.sh bench` for paired price measurements.

## Interface and lifetime

| Rust surface | K counterpart | Owner |
|---|---|---|
| lib::queue, PROJECTED, slab root | queue module, ch_projected, projected link selection | build chooses canonical or projected |
| build::main, schema::SCHEMA | ch_build, ch_schema | K descriptor and admission, host invokes linker |
| LIGHT, Kind::{Read,Apply,Barrier} | CH_LIGHT, CH_READ, CH_APPLY, CH_BARRIER | K constants |
| Request { ticket, kind, bytes } | ChNode, lane and byte chain | queue from successful push through final dispatch or cancellation |
| Step::{Idle,Progress,MaintenanceRefused,Reply} | ch_drive final statuses and ticket | queue transfers one reply to caller |
| Applied::{Deferred,Busy,Answer { reply, packet }} | apply completion tag, opaque reply and optional u64 size | store transfers reply to queue, queue releases or publishes |
| Store::Reply, read, barrier, apply, debt, maintain, reclaim | ch_drive commands and completions | external store performs exactly the requested operation, caller holds opaque reply storage |
| Queue::default, push, settle, step | ChQueue owner, ch_push, ch_control, ch_drive | K owns FIFO links, request storage, retry, read budget, debt decisions and payment |
| Queue::held_mut, close, end_source | held ticket and transfer, ch_control | K retains ticket through early payload transfer and clears source work separately from barriers |
| Price {packet,record}, Over {actual,limit}, price | ch_price, two u64 output words | K folds lengths and checks cap, caller lends distinct pairs |
| RESUME, LOOKUP, APPLY, COVERAGE, BEGIN_PAGE, CANCEL_PAGE, Answer | ch_source request and status codes | K selects operation and diagnostic, caller lends wire bytes |
| Commit::{None,Accepted,Oversize}, SourceStore::take_commit, batch_price | ch_apply completion, ch_price | carrier publishes one commit, K consumes once |
| Source::open, read, apply, apply_with_schema, coverage, begin_page, cancel_page, engine, end_grant, reclaim | ch_source, ch_apply and engine commands | K controls dispatch, repetition, probing, refusal and uncertainty, collection engine owns rows, grants and tickets |
| OPEN_VIEW, MOVE_VIEW, CLOSE_VIEW, RETURN_CREDIT, CANCEL_VIEW, OPEN_PROJECTED_VIEW, Answer, ViewPort::{default,lease,read,take} | ChView, ch_view, ch_packet | K owns correlated identity and lease, engine issues receipts |
| Combined, collection_new, collection_drop, collection_raw, collection_open | ChQueue and ChBackend, ch_open | K queue and control state, host owns raw session and address lifetime |
| collection_input, collection_push, collection_refusal | ch_header, ch_kind, ch_refusal | K framing, admission and templates, host lends linear memory |
| collection_control, collection_step, collection_ticket, collection_receipt, collection_result, collection_preparation | ch_control, ch_step, ch_ticket, ch_receipt, ch_result, ch_preparation | K controls publication, host holds opaque replies and reports fields |
| included web-host session_new, input, details, options, pool, served, open, maintain, debt, rate, close, destroy | external raw session commands | separate web-host session owns store, pool, debt and host resources |

Byte loans end at return. A store operation is synchronous. The adapter may
only complete the current command before resuming the owner. Refusals are
values. A trap discards the owner and leaves the charge unknown.

## Evidence boundary

The workspace lists no dependent of this crate. A real dependent is
required by PORTING.md for rung 3. The Rust seed tests compile mutations
of included Rust source independently of the linked library.
