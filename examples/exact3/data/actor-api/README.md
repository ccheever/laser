# exact-data-actor-api

The rows include all fields and variants. See coverage.csv for implementation status.

| Rust item | K interface | Owner |
|---|---|---|
| Ack, BudgetError, DecodeBudget, Envelope, GrantCredit, WireMessage, OwnerLife, Prepare, RetireCarrier, StatelessCall, StatelessReply, WireError, WIRE_VERSION_V2 | Rust types of the exact-engine-wire dependency. K calls wire_add (vendor/wire/budget.lsrk) and wire_valid (vendor/wire/utf8.lsrk, over base_validate from vendor/base/text.lsrk) | Wire dependency and caller-owned values |
| InstanceKey | model path identity | Model dependency, re-export only |
| DEFAULT_MAX_ORDERING_CURSORS | ACTOR_DEFAULT | K constant |
| DurableOpId, EffectClass | u64, ActorEffect tag and strict fields with UTF-8 key | Caller value |
| StrictState, begin, prepare_preconnect, can_send_request_bytes | actor_strict initialization, prepare and query | Caller holds returned state, K determines send authority |
| on_store_commit_ok, on_store_definite_refusal, on_store_indeterminate_failure | actor_strict store events | K replaces state only on success |
| authorize_external_attempt, on_external_ack_lost, on_external_settled | actor_strict external events | K checks stage and attempt identity |
| reconcile_store_committed, reconcile_settled, reconcile_retry_committed, reconcile_reverted | actor_strict reconciliation events | K distinguishes store and external uncertainty |
| PassthroughGrant, StreamDelta | Actor command fields and wire envelope | Caller loans input, K copies retained data |
| ActorError, From<BudgetError>, DeliveryVerdict, ResumeOutcome | actor_budget_error, actor_transition, result codes and delivered prefix | K decides errors and progress, caller receives exported values |
| ActorDoor, new, register_stream, grant_credit | actor_door creation, registration and credit operations | K owns stream index, lifetime, credits, sequence and cancellation history. Caller supplies public configuration |
| set_owner_life, reissue_grant | actor_door lifetime and reissue operations | K fences grants and clears queues |
| admit_delta, resume_stream | actor_door admission and resume requests and acknowledgements | K owns cursor keys, queued bytes, charging and publication. Caller runs supplied callbacks |
| sign_out, retire_carrier, finish_open_handle, open_handle_count | actor_door epoch and handle operations | K owns epoch updates and transfers handle list on retirement |
| committed_count, queued_count, last_seq, remaining_credits | actor_door stream projection | K returns a snapshot or missing stream |
| ActorResponsePredicate, check_reply_admission | actor_predicate | Borrowed fields and maps, K selects the first failed admission |

Backing storage is private to a door. Scratch for a rejected call is discarded.
A callback refusal publishes only an already acknowledged resume prefix.

## Running

Set `LASER`, `LASER_LEAN_CHECK`, `LASER_CACHE_DIR` and `CARGO_TARGET_DIR`
to the compiler, checker and writable build locations. For full runs set
`RUST_TREE` to the pinned Exact3 tree. Use `CARGO_HOME` for the populated
offline registry if it is outside the default location. Keep Cargo, rustc,
Node and Python 3 on PATH. Set `K_PIN` or `LASER_PIN` to the compiler commit.
The check records the binary digest and calls `rustc --version` in the Rust
tree. It uses Cargo's artifact list, with release LTO disabled when the
standalone oracle links those libraries. Use separate target directories
for concurrent workspaces. They can otherwise invalidate each other's
artifacts while a test runs.

Run `./check.sh` to regenerate Rust results, compare the committed snapshot,
verify K with Lean, run all three test arms, reject mutations, run wasm32
and exercise the scratch adapters. The script writes
`$CARGO_TARGET_DIR/k/actor/evidence.json` and returns nonzero if a dependent
fails. The checkout stays unchanged. `./check.sh record` writes a candidate
vectors.txt beside the generated evidence and tests that candidate. Review
and copy a changed snapshot to oracle/vectors.txt before the normal run.
Publish the normal run's evidence.json in this directory after review.
`./check.sh k-only` uses the committed vectors with no Rust tree, verifies
the library and runs all three arms and wasm32. `./check.sh bench` reports
alternating timings plus combined and separate peak RSS.

The generated comparison installs the adapter in scratch and compares
it with stock Rust. For each generated binding, a second run makes that
binding return zero early. Every such run must fail. The main comparison
then checks one million seeded examples per input format. See research.md
for the domains and limits.

For the separate mutation sweep run `python3 ../../explore/oracle/audit_mutations.py`
from this directory with `kmutate` on PATH. It compiles a small driver
against this checkout's compiler crates, so the checkout must match the
compiler pin. The driver reads oracle/order and oracle/vectors.txt from
each disposable copy and evaluates every test with the checked Pilot.
The sweep uses seed 1 and at most 40 faults per implementation file.
It compares the results with oracle/kmutate.tsv.

The actor check uses the common driver in `../../explore/oracle`. The JS
dependent also needs the pinned TypeScript tools in `EXACT_TS_TOOLS_DIR`.
Provide a short writable `TMPDIR` for the session's Unix socket paths.

## Boundary

K takes a zeroed, exclusive word region, which the adapter grows on 99 and
drops with the door. An offset survives relocation. The operation array has
22 words. Slots 0–7 are operation, stream, account epoch, carrier generation,
retired flag, text and byte budgets and cursor limit. Slots 8–14 carry grant,
correlation, epoch, generation or version, shape, sequence or item count and
payload or byte count. Slot 15 acknowledges a callback. Slots 16–21 carry
context, the reissued stream ID and continuation offsets. Requests 40, 41 and
42 mean validate, deliver and resume the front frame. Only acknowledge a
successful validation or delivery. Resume also accepts a negative acknowledgement.
The adapter invokes the caller and exports the resulting typed values. Its
mutex permits shared queries and never spans a callback.

The model and wire re-exports keep their Rust types at the boundary. InstanceKey
is opaque here. The joined K dependency subset is wire UTF-8 and budget arithmetic.
K converts BudgetError and selects the exact transition string. Rust lends
the static field and provides storage with the required lifetime. It passes
Option debug spellings to K for the protocol violation diagnostic. Predicate maps
come from typed strings, with little-endian u32 byte lengths. The packed buffers
are limited to u32::MAX bytes. An oversized field or table returns
BudgetExceeded for actor_predicate_bytes before conversion. These buffers
and continuation words are private adapter data, never a public wire protocol.

The four K source files total 490 lines. Excluding vectors and manifests,
the local oracle, probes, replay helpers and benchmark use 927 lines, the consumer
check uses 45, the adapter uses 441 and check.sh uses 4. Shared scripts are
counted in explore/README.md.
