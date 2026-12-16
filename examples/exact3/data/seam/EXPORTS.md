# Public K interface

| Consumer | Need | File to vendor | Entry points |
|---|---|---|---|
| contract/cli | DataSource and Store | [shared/data.lsrk](shared/data.lsrk) | `SeamDataSource`, `SeamStore`, `SeamStoreRow`, `SeamAnswer`, `SeamDataBytes`, `seam_data_dispatch`, `seam_data_complete`, `seam_data_refresh` |
| semantics/difftest | DataSource query and grants, Store STATE | [shared/data.lsrk](shared/data.lsrk) and [shared/state.lsrk](shared/state.lsrk) | `SeamDataSource`, `SeamStore`, `SeamState`, `SeamQuery`, `SeamStateRow`, `SeamStateWrite`, `seam_query_resolve`, `seam_state_grants`, `seam_state_edit` |

For contract/cli copy only `data.lsrk` unchanged beside the caller. Import each record used,
including nested types, directly from `data.lsrk`. The public names, field
order, field types and numeric tags are fixed. The file has no dependencies.
[The example caller](oracle/shared_client.lsrk) exercises the interface
through a sibling import. Its `answer` function illustrates driver selection.

## Session ownership

Keep one `seam_data_store()`, an `Arena[SeamStoreRow]` for authorized
snapshot entries, an `Arena[SeamAnswer]` for resources and an `Arena[u8]`
for their bytes together across boot and refresh. The caller creates the
arenas with `arena_new(0)` and lends them to the operations below. They
live within one K invocation. Drop them together at session end. Treat
fields as read-only outside the module.

A `SeamDataBytes` is a byte offset and length in that pool. Use
`seam_data_copy` with a destination at least `size` bytes long, or read
the indexed bytes directly. Read fresh spans from the row after an edit.
Names use UTF-8. The caller chooses a lossless encoding for the Plan
arguments, values, placeholders and request data. No pointers into the
caller's temporary buffers survive. This interface performs no Plan shape
validation or value conversion.

## Boot and refresh

1. Check `seam_data_matches` with the plan and source app IDs. Either may
   be empty. Otherwise the IDs must match byte for byte.
2. Use `seam_data_bind` once per resource. Save the returned index.
   Identical source names still get separate slots. Source and evaluated
   arguments are copied. Set `reader` for an existing Store dependency.
   A return of 4294967295 indicates failure.
3. For host facts call `seam_data_refresh` directly on the bound slot
   with the checked value. Repeat with the new value after a viewport or
   locale change. Only unfilled and immediate rows accept this operation.
   It keeps the arguments, ticket and dependency information. Shorter
   values reuse storage. Growth appends new bytes.
4. For app resources make a `seam_data_source(driver:,ready:,query_only:)`.
   The caller assigns the driver number to a named K implementation.
   `seam_data_dispatch` opens one call, records the resource and driver,
   snapshots the read and draw counts and sets the bake clock to zero.
   A zero ticket means busy, unknown resource or exhausted serial.
   Inspect `store.op` and `store.driver`. Operation 1 calls the driver's
   answer function. Operation 2 calls its query function and wraps success
   as an immediate value. Operation 3 skips the call and uses kind 5.
   Read the inputs from `answers[store.resource]`.
5. Check the Plan shape of a successful value and compute any placeholder
   in the caller. Call `seam_data_complete` with the issued ticket, or
   `seam_data_cancel` to keep the previous row. A failed completion leaves
   the call open. Cancel it or retry with valid inputs. Neither cancellation
   nor a failed copy rolls back Store observations or pool allocations.
   Allocation failures can leave unreachable bytes. End the session if
   capacity is exhausted.

## Store reads

Start with empty rows for an empty bake Store. To import a snapshot,
feed `seam_data_seed` trusted decisions from `seam_store_read` in
[store.lsrk](store.lsrk) or the equivalent authorized host snapshot.
Never trust a status supplied by the app. Status 1 means absent, denied
or invalid UTF-8. Status 2 means locked. Only status 3 copies a text
value. Reseeding a name replaces its row. Superseded bytes can remain
in the pool, so keep the pool private to one trusted session.

