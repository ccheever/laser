# exact-data-actor-api

The rows include all fields and variants. See coverage.csv for implementation status.

| Rust item | K interface | Owner |
|---|---|---|
| Ack, BudgetError, DecodeBudget, Envelope, GrantCredit, WireMessage, OwnerLife, Prepare, RetireCarrier, StatelessCall, StatelessReply, WireError, WIRE_VERSION_V2 | vendor/wire codec, wire_check, life and version tags | Wire dependency and caller-owned values |
| InstanceKey | model path identity | Model dependency, re-export only |
| DEFAULT_MAX_ORDERING_CURSORS | ACTOR_DEFAULT | K constant |
| DurableOpId, EffectClass | u64, ActorEffect tag and strict fields with UTF-8 key | Caller value |
| StrictState, begin, prepare_preconnect, can_send_request_bytes | actor_strict initialization, prepare and query | Caller holds returned state, K determines send authority |
| on_store_commit_ok, on_store_definite_refusal, on_store_indeterminate_failure | actor_strict store events | K replaces state only on success |
| authorize_external_attempt, on_external_ack_lost, on_external_settled | actor_strict external events | K checks stage and attempt identity |
| reconcile_store_committed, reconcile_settled, reconcile_retry_committed, reconcile_reverted | actor_strict reconciliation events | K distinguishes store and external uncertainty |
| PassthroughGrant, StreamDelta | Actor command fields and wire envelope | Caller loans input, K copies retained data |
| ActorError, From<BudgetError>, DeliveryVerdict, ResumeOutcome | Actor result codes, context fields and delivered prefix | K decides errors and progress, caller receives exported values |
| ActorDoor, new, register_stream, grant_credit | actor_door creation, registration and credit operations | K owns stream index, lifetime, credits, sequence and cancellation history. Caller supplies public configuration |
| set_owner_life, reissue_grant | actor_door lifetime and reissue operations | K fences grants and clears queues |
| admit_delta, resume_stream | actor_door admission and resume requests and acknowledgements | K owns cursor keys, queued bytes, charging and publication. Caller runs supplied callbacks |
| sign_out, retire_carrier, finish_open_handle, open_handle_count | actor_door epoch and handle operations | K owns epoch updates and transfers handle list on retirement |
| committed_count, queued_count, last_seq, remaining_credits | actor_door stream projection | K returns a snapshot or missing stream |
| ActorResponsePredicate, check_reply_admission | actor_predicate | Borrowed fields and maps, K selects the first failed admission |

Backing storage is private to a door. Scratch for a rejected call is discarded.
A callback refusal publishes only an already acknowledged resume prefix.

## Running

Source the lane environment, then run `./check.sh`. The script requires the pinned
workspace and compiler, cached dependencies, llvm-ar and Node. It uses the
shared driver in `../../explore/oracle`. Cargo builds in scratch. `record` refreshes
the snapshot, normal mode requires byte identity, and `bench` times strict
authorization. Full mode writes evidence and exits nonzero for failing dependent
suites. See research.md for the reference runs.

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
BudgetError conversion preserves the same field, value and limit. Static error
strings and Option debug spelling are Rust presentation data. Predicate maps
come from typed strings, with little-endian u32 byte lengths. The packed buffers
and continuation words are private adapter data, never a public wire protocol.

Scaffolding in lines, excluding vectors and manifests, is 508 for local oracle
and benchmark, 415 for the adapter and 19 for check.sh. Shared scripts are
counted in explore/README.md. The three original K source files total 453 lines.
