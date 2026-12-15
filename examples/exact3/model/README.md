# exact-model in Laser K

Experimental port of Exact3 fa6a2bcc. The reference and its test explorer stay
unchanged. See coverage.csv for implemented scope. This interface plan precedes
the implementation. Names below use the model_ prefix for functions and Model
for types. Each row includes the public fields and variants of the named items.

| Rust item | K counterpart | Owner |
|---|---|---|
| lib.rs exports and fixtures module | fixed source join, model_run | K compilation unit |
| State, Reads::new/get/finish | sorted key/value lists, model_read and turn ledger | session owns committed map, turn owns snapshot reads |
| OwnerId, Ticket | u64 | session allocators |
| OwnerKind, Life, Owner | numeric tags and owner rows with id, parent, kind, key, life | session |
| InstanceKey::new/child/owner_key/create_command | model_instance, model_child, model_owner_key, model_create_command | K path store owns framed UTF-8 segments, caller owns exported value |
| InstanceKey::reload_compatible/reload_compatible_with_slots | model_compatible, model_compatible_slots | borrowed paths and slot declarations |
| Recovery, Kind, Class | kind tags 0..3 (one, stream, recover, unknown), model_durable | intent |
| Capability, CapabilityInfo, both ticket/session/generation/owner/kind/class and Capability::info | model_capability lookup, identity columns and model_durable, copied observation fields | only the session issues authority |
| Source, Write, Ordering, Intent, Proposal | source triples, write and intent rows, two ordered lists | turn until commit, then session history |
| Answer, Completion, Input | ModelCommand fields and accepted completion rows | caller input copied at admission |
| App::initial/durable_keys/propose/laws | model_initial, model_kept, model_propose, model_laws | K app selected at construction, reads only via ledger |
| SyncCall and ALL, PressMode, Call | closed mode table (post then Boot, PlanSwap, Resize, Agent, Press), session press flag | command and session |
| Command::from_text/to_text | ModelCommand, model_command, model_command_text | K decoder and writer |
| Verdict and ALL, delivered, fix | declaration-order tags, model_delivered, model_fix | immutable K tables |
| Status, Work, CapabilityView | work rows with next, status, transport and immutable identity, intent, operation | session and release ledger |
| Outcome, RequestRecord, HeldWork | request rows with tickets, accepted replies, source, turn and outcome, ordered held list | session |
| Observation, Response | model_observe, per-step observations including waited drains, record and verdict | K publishes owned bytes to caller |
| DoorSubject::step/observe/records/state_key | model_step, model_observe, model_trace_text, model_state_key | K session owns history and future state |
| Model::new/capability/deliver | model_new, model_capability, model_deliver | K session owns counters, queue and barriers |
| Model::into_durable/from_durable | model_end and model_checkpoint_text, restore-from in model_step | K filters world, caller retains checkpoint bytes across destruction |
| DurableState::to_text/from_text | model_checkpoint_text, model_checkpoint | K checked durable world |
| fixtures::SOURCE, Fixture::ALL/from_id/setup/model and App | source 1 0 1, scenario tags 0..9, model_fixture, model_setup, model_new and app functions above | K fixture provider |
| Record, Schedule::to_text/from_text | turn rows, model_schedule_text and model_schedule | K replay history and input store |
| trace_text, parse_trace, request_text, parse_requests | model_trace_text, model_parse_trace, model_request_text, model_parse_requests | K version 2 codec |
| serde derives on InstanceKey, Kind, Recovery, CapabilityInfo, Source and Verdict | model_serde field and variant codec | K validates and encodes protocol values |

## Ownership contract

The host loans disjoint backing slices for one replay. K allocates rows,
constructs and owns every session, gates commits, controls publication and
reclaims the region at the end of the call. A rejected command is an ordinary
record. Storage failure discards the unpublished replay. Retry with a larger
loan and the same schedule. No clock, transport, filesystem or global state is
part of a model. Direct carrier delivery must use the issuing session's
identity. A caller must provide disjoint session namespaces and leave space in
identity counters. The oracle directory is test scaffolding only.

From this directory use Bash. Run `bash oracle/reference.sh` then
`bash oracle/slice.sh`. The reference needs the registry versions in
oracle/model.lock cached. oracle/verdict.rs compares the generated binding
to the original crate. The CSV uses the brief's counts, including the
empty line after each file's final newline.
