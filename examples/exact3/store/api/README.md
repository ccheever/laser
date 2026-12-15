# Synchronous byte store in K

A Rust trait object becomes a direct call to a chosen K implementation.
The operation signatures below are a structural contract. The memory crate
is the concrete store. A visitor pulls one borrowed row at a time and ends
the cursor to stop. Admission is split at the point the callback would run.
Neither path retains a slice across a call.

| Rust | K | Owner |
|---|---|---|
| MAX_KEY_BYTES, ENTRY_HEADER_BYTES, MAX_BATCH_BYTES, RESERVED_PREFIX | SA_MAX_KEY_BYTES, SA_ENTRY_HEADER_BYTES, SA_MAX_BATCH_BYTES, SA_RESERVED_PREFIX | ROM, u64 counts |
| Epoch, Value | u64, copied bytes in a Slice[u8] | directory, then reader for each copy |
| Durability Strict / Relaxed | SA_STRICT / SA_RELAXED | caller |
| Space disk, reclaimable, allowance | SaSpace with explicit allowance presence, sa_space | reporting store |
| Refusal KeyOutOfBounds, ReservedKey, BatchOutOfBounds, Superseded, Busy, Full, HostFailure, AccessDenied, NotAByteStore, UnsupportedFormat, DifferentStoreKind, DifferentPartition, CannotRecover | SaResult with status and two u64 details, validated reason slice for string variants | producer owns reason until sa_display copies it |
| StoreKind NumberedFiles, NativeFileDirectory, Sqlite, Display | numeric tags 0..2, sa_kind | ROM |
| Refusal Display, Error | sa_display and status | caller owns output |
| validate_key | sa_validate_key | borrows binary key |
| Operation Put / Delete, Batch default / new / entries | sa_batch, sa_submit, sa_entry over packed sorted rows | builder allocates inside exclusive byte loan and charges all submissions, publish only a successful batch |
| Bound Unbounded / Included / Excluded, Range lo, hi, limit, reverse, has_entries | SaRange with tags 0/1/2 and borrowed endpoints, sa_has_entries | read caller |
| Store opened_durable, get, get_many, range, commit, maintain, space | sa_opened_durable default, concrete sm_opened_durable, sm_get, sm_get_many, sm_range / sm_next / sm_end, sm_commit, sm_maintain, sm_space | store owns committed state and any sticky failure after visibility |
| StoreRead read, read_many, visit, blanket impl | same three read operations on the chosen store | reader borrows store, can nest reads |
| EmptyStore read, read_many, visit | sa_empty_read, sa_empty_many, sa_empty_visit | stateless, validates before reporting absence |
| OpenDecision Reject / Accept / Commit, Admission | SA_REJECT / SA_ACCEPT / SA_COMMIT plus batch, read between begin and finish | admitting caller |
| StoreDirectory Handle, open, open_next, open_next_when, close, destroy | SmHandle, sm_open, sm_open_next, sm_begin / sm_finish, sm_close, sm_destroy | registry grants and releases leases, records epochs only on acceptance |

## Calling convention

Use one SaBatch per construction and a disjoint data loan. A successful
sa_submit charges the six-byte header, key and value, even on replacement.
An error invalidates the entire batch. On success iterate from offset zero
up to used, replacing the offset by row.next each time. Each row holds
a little-endian u16 key length and u32 value length, then key and value
bytes. An all-ones value length denotes a delete. Readers accept arbitrary
binary keys. Only diagnostic text requires UTF-8. Pass 128 bytes plus the
reason length to sa_display. Native-specific variants are also available
to the portable tests.

The adapter replaces the concrete Rust bodies and preserves the trait
declarations, data types and direct StoreRead forwarding. The original
exact-store-memory inline tests are the dependent. The three-arm vectors
encode the four large zero runs by length. Rust constructs and verifies
the full payloads before encoding them. Native and Wasm also compare
the uncompressed batches, and Rust's batch tests use the K library.

## Reproduce

Run from the lane root in Bash on the pinned macOS host.

```bash
source "$PWD/lane-env.sh"
cd "$LANE_ROOT/laser/examples/exact3/store/api"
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

The differential harness here has 246 source lines plus 353
shared lines in store/api/oracle. The adapter has 284 local
lines plus 29 shared lines. Counts exclude the entry script,
mutation data, vectors, generated bindings and original Rust declarations
and tests copied at build time. No scaffolding counts as a port.