`seam_data_find` returns a row index or 4294967295. Size the destination
from the row's value. `seam_data_read` returns 0 for a runner-owned
prefix without charging. Results 1, 2 and 3 charge one read. Only 3
writes bytes. Result 4 reports a short buffer, bad span or exhausted
counter. Use `seam_data_observe` for an external read. With `entropy`
true it also charges one draw. Persistent writes, scope changes and
host callback registration are outside this read interface.

## Answers

| Kind | Meaning | Payload |
|---|---|---|
| 0 | Bound, no answer | Not a completion |
| 1 | Now | Encoded value |
| 2 | Later | Encoded request |
| 3 | DeferredAtBake | Message, optional warning |
| 4 | Failed | Message, code and separate application reason |
| 5 | Unready | Empty |
| 6–10 | UnknownSource, BadArguments, Unavailable, Interface, Overrun in order | Source name or error text |

Code 1 through 6 means offline, timeout, refused, shape, storage or error
in that order. Other kinds require code 0 and an empty reason. Only kinds
2 through 5 accept a placeholder. Its presence is explicit, so an empty
value can still be a placeholder. Read the current or placeholder bytes
from `value`, other payloads from `detail`, and the failure reason from
`reason`. Counts are deltas for the last completed call.

| Flag bit | Meaning |
|---:|---|
| 1 | Current answer |
| 2 | Placeholder |
| 4 | Pending, including unready and deferred with a placeholder |
| 8 | Has read the Store or inherited that dependency |
| 16 | Has drawn entropy |
| 32 | Emit the deferred warning |
| 64 | Bake must fail, no usable answer |

Bits 8 and 16 persist across calls. Failed with a placeholder settles
without pending. The CLI owns error wording, warning deduplication,
transitive dependency propagation and derive cache invalidation.

## Native handlers and synchronous answers

[shared/native.lsrk](shared/native.lsrk) is an independent sibling module
for the `Native` portion of `source.rs`. Create a `SeamNative` with
`seam_native_new()`, an initially empty `Arena[SeamSyncRow]` and an empty
`Arena[u8]`. Keep these three objects together for one K session. Treat
the fields and arena contents as read-only outside the module.

`seam_native_set` replaces a registration and returns its old ID. Slot
0 is the source handler, 1 the host handler, 2 the synchronous host call
and 3 the topic listener. Zero clears a registration. `seam_native_handler`
selects the source first, then the host. The caller owns the actual
callbacks, dispatches the named operations and keeps an ID alive while a
callable still refers to it.

`seam_native_sync` replaces the entire ordered table. Supply UTF-8 keys
in strictly increasing byte order, as yielded by Rust SyncAnswers. Append
each key followed by its answer to one byte slice. Supply three u32 words
per row giving the exclusive key end, exclusive answer end and the tag.
Tag 0 delegates to the host and requires an empty answer. Tag 1 stores
bytes, including a possible zero-length answer. An empty publication
sets `synced` and removes previous keys. Invalid replacements keep the
previous table live. Arena storage is reused up to its high water mark.

Capture `state.call` when obtaining a callable. Pass the saved ID and
the current state and arenas to `seam_native_dispatch` at invocation.
Supply the key selected by `seam_source_native_key` from the library
(`extension.sync` with an optional `#owner` suffix), or `named: false`
if it returned the missing sentinel. The low result word is 0 for no
callable, 1 to invoke the captured host with the original body, 2 for the
unsupported response, 3 for a cached answer or 4 for a short buffer.
The high word is the byte count written for 2 and 3 or required for 4.
See [the separate caller](oracle/slots_client.lsrk) for a complete example.

## DataSource and Store for semantics/difftest

Vendor **both** [data.lsrk](shared/data.lsrk) and
[state.lsrk](shared/state.lsrk) unchanged as siblings of the caller.
[The tested caller](oracle/state_client.lsrk) shows the direct imports,
query completion, state hydration and write delivery. The field order,
types, operation tags and public names in both files are fixed.

### Session lifetime

Create one `seam_state_new(driver:)` and one `seam_data_store()`.
Use `arena_new(0)` for each of the following five arenas.

