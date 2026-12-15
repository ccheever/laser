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
