# In-memory directory registry in K

The concrete functions below replace StoreDirectory, Store and StoreRead
trait objects. The K registry owns the directory index, values, leases,
read pins, epoch changes and reclamation within caller-supplied storage.
Use one registry for all handles on the same directories. Close each
handle once, including on cancellation. Discarding the entire registry
releases the backing loan. No host file I/O is involved.

| Rust | K | Owner |
|---|---|---|
| Directories default, with_opened_durable | sm_registry, sm_with_opened_durable | registry records simulated durability, copied at open |
| Memory, StoreDirectory::Handle | SmHandle | K lease from successful open until sm_close |
| open, open_next, open_next_when | sm_open, sm_open_next, sm_begin / sm_finish | registry rechecks absence after empty admission, holds exclusive lease for existing store, caller supplies decision |
| close, drop, destroy | sm_close, sm_destroy | caller explicitly closes, registry refuses destruction while held |
| opened_durable, get, get_many, StoreRead read / read_many | sm_opened_durable, sm_get, sm_get_many | reader owns returned copies, directory keeps originals |
| range, StoreRead visit | sm_range, sm_next, sm_end | reader pins committed rows through early stop or exhaustion and can issue nested reads |
| commit, maintain, space | sm_commit, sm_maintain, sm_space | directory checks epoch, applies a whole batch before publication, owes no maintenance and reports default space |

## Calling convention

Call sm_registry with a lease loan of five u64 words per live handle.
Keep its database byte loan private. Paths are Unix path bytes. For
sm_begin, phase 1 requests admission on EmptyStore, phase 2 requests a
read under an exclusive provisional token. Pass the same path and the
decision to sm_finish. Repeat on phase 2 if a competing creation won.
Phase 0 with status 0 and token 0 means rejection. Release or reject a
pending lease on cancellation. Superseded carries both epochs. Recovery
status 13 means the epoch cannot advance. A short merge loan returns
Full before any row becomes visible. An accepted commit requires space
for the merged table in stage and the complete registry in db.

Read output is a sequence of u32 little-endian lengths followed by
values, using all ones for absence. Issue sm_end on every cursor exit.
sm_next returns reg.used on exhaustion, otherwise a borrowed row offset
that is valid until the next registry edit. Use sa_entry to inspect it.
The adapter copies the current row for Rust callbacks so they can nest
reads or move another directory. The K pin remains held during callbacks.
The adapter marshals batches made by the unmodified Rust API. K uses
store/api directly for the underlying row and read operations. The
dependent is exact-store-conformance, including its SQLite comparison.

## Reproduce

Run from the lane root in Bash on the pinned macOS host.

```bash
source "$PWD/lane-env.sh"
cd "$LANE_ROOT/laser/examples/exact3/store/memory"
./check.sh
./check.sh bench
```

The check builds isolated scratch copies using Cargo offline and locked,
checks the Rust vectors against the compressed input and output in
`oracle/`, embeds them in a generated K test, runs mutations, verifies
and builds both targets, compares the full native and Wasm traces and
runs the adapter tests. See [evidence.json](evidence.json) for counts.
The bench command reuses the release build. Run the check first after
any source or pin change. A trap discards unpublished work with unknown
charge. All editable storage loans must be disjoint.

The differential harness here has 410 source lines plus 353
shared lines in store/api/oracle. The adapter has 406 local
lines plus 29 shared lines. Counts exclude the entry script,
mutation data, vectors, generated bindings and original Rust declarations
and tests copied at build time. No scaffolding counts as a port.
