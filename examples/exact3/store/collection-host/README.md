# Collection host in Laser K

This is an experimental port of exact-collection-host. The table maps the
interface. See [coverage.csv](coverage.csv) for the status of each file. Shipping
Rust stays in place. Run `./check.sh` with RUST_TREE pointing at Exact3
and LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR, EXACT3_PIN and K_PIN or LASER_PIN set.
Use `./check.sh bench` for paired price measurements.

## Interface and lifetime

| Rust surface | K counterpart | Owner |
|---|---|---|
| lib::queue, PROJECTED, slab root | queue module, ch_projected, ch_selected, ch_host, ch_route | build chooses canonical or projected |
| build::main, schema::SCHEMA | ch_admit, ch_build, ch_directive, ch_schema | K descriptor and admission, host invokes linker |
| LIGHT, Kind::{Read,Apply,Barrier} | CH_LIGHT, CH_READ, CH_APPLY, CH_BARRIER | K constants |
| Request { ticket, kind, bytes } | ChNode, lane and byte chain | queue from successful push through final dispatch or cancellation |
| Step::{Idle,Progress,MaintenanceRefused,Reply} | ch_drive final statuses and ticket | queue transfers one reply to caller |
| Applied::{Deferred,Busy,Answer { reply, packet }} | apply completion tag, opaque reply and optional u64 size | store transfers reply to queue, queue releases or publishes |
| Store::Reply, read, barrier, apply, debt, maintain, reclaim | ch_drive commands and completions | external store performs exactly the requested operation, caller holds opaque reply storage |
| Queue::default, push, settle, step | ChQueue owner, ch_push, ch_control, ch_drive | K owns FIFO links, request storage, retry, read budget, debt decisions and payment |
| Queue::held_mut, close, end_source | ch_held, ch_control | K retains ticket through early payload transfer and clears source work separately from barriers |
| Price {packet,record}, Over {actual,limit}, price | ch_price, ch_price_mode, two u64 output words | K folds lengths and checks cap, caller lends distinct pairs and selects overflow checks |
| RESUME, LOOKUP, APPLY, COVERAGE, BEGIN_PAGE, CANCEL_PAGE, Answer | ch_source request and status codes | K selects operation and diagnostic, caller lends wire bytes |
| Commit::{None,Accepted,Oversize}, SourceStore::take_commit, batch_price | ch_take_commit, ch_applied, ch_batch_result, ch_price | carrier publishes one commit, K consumes once |
| Source::open, read, apply, apply_with_schema, coverage, begin_page, cancel_page, engine, end_grant, reclaim | ch_lifetime, ch_read, ch_source, ch_batch_schema, ch_apply, ch_reply, ch_bare, ch_record_schema, ch_record_reply, ch_reason | K controls dispatch, repetition, probing, refusal and uncertainty, collection engine owns rows, grants and tickets |
| OPEN_VIEW, MOVE_VIEW, CLOSE_VIEW, RETURN_CREDIT, CANCEL_VIEW, OPEN_PROJECTED_VIEW, Answer, ViewPort::{default,lease,read,take} | two u64 port words, ch_view, ch_take, ch_packet, ch_view_finish, ch_lease | K owns correlated identity and lease, engine issues receipts |
| Combined, collection_new, collection_drop, collection_raw, collection_open | ch_session, ch_reset_queue, ch_store, ch_store_done, ch_raw, ch_open | K queue and control state, host owns raw session and address lifetime |
| collection_input, collection_push, collection_refusal | ch_prepare_input, ch_push_input, ch_reserve, ch_header, ch_send, ch_submit, ch_refusal | K framing, admission and templates, host lends linear memory |
| collection_control, collection_step, collection_ticket, collection_receipt, collection_result, collection_preparation | ch_control_session, ch_grant, ch_refresh, ch_turn, ch_step, ch_ticket, ch_receipt, ch_payload_result, ch_result, ch_report, ch_preparation | K retains and publishes reply bytes and fields in the linked roots |
| included web-host session_new, input, details, options, pool, served, open, maintain, debt, rate, close, destroy | external raw session commands | separate web-host session owns store, pool, debt and host resources |
| internal Carrier, Backend, Reply and Payload | ch_store, ch_commit, ch_take_commit, ch_service, ch_complete_view, ch_payload_finish, ch_finish, ch_stage, ch_delta | K selects effects and packs the three live replies into a caller loan. The raw store supplies file and engine effects |

