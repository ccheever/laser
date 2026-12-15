# exact-model in Laser K

Experimental port of Exact3 fa6a2bcc. K owns the executable model and
version 2 formats. The library has two public functions, `model_run` and
`model_delivered`. The table maps Rust types, fields, variants and methods
to private K rows, tags and functions. Row offsets are internal to one call.
See [coverage.csv](coverage.csv) for the evidence by file.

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
| Answer, Completion, Input | command payloads and accepted completion rows | caller input copied at admission |
| App::initial/durable_keys/propose/laws | model_initial, model_kept, model_propose, model_laws | K app selected at construction, reads only via ledger |
| SyncCall and ALL, PressMode, Call | closed mode table (post then Boot, PlanSwap, Resize, Agent, Press), session press flag | command and session |
| Command::from_text/to_text | command rows, model_command, model_command_text | K decoder and writer |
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

## Calling the library

Pass writable scratch words (`m`), UTF-8 input (`data`), writable output
bytes (`dst`), operation (`mode`), initial session namespace (`session`)
and selector (`press`) to `model_run`. For schedule execution, choose 0
for posted and 1 for synchronous presses. Fixtures use namespace 100.
The high half of the u64 return is the status, the low half is the
published byte count. Status 0 succeeds. Status 1 leaves the output
unchanged and means to retry from the beginning with larger slices.
Other statuses carry UTF-8 diagnostics. Discard all scratch on return.
A trap discards the call with unknown charge. Calls retain no pointers.

| Mode | Input and result |
|---|---|
| 0 | Version 2 schedule to trace |
| 1–5 | Parse and re-emit a schedule, trace, request log, durable hex image or command respectively |
| 6 | Verdict ordinal in `press` to repair text. Use `model_delivered` for the corresponding spent flag |
| 7 | Schedule to observations in turn order, waited first, then a line containing `---` and the full trace |
| 8–9 | Schedule to consuming checkpoint or opaque search key |
| 10 | Fixture ordinal in `press` to setup commands |
| 11 | Schedule to last observation, including the empty schedule |
| 12–13 | InstanceKey JSON to owner key decimal or creation command |
| 14 | Two keys and two JSON string arrays, separated by spaces, to slot compatibility as 0 or 1 |
| 15 | Parent key and child parameters as two keys. The latter supplies zero or one appended row segment |
| 16–21 | Read and emit InstanceKey, CapabilityInfo, Source, Kind, Recovery or Verdict JSON respectively |
| 29 | Diagnostic index in `press` to text |

The K engine binds the four app operations in the joined source. This
build selects among all ten supplied apps. A new app requires K dispatch
code and rebuilding. The Rust adapter supports `Model<Fixture>` and the
tested door interface. Arbitrary Rust app callbacks, const evaluation of
the verdict helper and a Rust no_std adapter are outside this experiment.
K handles the six concrete serde schemas. Input objects must have the
declared fields. There is no general Serializer plug-in API. The search
key is for equality inside a build. Its bytes differ from Rust Debug.

## Reproduce

Use the lane checkout, the installed macOS 26.5 SDK, Python 3, Node,
Clang, the pinned Laser and Lean tools, and Cargo with the pinned
registry entries cached. The scripts use offline locked Cargo builds.

```bash
source /Users/ccheever/k-port/lanes/model/lane-env.sh
cd "$LANE_ROOT/laser/examples/exact3/model"
bash check.sh
bash check.sh bench
```

The first command after changing directory generates vectors, checks
both targets, runs all three Laser test arms, mutations and integration,
and writes [evidence.json](evidence.json). The separate benchmark prints
raw paired times and peak process RSS. Generated bindings, inputs,
binaries and disposable Rust workspaces stay in lane scratch. The
original Rust tests and explorer stay unchanged. An instrumented copy
collects inputs only. Rust answers come from the unmodified reference.
The adapter retains Rust transport types, typed field conversion,
serde_json for the test bridge, an input log and the last returned
observation. K replays that log to reconstruct the session on each call.

## Accounting

The library contains 2,167 lines of K. Scaffolding is excluded from the
port totals. Physical line counts include blank lines and comments.

| Scaffolding | Source lines | Manifest and lock lines |
|---|---:|---:|
| check.sh | 44 | 0 |
| oracle/ excluding adapter | 1,129 | 196 |
| oracle/adapter/ | 973 | 119 |

The shared observation decoder in oracle/subject.rs is counted once
under oracle/. The adapter includes 733 Rust lines for typed bridging,
44 K lines for a test-only row interface and 196 script lines including
fault injection. The CSV uses the assigned Rust counts, including the
empty line after each final newline.
