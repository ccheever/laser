# Durable Store exports

| Consumer | Rust interface | K entry points | Files to vendor |
|---|---|---|---|
| game/core archives | `exact_game_durable::Store` | `gdur_session`, `gdur_write`, `gdur_read`, `gdur_begin`, `gdur_complete` | [shared/session.lsrk](shared/session.lsrk) and the five provider files in [shared/join](shared/join) |

## Store v1

Copy the six paths in `shared/join` relative to this directory, preserving
the `shared/` subdirectory. Join the files once, in manifest order, with
a newline after each. The manifest includes the existing `store.lsrk`
implementation. It needs no Rust, generated bindings or oracle source.
Keep these public names, field types and field order fixed for v1.

| Public record | Fields in order |
|---|---|
| `GdurSession` | `provider: u32`, `serial: u64`, `pending: u32` |
| `GdurRequest` | `provider: u32`, `ticket: u64`, `op: u32`, `status: u32` |
| `GdurReply` | `status: u32`, `found: u32`, `size: u64` |

Use one session per live provider. The provider owner chooses a stable
slot number and calls `gdur_session(provider)` once. Keep the session
private to that owner. Retain the same `GdurStore` and packed bytes across
calls. The caller supplies disjoint storage for names, payloads and output.

| Operation | Tag | Direct call | Result on success |
|---|---:|---|---|
| `GDUR_STORE_PUT` | 1 | `gdur_write` | Atomically replace a root or delta under its supplied name |
| `GDUR_STORE_PAGE` | 2 | `gdur_write` | Replace via the page transaction fault model |
| `GDUR_STORE_DROP` | 3 | `gdur_write` | Remove the named blob if present, passing an empty value |
| `GDUR_STORE_GET` | 4 | `gdur_read` | `found=1` and `size` bytes copied, or `found=0` for absence |
| `GDUR_STORE_NAMES` | 5 | `gdur_read` | Pass an empty name. The first `size` output bytes hold sorted names, each preceded by its one-byte length |

An empty value has `found=1` and `size=0`. Status 0 means success.
Name, Unavailable, Quota and Fault use durable codes 1 through 4.
Quota reports the attempted payload size on write or required output
size on read. Retry a short read with that much space. Treat a failed
write as potentially committed. Read back the active roots before deciding
whether to issue a new write. A failed operation consumes its ticket.
There is no automatic replay.

## Calling from archives

Use `gc_archives_name` for slots 0 and 1 and for delta request 2.
Use the same Store PUT operation for all three. Pass the result of
each write to `gc_archives_publish` before issuing the next request.
A failed delta ends publication. Only acknowledge the root after its
write succeeds. For reads, pass a missing root to `gc_archives_loaded`
as an empty unverified slot. Propagate transport failures to the caller.

[The executable example](oracle/archives.lsrk) joins the consumer's
publication and read cursors to a live K store. It shows both signatures.

```text
let written=gdur_write(edit session:, edit s:, edit data: data.as_mut_slice(), op: GDUR_STORE_PUT, name: key, value: root)
let loaded=gdur_read(edit session:, s:, data: data.as_slice(), op: GDUR_STORE_GET, name: key, edit dst: dst.as_mut_slice())
```

## Device callback

For a host-owned Store, use `gdur_begin(edit session:, op:, name:)`
and dispatch only a request with status 0. The host uses the provider
slot to call that Store with the retained name and value or destination.
Keep the loans and the returned request until the operation completes.
Return the original request and the provider result through
`gdur_complete(edit session:, request:, status:, found:, size:)`.
The provider performs device I/O and supplies the same byte formats
as the direct binding. The direct binding already runs both transitions.

Status 5 (`GDUR_SEQUENCE`) reports a busy session, wrong operation,
invalid completion or exhausted ticket space. An out-of-order or
duplicate completion leaves the outstanding request unchanged. Finish
it with its actual result. Retire an exhausted session after all pending
callbacks drain. Never reuse a live slot for a different provider.
