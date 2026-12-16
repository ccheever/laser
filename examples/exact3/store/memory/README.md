# In-memory directory registry in K

The concrete functions below replace StoreDirectory, Store and StoreRead
trait objects. The K registry owns the directory index, values, leases,
read pins, epoch changes, arena growth and reclamation.
Use one registry for all handles on the same directories. Close each
handle once, including on cancellation. Dropping the final native owner releases all three arenas. No host file I/O is involved.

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
that is valid until the next registry edit. Use sapi_entry to inspect it.
The adapter copies the current row for Rust callbacks so they can nest
reads or move another directory. The K pin remains held during callbacks.
The adapter marshals batches made by the unmodified Rust API. K uses
store/api directly for the underlying row and read operations. The
dependent is exact-store-conformance, including its SQLite comparison.

## Using the K interface

Join **../api/store.lsrk** once, followed by **types.lsrk**,
**registry.lsrk**, **reads.lsrk**, **writes.lsrk**, **protocol.lsrk**
and **storage.lsrk**. Use sm_request for the shared SapiRequest protocol
documented in [store/api](../api/README.md). Direct calls use the table
above. Neither path requires the oracle. Portable callers can supply
fixed, disjoint storage. Preserve registry state over every call.

sm_plan sizes the database, five-word leases and work storage before
narrowing lengths. The owner retains the high water mark. On short reads
the K ABI requests growth and retries before publishing any result.
A caller that tries to finish a pinned admission receives Busy. End the
cursor and retry or cancel the lease. A refused commit leaves the old
table visible. The limit is 4,294,967,295 bytes across all directories,
including 24 bytes per directory plus path bytes and six bytes per row
plus its key and value. A conservative reservation can refuse earlier.
Lookup scans sorted rows. A merge copies the directory and can move
later directories. A full reverse visit is quadratic. Opening n distinct
directories in a growing registry also costs O(n²) in total because each
new path scans all previous identities. In one loaded Linux audit run,
100,000 open_next calls took 21.2 s in K and 0.60 s in Rust. At 640,000
calls they took 530.5 s and 6.39 s respectively. Every answer matched.
These timings describe that workload and host only.

The native implementation also builds **store/api/native/backing.lsrk**
from the Exact3 examples root with --owner SapiBacking. K owns the arenas,
growth and cleanup. The C shim allocates the generated owner slot and
reborrows its arena buffers because the compiler cannot turn an Arena
into a Slice. This relies on the pinned compiler's generated field order.
Rust marshals inputs and copies public results. Wasm uses disjoint loans.

The native adapter lends at most 256 keys per request, so even a
reply containing a maximum-size value per key fits a u32 loan.
It forwards overlong keys to K with a bounded prefix and reports
their original byte count. `check.sh bench` compares 4,180,000
references to one 1,024-byte key against Rust, then repeats with a
bad final key. Packing the first list at once takes 4,297,040,000 bytes.

## Reproduce

Run `./check.sh` here or invoke it by path. Set LASER, LASER_LEAN_CHECK,
LASER_CACHE_DIR, CARGO_TARGET_DIR and RUST_TREE. Export K_PIN and
EXACT3_PIN for the compiler and source tree in use. The check records
both values and the output of `rustc --version` in [evidence.json](evidence.json).
Use Bash, Python 3.9+, Node, Clang, ar, lld and an offline Cargo cache. A Linux host without
wasm-ld records the skipped link and replay explicitly. Set SDKROOT on
macOS if the default SDK is incompatible with lld.

`./check.sh k` tests and builds the committed K with no Rust tree.
Each seeded mutation command has a 60-second deadline. A timeout fails
the check. The full run verifies the recorded seeds against the compiler
pin and hashes of joined tests, vectors, mutation table, owner where used
and scripts. On a miss it runs the fixed-vector comparison first and
requires a failing three-arm test for each remaining edit.
Direct Laser calls have 180 seconds and each reference or integration
stage has 600 seconds, including its child processes.
The full check also reharvests Rust, compares both frozen vectors and
their K encoding, rejects mutations, compares native and Wasm outputs
and runs Cargo integration. Results go to
`$CARGO_TARGET_DIR/exact3-sm/evidence.json`. The checked-in copy
records the last measured run. `./check.sh bench` adds three alternating
pairs after a warmup and an integrated 4,096-row comparison. A trap invalidates unpublished work. Keep all
editable storage disjoint.

The 490-frame trace includes the empty path, root, repeated separators
and non-leading dot and parent components. Generated Unix paths include
non-UTF-8 bytes. Reopen epochs and destruction results expose identity.

The full check also compiles the staged adapter beside the original
crate. Each probe requires the expected K entry counter to advance
and the answer to match Rust. In a second pass the audit archive changes
one K reply per process. The public answer must change without a trap.
The generated comparisons and negative controls use this separate binary.
The join uses C locale ordering.
After all stages run, a stale compiler or Rust pin, source hash, Lean
total or required comparison count fails the check. Inspect the new
report in the build directory before updating the committed copy.

The differential harness has 607 local lines and 749 shared lines
in store/api/oracle. These include the generated-input tests and call
counter harness. The adapter has 335 local lines and 250
shared lines. Counts exclude the entry script, mutation data, generated
vectors and bindings, and original Rust declarations and tests copied
during the run. None count as ported source.