Byte loans end at return. A store operation is synchronous. The adapter may
only complete the current command before resuming the owner. Refusals are
values. A trap discards the owner and leaves the charge unknown.

## Build and verification

For a standalone K build run the following from this directory. The
script checks the catalog for both targets before building the admission,
queue owner, source and worker units. It produces four native libraries
and four freestanding Wasm modules with Lean. The K build has no Rust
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

The runner checks vendor/base against ../../base/snapshot and compares fresh vectors with the committed files. It writes
[evidence.json](evidence.json) only on success. Its command list uses
`$WORK` for the temporary directory inside CARGO_TARGET_DIR. Repeated
test commands include the seeded source edits listed in the Python
drivers. The check also runs a million generated inputs per request
opcode against the original Rust source and view modules and a million
unsupported reads on each public reader. It compares both published
Wasm workers with their Rust counterparts and tests for bypasses by
injecting early returns and linking defective K libraries. A separate
test build records successful K returns for each adapter method.
It repeats a diagnostic lookup to catch a cached result. Every lookup
calls ch_reason. The adapter borrows the exact returned UTF-8 bytes
from the immutable K source literals to meet Rust’s static lifetime.
The trace resets before each method. A separate set of 26 probes
changes a returned value, buffer or state and observes the answer at
the adapter boundary. The driver requires each stock substitution
to fail, including a separate call to Rust encode after K framing. See
[AUDIT-RESPONSE.md](AUDIT-RESPONSE.md) for the regression cases.

Each linked root also receives a million opened view requests.
The stock Rust worker uses an in-memory implementation of the file
imports. The K side receives bare engine fixtures for an empty window.
The comparison covers publication, projected leases, status, reply and
diagnostic bytes, preparation and receipt state. The calls return wire
bytes or integer statuses. Raw floating-point inputs include both
zeros, infinities, a subnormal and a NaN. Compare bytes exactly.
The Rust wire reader rejects negative zero and nonfinite numbers.
There is no floating-point return to normalize.

Use ch_read for Source::read. The broader ch_source dispatch includes
apply, coverage and page operations. Use ch_take to poll a receipt.
Opcode 15 in ch_view is an unknown read, including with a live lease.
ch_batch_schema and ch_record_schema take the counted catalog layout
from the collection API for an explicit Descriptor. With the standard
descriptor, the adapter obtains these words from ch_schema at run time. A ch_bare result
with low word 61 needs a larger byte destination. Low word 13 needs
more scratch words. On success the high word gives the byte count.

The normal check verifies mutation-inputs.json and mutation-sample.tsv.
The current compiler survey covers price, queue and source. Historical
rows identify the earlier checkouts. Run `./check.sh sweep` to refresh
changed inputs for those three units, or pass their stems individually,
for example `./check.sh sweep queue`. It uses kmutate with seed 1,
40 faults at most, two jobs and a fixed-vector fast stage. Unexplained
survivors, invalid baselines and timeouts fail the survey. See
[research.md](research.md) for what each run measures.

The default pricing entry uses 64-bit release arithmetic. A checked
caller uses ch_price_mode with checked set and treats status 3 as
Rust arithmetic overflow. The test driver sets ch_checked for the
adapter in the same rustc command that enables overflow checks.
Adapter loan growth stops at the full u32 slice bound.

Queue dispatch returns 4 through 10 to request a synchronous operation.
The adapter copies the current request, invokes the indicated store
operation and reports the completion. Codes 11 through 13 control the
opaque reply slot. No pointer to a Rust request survives a call. The
view port has two words for identity and lease. The worker's separate
backend loan holds the current, pending and held payload descriptors.
The Wasm modules worker and source expose each side independently.
Canonical and slab link both halves and fix the projection at build time.
Their K ABI requires an effect driver. The existing browser worker
expects synchronous exports and a raw web-host session.