| Arena | Contents |
|---|---|
| `Arena[u8]` | One shared pool of names, grant text, arguments, responses and state bytes |
| `Arena[SeamDataBytes]` | Source names in plan order |
| `Arena[SeamAnswer]` | Query attempts in issue order |
| `Arena[SeamStateRow]` | Runner-owned keys, current values and presence |
| `Arena[SeamStateWrite]` | Ordered changes and their undo spans |

Keep these together for **one plan, deterministic driver and seed**.
Lend the same records and arenas to successive host calls within the K
invocation. Handles for that oracle must see the same arenas. A new
oracle with different answers needs a fresh session. Copy data out
before the invocation ends. Rehydrate the next session from host storage.
Only the trusted runner should have access to this pool. Treat all record
fields as read-only and use `seam_data_copy` to read a span. Input names
and grant lines come from validated UTF-8 strings. Argument, answer and
stored value bytes are opaque. The module copies each retained input.

Pass the full grant text to `seam_state_grants`. The initial value is
empty. Read `state.grants` to obtain the exact current bytes, including
newlines or invalid grant syntax. This implements the source's text
accessor. The module admitting a native call still checks that text.
A grant never exposes runner-owned STATE entries to `seam_data_read`.

### Resolve a deterministic query

Call `seam_query_declare` for each source name in plan order, including
duplicates. Finish declarations before making queries. Call
`seam_query_resolve` with the source and a canonical encoding of the
arguments. Include arity and frame each argument by length so distinct
lists remain distinct. Use the same equality as the oracle transcript.
The result is a `SeamQuery`. An absent index is 4294967295.

| Action | What the caller does |
|---:|---|
| 0 | Busy, exhausted ticket or failed allocation. No new call. |
| 1 | Return UnknownSource with the original name. |
| 2 | Reuse `answers[q.answer].value`. No transcript append or host call. |
| 3 | Invoke the named query operation selected by `store.driver` and `q.signature`, the first matching source index. |

On action 3 the source and canonical argument spans are in
`answers[q.answer]`. The deterministic generator, signature types and
Plan value codec belong to the consumer. Finish the call with
`seam_data_complete` using `q.ticket`, kind 1 and the encoded value,
or an error kind from the table above. Cancel an abandoned call with
`seam_data_cancel`. Only kind 1 enters the cache. To enumerate the
transcript in first-success order, skip non-successful rows. A failed
completion leaves its ticket open. No other query starts until completion
or cancellation. Keep this answer arena separate from CLI resources.

### Persist a slot

`seam_state_key` writes the 12 bytes of `exact.state.` followed by the
slot name. Provide at least 12 plus the name length in bytes. A short
destination returns false before writing. For a host snapshot key,
`seam_state_slot` returns 12 on a prefix match and 4294967295 otherwise.
Use the suffix to look up the slot. Use the **full key** for edits and
lookups. The consumer checks slot ownership, the persistence size limit,
decoding and shape before applying a value to the plan.

| `seam_state_edit` op | Meaning |
|---:|---|
| 0 | Import a snapshot value before the first checkpoint or live edit. Last duplicate wins. No write. |
| 1 | Keep bytes. Repeating the current value produces no write. |
| 2 | Forget a key. Supply empty bytes. An absent key produces no write. |

A false return refuses the edit. Missing keys, including deleted rows,
return 4294967295 from `seam_state_find`. Otherwise read `rows[id].value`.
An empty value is present. State access leaves the app's read counter
and revision alone. To enumerate live rows skip those with `present`
false. Row order is allocation order. The consumer sorts if needed.

`seam_state_checkpoint` replaces the current checkpoint and returns the
pending count. `seam_state_restore` reverses changes since that checkpoint
and truncates the pending prefix. It returns false without an open
checkpoint. On commit, deliver `writes[0..<state.pending]` in order. Each
entry names `rows[write.row].key` and has its **own** value span and
presence bit. False means delete. These writes all have durable false.
Call `seam_state_take` to acknowledge the delivered prefix and close
the checkpoint. It returns the count and resets pending to zero.

Lookups scan distinct keys or query attempts. The journal reuses slots.
The byte pool retains old versions and any partial copies until session
end. Allocation failure publishes no new value or write. End the session
on capacity exhaustion. This is the runner's STATE subset of Store.
Secret transactions, presence and sockets have separate lifetimes.
