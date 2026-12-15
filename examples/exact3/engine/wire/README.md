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
| PAGE_MODULE, build.rs | wire_generate | K reads actor tables and emits schema and ES module. Host owns file I/O |

The oracle directory contains test scaffolding only. No handler retains borrowed memory.

## Reproduce

Run `./check.sh k` here to verify and build committed K without a Rust
tree. Set LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR and CARGO_TARGET_DIR
to absolute paths. Use clang and Node on PATH. Wasm linking and execution
require wasm-ld. Both targets undergo Lean verification even if it is absent.

For `./check.sh` also set RUST_TREE to the Exact3 pin and provide Rust
1.100.1, Cargo with a populated offline cache, Python 3, Git and llvm-ar.
The driver honors CARGO_HOME or uses Cargo's default. It creates private
workspaces under CARGO_TARGET_DIR/exact3-check, resolves the package
subset offline and builds with --offline --locked. It rewrites evidence.json.
Run `./check.sh bench` for paired samples. Shared drivers live under
engine/wire/oracle relative to examples/exact3.

Keep the reference and integration target directories separate.
The reference builds under exact3-check/wire/cargo-reference, the
adapter under exact3-check/wire/cargo-adapter. Cargo can reuse the
other workspace's build script if their targets coincide.

The page module check needs Bun. The build passes local actor_v2.toml
to K, then compares both outputs with schema.lsrk and wire.mjs before
compiling the runtime. wire_generate provides 16 KiB of workspace.
For larger tables use wire_generate_with and supply disjoint workspace
and output large enough for the normalized table, expanded paths and
final output. Zero signals rejection or exhausted capacity.

The joined source takes the schema first. Message id zero denotes the
envelope. Use table order for fields. Each variable field stores its
offset in the top 32 bits and length in the low 32, into a separate byte
buffer. On decode, code zero publishes the id and field count in value
and limit. On encode it publishes the byte count in value. Code 14
rejects insufficient space or invalid representation before publication.
No work survives a trap. The build host passes the original table bytes
to K and saves its two outputs. It supplies disjoint storage for each call.

The adapter derives Rust declarations from the committed K schema,
replaces build.rs, forwards methods and converts field slots to Rust
storage. Preset constructors call K at runtime. The adapter therefore
cannot use Rust const evaluation for those methods.

## Scaffolding

The local oracle has 1,365 lines including vectors, manifests and test
drivers. A further 242 lines under oracle/adapter provide integration
scaffolding. Both counts exclude ported code. Shared drivers are counted
once under wire. See [the audit response](AUDIT-RESPONSE.md) for limits.
