# Actor wire v2

| Rust interface | K counterpart | State and lifetime |
|---|---|---|
| budget, DecodeBudget, default, sandboxed_widget, first_party_remote | WireLimits, wire_limits | K value holds max_bytes, max_text, max_alloc_bytes, max_items and max_depth |
| check_bytes, check_text, check_alloc, check_items, check_depth | wire_check with field 1 through 5 | Pure K check, remaining input bounds allocations and items |
| BudgetError, WireError, From | WireResult | K returns field, value and limit for budget errors, tag and details for version, truncation, trailing data, unknown message or variant, bool and UTF-8 |
| track, track_with_strings, CumulativeBudget, sandboxed_widget, first_party_remote | WireTracker, wire_track, wire_preset | Private K counters reset for each decode pass |
| charge_bytes, charge_alloc, charge_items, charge_string, enter_depth, exit_depth | wire_charge | K commits on success, exit saturates at zero |
| alloc_used, items_used, strings_used | tracker counters and wire_trace | Snapshot after each attempt |
| VERSION, MAX_PAYLOAD, MAX_TEXT, MAX_ALLOC_BYTES, MAX_ITEMS, MAX_DEPTH | wire schema constants | Immutable protocol data from actor_v2.toml |
| OwnerLife, DeliveryVerdictTag, EffectClassTag, StrictStateTag, each decode | wire_variant | Table order supplies ordinal and enum name |
| Envelope, Message, encode, decode | wire_encode, wire_decode | K allocates field offsets, checks lengths and publishes the result into caller storage |
| StreamDeltaMsg, GrantCredit, RetireCarrier, Prepare, Ack, StatelessCall, StatelessReply | schema rows by message id, ordered fields | K owns scalar slots and text and byte ranges |
| PAGE_MODULE, build.rs | wire_generate | K reads the pinned table syntax and emits schema and ES module. Host owns file I/O |

The oracle directory contains test scaffolding only. No handler retains borrowed memory.

## Reproduce

Run from the lane root. The other three crates reuse the test drivers here.
Use a registry cache containing the pinned crates. This lane has it in scratch
after one Cargo fetch. For a new scratch directory copy the populated Cargo
registry cache and index into scratch/cargo-home/registry first.
The reduced workspace copies the six unchanged packages, prunes the pinned
lock with offline metadata and adds four comparison binaries. All builds are
offline and locked. No Rust harness participates in a K implementation.

```bash
source "$PWD/lane-env.sh"
cd laser/examples/exact3/engine/wire
./check.sh
./check.sh bench
```

The joined source takes the schema first. Message id zero denotes the
envelope. Use table order for fields. Each variable field stores its
offset in the top 32 bits and length in the low 32, into a separate byte
buffer. On decode, code zero publishes the id and field count in value
and limit. On encode it publishes the byte count in value. Code 14
rejects insufficient space or invalid representation before publication.
No work survives a trap. The build host passes the original table bytes
to K and saves its two outputs. It supplies disjoint storage for each call.

The oracle and shared drivers comprise 851 lines, plus 222 lines under
oracle/adapter. Neither counts toward coverage. The scratch adapter
retains the generated public Rust declarations, replaces the build script,
forwards all methods and converts between field slots and Rust storage.
The preset constructors are runtime calls in this adapter. Rust const
evaluation of those calls is unavailable. The reference tests and actor
API do not need const construction. The adapter copies buffers and
allocates native output storage. It never participates in the K library.
