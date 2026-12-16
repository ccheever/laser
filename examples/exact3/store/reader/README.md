# Independent recovery

Experimental interface for exact-store-reader. Coverage tracks implementation separately.
All names below have the prefix sr. A read borrows an immutable directory for one call.
K owns parsing, status precedence, scratch allocation, merging, and publication.
The caller owns the input bytes and return buffer. A capacity failure discards the
unpublished result. The Rust oracle is test scaffolding.

| Rust | K interface and owner |
|---|---|
| Outcome New, Store, NotAByteStore, Unsupported { format }, DifferentStoreKind { found }, CannotRecover(Rule) | sr result tag and payload, published by read |
| Store rows, epoch, last_commit, runs, logs, reserved, debris | srStore counters and ordered sequences, merged by recovery |
| Rule NoManifest, Manifest, Missing, Header, FirstUnit, LostFlushed, Entries, Sequence, RunFooter, RunIndex, RunBlock | sr rule codes in declaration order, chosen by decoder |
| read | sr_read, K owns slot selection and recovery |
| read_numbered_directory | sr_directory, K owns format detection and name conversion |
| native_directory | sr_native_directory, K verifies partition and formats store identity |
| NativeHead generation, root, next, logs, files, identities, frames, ends, commit, durable, synced | srSelection and a 16-word result, decoded from immutable slots |
| native_head | sr_native_head, K validates slots and chooses generation |
| native_log_end | sr_native_log_end, K owns segment walk, end and clean flag |
| read_native | sr_native, K owns tables, values and reconstructed logs |
| read_native_synced | sr_native with mode 1, K owns truncation and durable fallback |
| read_native_moving, NATIVE_READ_ATTEMPTS | sr_moving, SR_ATTEMPTS, K owns retry count and snapshot selection, caller supplies snapshots |

## Running

Set LASER, LASER_LEAN_CHECK, CARGO_TARGET_DIR and LASER_CACHE_DIR to the
tool and output paths. Set RUST_TREE to the Exact3 source root for checks
and measurements. Supply K_PIN or LASER_PIN for a standalone compiler
outside its repository. The harness also recognizes the coordinator's
compiler pin file. Use absolute paths for tool and output locations.

Run `./check.sh build` for a standalone native build without the Rust
sources. Run `./check.sh` for the differential, Lean, Wasm and integration
checks and evidence.json. `./check.sh bench` runs one optimized workload.
Generated bindings and vectors live under CARGO_TARGET_DIR.
The reader option `./check.sh --compact` skips the bulk numbered Pilot
sweep. It keeps all native replays, both adapters and both longer searches.

## Transport and ownership

The file-number API borrows concatenated bytes and ordered (id, byte length)
u32 pairs. Named APIs borrow concatenated UTF-8 names, data and pairs of name
and data lengths in Rust map order. Only the caller holds these snapshots.
The K arena holds offsets for continuations, logical records, pages, keys,
inline values and resolved pointers. The reader alone validates identities,
CRCs, ordering and intervals and merges the sorted rows. All arenas die on
return. Inputs and scratch offsets are u32 inside one arena, so a store's
bytes must total under 2^31 (the arena's 2,147,483,647-element limit;
BLOCKERS.md). native_log_end takes its offset and the moving read its
attempt count as u64, as Rust does; an offset at or past the log's end
answers (offset, clean) as Rust's does. Probe copies made while scanning a
log are released before the next probe, so scratch stays linear in the input.

The status is 0 for a new store, 1 for published store, 2 for foreign bytes,
3 or 4 for a different store kind, 10 through 20 for recovery rules in Rust
order, and 65536 plus the format for an unsupported version. Status 21 means
capacity failure and 22 means invalid transport. A store starts with epoch
and last commit as little-endian u64, then five u32 words for reservation
(zero for absent), runs, logs, debris and row count. File numbers follow in
those three groups. Each row is two u32 lengths followed by key and value.
A short destination gets no partial store.

A moving read holds the first slots image outside the library across requests.
Progress starts at two zero words; fewer than two, or a second word above 1,
answers 22. The adapter calls the supplied snapshot
function on demand. K returns 23 to request a fresh view and 24 to replace the
retained slots with that view and continue. K counts attempts and chooses
when to try the durable head. The ABI represents a u128 partition by two u64
halves and uses byte slices for the store identity.

The Rust sources in oracle construct inputs, serialize vectors and translate
the generated ABI. They do no K recovery work. The adapter replaces public
bodies in a scratch copy. The seeded build also substitutes read_seeded,
unpack_log and both private range predicates. The reference test files stay
unchanged for integration. K negative controls are generated only for tests.
Counting .rs, .py, .sh, .js and .lsrk files, the oracle outside the adapter
has 3,346 lines (the generator in oracle/generated is 2,063 of them) and the
adapter has 396, excluding generated bindings and vectors (oracle/budget.lsrk,
the vector archives). None counts toward the port.
