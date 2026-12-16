# Synchronous byte store in K

A Rust trait object becomes a synchronous SapiRequest and a provider chosen
when the sources are joined. The memory crate is the concrete store.
A visitor pulls one borrowed row at a time and ends
the cursor to stop. Admission is split at the point the callback would run.
Neither path retains a slice across a call.

| Rust | K | Owner |
|---|---|---|
| MAX_KEY_BYTES, ENTRY_HEADER_BYTES, MAX_BATCH_BYTES, RESERVED_PREFIX | SAPI_MAX_KEY_BYTES, SAPI_ENTRY_HEADER_BYTES, SAPI_MAX_BATCH_BYTES, SAPI_RESERVED_PREFIX | ROM, u64 counts |
| Epoch, Value | u64, copied bytes in a Slice[u8] | directory, then reader for each copy |
| Durability Strict / Relaxed | SAPI_STRICT / SAPI_RELAXED | caller |
| Space disk, reclaimable, allowance | SapiSpace with explicit allowance presence, sapi_space | reporting store |
| Refusal KeyOutOfBounds, ReservedKey, BatchOutOfBounds, Superseded, Busy, Full, HostFailure, AccessDenied, NotAByteStore, UnsupportedFormat, DifferentStoreKind, DifferentPartition, CannotRecover | SapiResult with status and two u64 details, SapiRefusal with kind and reason code, validated reason slice for string variants | producer owns reason until sapi_display copies it |
| StoreKind NumberedFiles, NativeFileDirectory, Sqlite, Display | numeric tags 0..2, sapi_kind | ROM |
| Refusal Display, Error | sapi_display and status | caller owns output |
| validate_key | sapi_validate_key | borrows binary key |
| Operation Put / Delete, Batch default / new / entries | sapi_batch, sapi_submit, sapi_entry over packed sorted rows | builder allocates inside exclusive byte loan and charges all submissions, publish only a successful batch |
| Bound Unbounded / Included / Excluded, Range lo, hi, limit, reverse, has_entries | SapiRange with tags 0/1/2 and borrowed endpoints, sapi_has_entries | read caller |
| Store opened_durable, get, get_many, range, commit, maintain, space | sapi_opened_durable default, concrete sm_opened_durable, sm_get, sm_get_many, sm_range / sm_next / sm_end, sm_commit, sm_maintain, sm_space | store owns committed state and any sticky failure after visibility |
| StoreRead read, read_many, visit, blanket impl | same three read operations on the chosen store | reader borrows store, can nest reads |
| EmptyStore read, read_many, visit | sapi_empty_read, sapi_empty_many, sapi_empty_visit | stateless, validates before reporting absence |
| OpenDecision Reject / Accept / Commit, Admission | SAPI_REJECT / SAPI_ACCEPT / SAPI_COMMIT plus batch, read between begin and finish | admitting caller |
| StoreDirectory Handle, open, open_next, open_next_when, close, destroy | SmHandle, sm_open, sm_open_next, sm_begin / sm_finish, sm_close, sm_destroy | registry grants and releases leases, records epochs only on acceptance |

## Calling convention

Use one SapiBatch per construction and a disjoint data loan. A successful
sapi_submit charges the six-byte header, key and value, even on replacement.
An error invalidates the entire batch. On success iterate from offset zero
up to used, replacing the offset by row.next each time. Each row holds
a little-endian u16 key length and u32 value length, then key and value
bytes. An all-ones value length denotes a delete. Readers accept arbitrary
binary keys. Only diagnostic text requires UTF-8. Pass 128 bytes plus the
reason length to sapi_display. Native-specific variants are also available
to the portable tests.

The adapter replaces the concrete Rust bodies and preserves the trait
declarations, data types and direct StoreRead forwarding. The original
exact-store-memory inline tests are the dependent. The three-arm vectors
encode four large zero runs by length. A separate three-arm test
copies 4,194,297 payload bytes through sapi_submit in five chunks.
K limits a fixed byte array to 1 MiB. Rust constructs and verifies
the full payloads before encoding them. Native and Wasm also compare
the uncompressed batches, and Rust's batch tests use the K library.

## For lanes that vendor this

For refusal kinds and reason codes, vendor the standalone
[shared/refusal.lsrk](shared/refusal.lsrk). [EXPORTS.md](EXPORTS.md)
documents the v1 layout and the mapping from web file errors.

Copy [store.lsrk](store.lsrk) unchanged to `vendor/api/store.lsrk`.
Join it once before your consumer, with a newline between files.
The full protocol uses private records and boolean fields.