## Portable session

Use distinct zeroed loans for the 24 backend words, 17 queue words,
five raw session words and two view port words, all u64. Nodes occupy
four u32 elements each, including four sentinel nodes. A word cell
uses two u64 elements for eight bytes and a link. Both tables start
with one extra element for the count. Keep the tables opaque. They
may move between calls. Grow them on refusal 63 by copying their
contents and retrying the submission. ch_reset_queue invalidates all
prior queue indices.

1. With an existing provider, lend one additional u32 for the staged
   byte count. ch_session attaches the nonzero provider handle to
   zeroed session loans and returns it. For each request, pass the
   module's ch_selected result to ch_prepare_input and ch_push_input.
   The first clears the old count, reserves the exact size, writes
   the header and zeroes the body. Fill the returned body offset
   through the end of the reservation. The second copies the request
   into K storage and consumes the reservation only on success.
   For an already assembled frame, ch_reserve and ch_send remain
   available on the linked roots.
2. Start ch_turn with zero completion and packet. A result from 0 to 6
   is a worker step. For requests 20 through 26, ch_host selects the
   provider and arguments. Copy an active frame with ch_request and
   route it through ch_route for source, view or strict barrier work.
3. For a linked worker, lend one additional byte buffer for the
   session. Use ch_complete_view with the route command, scratch
   words and the bare engine completion. The port changes only after
   the reply fits. For ordinary encoded answers call ch_payload_finish.
   Use opcode 15 for a receipt poll. K keeps the current reply, pending
   receipt and held answer in this buffer. On 63 enlarge the short
   loans, preserving their bytes, and retry the same completion.
   Bit 8 requests a view poll before resuming ch_turn. Supply debt
   and service results until ch_turn returns a worker step.
4. For a published payload, pass the buffer and its current address to
   ch_payload_result. Consume the byte window before the next edit.
   For a closed session or rejected request use ch_report. The lower
   level ch_finish and ch_stage interface uses caller-held addresses
   with ch_result. Keep the two address conventions in separate sessions.
   ch_store and ch_store_done handle the raw store lifecycle. A request
   from 32 to 44 selects an external operation. Complete it once.
5. For an attached provider, call ch_session with handle zero after
   the last operation completes. K resets the tables and returns
   the detached handle for release. A zero return rejects the
   transition. Use one provider lifetime protocol per session.
   ch_store also supports separate creation and destruction requests
   for a host that manages handles through explicit effects.

A return of 26 from ch_control_session asks the engine to end the
previous grant. This is the source lifetime command CH_END. The separate
turn protocol uses 26 for reclaim. Only ch_turn effects go through the
queue check in ch_host.

When using ch_report, set rejected only for a rejected submission. Lend the text buffer
and its address together. K returns the code and writes the three
fields for a local diagnostic or a successful result. A provider error
keeps the provider's original details. Error 14 indicates bad loans.

See oracle/opened.mjs for the retained payload interface,
oracle/linked.mjs for the address interface and oracle/packed.mjs
for queue replay with full request bytes.

## Evidence boundary

The workspace lists no dependent of this crate. A real dependent is
required by PORTING.md for rung 3. The Rust seed tests compile mutations
of included Rust source independently of the linked library.
The separate native replay reads all nine named cases and their
failure text from the Rust seed table. Each runs the unchanged queue
test against an equivalent fault in a fresh K library. The descriptor
case tests a valid catalog and the original bad binding through K and
compares its diagnostic. These are native replays. The original seed
harness still invokes rustc and Cargo on Rust text.

The Rust harness has 2,022 lines outside the adapter. The Rust adapter
directory contains 730 lines including a 155-line schedule driver. Other
test and build scaffolding in oracle/ comprises 1,540 Python lines, 465
JavaScript lines and 776 K test lines. All are excluded from port totals.
The generated Rust bindings and original Rust tests are excluded too.
