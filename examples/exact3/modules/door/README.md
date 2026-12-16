# Module door

This experimental port runs the door and module doubles tests against
native K. [Coverage](coverage.csv) separates complete source files from
partially ported ones. Rust remains the shipping implementation.

## Ownership and lifetime

The session, its replaceable lease manager, the coordinator registry,
handle table, each stream, view gate and published snapshot store have
independent DoorStores. Row zero carries the current result. The schema
prefix stays in place. After the host consumes each result, K archives
events and resolved IDs separately and compacts pending arguments,
contexts and temporary strings. Row indices in this region expire at
collection. K also repacks overwritten durable and snapshot payloads.
Streams reuse ring slots. Released handle slots record release order.

The permanent symbol dictionary, caller-visible histories, journals and
arena capacity can still grow with use. Tables use u32 offsets subject
to the [compiler's native limits](BLOCKERS.md). Dropping an owner frees
all its arenas.

The generated native interface passes scalars and synchronous slices.
The private step interface takes a command and twelve u64 words. Commands
0 through 7 inspect or intern rows, 10 through 17 operate on handles,
20 through 39 manage streams and 40 through 49 manage views. The 50 and
60 ranges serve coordinator and lease actions. The remaining commands
load typed inputs and apply session operations. Read [owner.lsrk](owner.lsrk)
and [the command guide](oracle/README.md) together for the command layouts.
Clients must use valid private packets. Untrusted text goes through UTF-8
validation. Expected refusals are returned as statuses. A trap invalidates
the owner. Cloneable tables copy rows, symbols, binary data and temporary bytes into a fresh owner.

Lease admission, queue drain and cancellation run inside K. K orders the
rows for transfer between owners and rebuilds edges by lease or waiter ID.
Rust holds the two exclusive borrows and copies requested spellings.
Replacing the public manager leaves the session and pending calls intact.
Keys from a caller's ordered set retain that order.
K constructs dotted validation fields from the JSON ancestry, skipping array indices.
K orders effective operation keys by package and resource. It validates
typed bytes from the actual borrowed buffer lengths, selects and validates
operation results, requests predicate evaluation from the schema K module
and applies the result before publishing a wake or a resolution.

## Public interface

The four public modules map to the K files of the same name. The table
groups overloads by receiver. Row fields correspond to the named Rust
fields, with integer tags for variants, u64 identities and u32 indices.
The final column names the writer.

| Rust type or item | K representation or entry | Owner |
|---|---|---|
| Binding, PermissionState, CallOrigin | binding, permission, origin tags | session or caller |
| CallOrigin::allows_interactive_auth | door_interactive | pure |
| AvailabilityState, is_callable | support row, door_callable | session |
| CallContext, CallbackAuthority, PendingCall | request and context rows | session |
| PROTOCOL_VIOLATION, DoorError, DoorTraceEvent | door_invalid_path, door_reason, status and door_event rows | producing operation |
| SessionGrants, allow_capability, allow_path_prefix, allow_url_origin, check_spec | capability and scope rows, door_allow, door_grant | session |
| PackageSessionBinding | provider and linked slice rows | session |
| ModuleDoor, new, bind_package, binding_of, availability | door_session, door_catalog, door_bind, door_availability, ms_host_support_table_generate and ms_host_support_table_evaluate_declared_support | session |
| run_opted_in_activations, end_prewarm, is_activation_started | door_activation | session |
| admit_call, ByteArgs, admit_call_with_bytes | door_start, door_admit, borrowed name and byte counts, door_admit_bytes, door_bytes | session |
| cancel_call, retire_stale_call | door_cancel | session |
| issue_callback_authority, deliver_callback | door_callback | session |
| settle_durable, lookup_durable | door_durable | session |
| begin_busy, end_busy, has_runnable_busy_work | door_busy | session |
| publish_value, record_view_command, acknowledge_view_mount, retire_view | snapshot and view commands plus trace publication | session |
| destroy, advance_generation, is_destroyed | door_session | session |
| pending_call_count, pending_call, holds_grant, trace | request and event queries | session |
| register_response_predicates, deliver_reply, deliver_reply_waking, complete_call | predicate blob rows, door_resolve and ms_evaluate_response_predicate | session |
| HandleId, SharedHandleRecord, HandleTable | u64 identity, handle and release rows | handle table |
| allocate, retain, validate_for_consumer, release, destroy_session, active_count, released_order | door_handle, door_borrow and door_released | handle table |
| LeaseId, WaiterId, WokenWaiter, Admission | u64 identities, wake rows, admission tags | lease manager |
| SuspendedLeaseToken, ActiveLease, QueuedWaiter | epoch snapshot, active and waiting rows | lease manager |
| HostCoordinatorRegistry, register, policy, can_acquire, mark_acquired, mark_released, destroy_session, active_holders | door_coordinator | host registry |
| LeaseManager, admit, release, suspend_non_reentrant, resume_non_reentrant, cancel_without_lease, is_cancelled, is_active, queued_len, destroy_session | door_lease, door_send and door_receive | lease manager |
| HostClockMode, StreamRefusal | clock and completion tags | caller |
| LatestValueStream, new, push, armed_deadline_ms, on_display_frame, on_clock, end, is_ended | door_latest | latest stream |
| LosslessStream, new, push, drain_batch, end_clean, pending_len, terminal_error | door_stream | lossless stream |
| LossTolerantRecord, LossTolerantStream, new, push, drain_batch, end, has_pending_gap | item and gap rows, door_stream | loss tolerant stream |
| ViewIncarnation, ViewCommandIntent, DiscardedViewCommand | target, journal and discard rows | view gate |
| ViewCommandGate, record_on_commit, acknowledge_mount_revision, retire_incarnation, on_plan_reload, replay_for_restore, pending_len, discarded | door_view | view gate |
| PublishedSnapshots, publish, freeze_turn, read, snapshot_map | door_snapshot | snapshot store |

## What still crosses Rust

The adapter projects public Rust types including JSON trees, errors and
references. It lazily materializes reference targets for pending calls, bindings,
durable completions, handle records, snapshot maps, discarded commands,
release order and traces. K retains the underlying typed values and makes
the state decisions. K selects payload slots, clone and drop order and
the named terminal policy in door_stream_compare. Rust keeps arbitrary T,
calls Clone, Drop and PartialEq and invokes the supplied closure.
The public grant builder sends indexed buckets to door_allow and
materializes the resulting Rust collections. The schema library validates
schemas and generates ordered support rows, including digests.
K consumes those rows directly. The shared DoorTrace declaration lives
in [door_fields.lsrk](door_fields.lsrk). The K
trace writer handles admission errors. Public session ID, generation,
target and prewarm fields are read back on calls that consume them.

Five source rows retain generic serde derives and are partial under the
serialization audit. See [the type inventory](BLOCKERS.md). The runtime
auth check in lib.rs calls K. Rust constant evaluation cannot call this
binding. Rust also provides user-defined
payload operations, Rust object layouts and borrow lifetimes. There is
no claim for private Debug output, thread traits or a Wasm host ABI.
The full K replay runs in Wasm with internal arenas. See [the study](research.md) and [probes](BLOCKERS.md).

## Checks

Use LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR and CARGO_TARGET_DIR for
the pinned compiler, checker, cache and dedicated build directory. The
full comparison and benchmark also take RUST_TREE, RUSTUP_TOOLCHAIN,
EXACT3_PIN and K_PIN (or LASER_PIN) from the environment. From this
directory run

```sh
./check.sh
./check.sh bench
env -u RUST_TREE ./check.sh k-only
```

The driver makes a disposable Exact3 copy under door-check beside
CARGO_TARGET_DIR. It replaces that copy on each run. Each Cargo invocation
uses --offline --locked. The new evidence.json, scaling.json and baseline.json stay
in that output directory. The generated vectors.txt and skip.json must
match the committed fixtures. To refresh evidence after a verified run,
copy them to evidence.json, oracle/scaling.json and oracle/baseline.json here.
The K-only build runs Lean, native ABI checks, the three replay arms
and both Wasm builds against the committed vectors in door-k-only. To
assemble the owner alone, follow [run.py](oracle/run.py). Join the
[ordered files](order) with local imports stripped and records private,
then prepend the DoorTrace import and place its declaration file next to
the assembled owner. The [evidence](evidence.json) gives the build command. The schema dependency has its own manifest.
The integration script extracts declarations only and byte-compares both
test files. Two negative controls bypass the common K command channel and
invert the live-session gate. Both must fail tests in both packages before
the positive integration can pass. After the ordinary comparisons,
a separate instrumented build checks each public Rust method against
thread-local counts of actual returns from the generated K bindings.
Then, one method per process, the generated wrappers skip K and return
default scalars. Each skip must change output or fail a comparison with
Rust in vectors.rs or [ownership.rs](oracle/ownership.rs).

The predicate probe compares two public deliveries against Rust. The
instrumented schema binding records the actual answer on each return.
Flipping only a refusal must turn that delivery into a success. Flipping
only an acceptance must cause a protocol violation. The bytes replay
checks both orders of a duplicate pair with one oversized copy and
compares the corresponding single-buffer cases. See the [audit
response](AUDIT-RESPONSE.md) for the controls and measurements.

The driver verifies a complete Laser test report for every replay and
directed batch, including individual test names and outcomes. An entry
error or exhausted Pilot fuel fails the check.
The check first verifies every vendor/base file against the newest published
snapshot. The generated differential compares
one million support tables with truncations, one million paths, one
million URLs and every Unicode scalar for
Debug escaping, upper case and lower case. A further
million invalid UTF-8 loans must be refused by all three text entry points.

Run `./mutate.sh` for the default sample on every local implementation
file, or `./mutate.sh views.lsrk` for one file. It replays the committed
vectors and private boundary cases in each copy. Raw results go under
door-mutations beside CARGO_TARGET_DIR. See the [sample counts](oracle/mutations-report.tsv)
and [survivors](mutation-survivors.tsv).
To reproduce the expanded audit samples run
`KMUTATE_MAX=200 ./mutate.sh bytes.lsrk reply.lsrk` and
`./mutate.sh storage.lsrk owner.lsrk`. Other rows preserve their
previous compiler pin. A surviving edit can give kmutate a nonzero
exit even when equivalent.

The adapter has 2,538 Rust lines. The harness has 2,643 Rust lines,
1,896 lines of Python, K and JavaScript, and 23 shell lines in the two
launchers. These counts use wc -l. The 41 mutation specifications,
generated bindings, extracted declarations, vectors and vendored K are
separate. No scaffolding counts toward coverage.

The baseline alternates paired optimized runs over the same five origins
and checks both counts. [Raw measurements](oracle/baseline.json) include
process peak RSS. The workload isolates a scalar query and its ABI cost.

The [session workload](oracle/scaling.rs) compares release builds at
200, 800 and 1,600 sequential admissions and completions. It checks all
arguments and every completion. K must release every temporary byte and
return to the same active sizes after each pair. The check compares
trace lengths and records [wall times](oracle/scaling.json) separately.

The ownership comparison checks bounds, JSON payloads, acceptance and
stored numeric bits. Its samples include signed zero, both infinities,
NaN and positive and negative subnormals. JSON cannot represent a
nonfinite number. The test compares the actual construction and refusal
paths, including the schema diagnostics.
No platform transcendental routine is involved.