This single file replaces the earlier `vendor/api/api.lsrk`,
`bytes.lsrk`, `batch.lsrk` and `utf8.lsrk` copies in SQLite, conformance
and web. It also contains the records from the earlier standalone
`types.lsrk`. Remove those inputs from your join when you adopt it.
Each owning lane updates its own vendor directory and join scripts.
The interface needs neither `batch_test.lsrk` nor `oracle/`.

When updating a vendor copy, change store API references from
`sa_` to `sapi_`, `Sa` to `Sapi` and `SA_` to `SAPI_`.
The old prefix belongs to session/api. The protocol adds `SapiRequest`, `sapi_request`, `sapi_reader`,
`sapi_admit` and the command tags below. `sapi_plan` sizes batch storage.
If you use the native arena owner, also copy
[native/backing.lsrk](native/backing.lsrk) unchanged to
`vendor/api/native/backing.lsrk`. Build it separately with
`--owner SapiBacking`.

If you also vendor [store/files](../files/README.md), its functions
changed from `sf_` to `sfl_`, records from `Sf` to `Sfl` and constants
from `SF_` to `SFL_`. Update only references to the file provider.
The `sf_` prefix remains with store/faults.

## Using the K interface

A caller fills seven u64 words and calls sapi_request. A provider consumes
the resulting SapiRequest, the same editable words, two borrowed byte
inputs x and y and an independent output buffer. It returns the refusal
tag or zero. The memory provider's sm_request is the reference dispatch.
The first word carries the handle token and the second the argument.
The other fields depend on the operation.

| Commands | Input and completion |
|---|---|
| SAPI_OPEN, SAPI_NEXT_WRITER, SAPI_BEGIN | x holds the path. Pass the requested epoch in word 1 for open. The provider writes token, epoch, recorded epoch and admission phase in words 0 through 3. |
| SAPI_FINISH | Keep the path and pending words. sapi_admit sets decision word 4. Supply a validated packed batch in y for Commit. Repeat while phase is nonzero. |
| SAPI_DESTROY, SAPI_CLOSE | Supply path x or token respectively. |
| SAPI_WRITE | Word 1 carries durability and y carries validated batch bytes. |
| SAPI_GET, SAPI_MANY | x holds one key or length-prefixed keys. Word 1 reports output bytes or bad key length. |
| SAPI_VISIT, SAPI_ADVANCE, SAPI_END | Begin with bound tags, limit and reverse in words 1 through 4 and endpoints x and y. Preserve the returned cursor words between steps. Advance returns one packed row or zero bytes. Always end the cursor. |
| SAPI_INFO | Words 1 through 6 report disk, reclaimable, allowance, allowance presence, maintenance and opened durability for the memory store. |

sapi_reader projects the five read and cursor commands unchanged for StoreRead.
The provider drives callbacks by returning a phase or a cursor. The
Rust adapter keeps trait declarations and direct blanket forwarding.
K has no dynamic trait implementation or associated-type checker.

The native implementation also builds **store/api/native/backing.lsrk**
from the Exact3 examples root with --owner SapiBacking. K owns the arenas,
growth and cleanup. The C shim allocates the generated owner slot and
reborrows its arena buffers because the compiler cannot turn an Arena
into a Slice. This relies on the pinned compiler's generated field order.
Rust marshals inputs and copies public results. Wasm uses disjoint loans.
sapi_plan caps the native batch at 4 MiB. The K tags for AccessDenied,
DifferentStoreKind and DifferentPartition remain available on Wasm.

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
`$CARGO_TARGET_DIR/exact3-sapi/evidence.json`. The checked-in copy
records the last measured run. `./check.sh bench` adds three alternating
pairs after a warmup. A trap invalidates unpublished work. Keep all
editable storage disjoint.

Batch Debug iterates the same ordered K offsets as entries(). Rust's
formatter supplies the tuple, map, option and byte formatting. The Wasm
build reserves a 4 MiB stack so the two large-copy arrays and frame fit.

The full check also compiles the staged adapter beside the original
crate. Each probe requires the expected K entry counter to advance
and the answer to match Rust. In a second pass the audit archive changes
one K reply per process. The public answer must change without a trap.
The generated comparisons and negative controls use this separate binary.
The join uses C locale ordering.
After all stages run, a stale compiler or Rust pin, source hash, Lean
total or required comparison count fails the check. Inspect the new
report in the build directory before updating the committed copy.

The differential harness has 538 local lines and 749 shared lines
in store/api/oracle. These include the generated-input tests and call
counter harness. The adapter has 317 local lines and 250
shared lines. Counts exclude the entry script, mutation data, generated
vectors and bindings, and original Rust declarations and tests copied
during the run. None count as ported source.
