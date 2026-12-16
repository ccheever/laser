# Publication flight

## Interface and ownership

The session supplies storage to one K writer. The writer owns the
publication identity, next sequence, recovery bit, fault switches and
retry cursor. The theme owner may queue a refresh. Delta owns the
frame until publication and keeps its completed prefix frozen until
settlement. The helper's returned byte copy belongs to its caller.
The engine and scene supply revisions and apply results. Feature
owners release their caches when requested. Session teardown drops
the storage and any outstanding loan together.

| Rust item in flight.rs | K counterpart | State or effect |
|---|---|---|
| FlightState, Idle, InFlight | AhFlightState, AhFlightKind | Seven public fields in frozen declaration order. Zero initializes Idle. |
| FlightState::is_in_flight | ah_flight_is_in_flight | Read kind |
| FlightState::seq | ah_flight_seq | Read current sequence or zero |
| Session::flight_state | ah_flight_state | Borrow the current header |
| Session::in_flight_seq | ah_flight_step 10 | Read current sequence |
| Session::has_pending_revision | ah_flight_has_pending_revision | Borrow theme, recovery and dialog flags |
| Session::invalidate_encoder_caches | ah_flight_invalidate_encoder_caches | Order per-feature retirement |
| Session::acknowledge_delta | ah_flight_acknowledge_delta | Match identity before engine or local settlement |
| Session::refuse_delta | ah_flight_refuse_delta | Invalidate and schedule recovery |
| Session::acknowledge_in_flight | ah_flight_step 5 | Use live identity for settlement |
| Session::take_delta | ah_flight_take_delta | Select revision and lend frame |
| Session::take_and_acknowledge_delta | ah_flight_copy and ah_flight_step | Copy before settlement |
| Session::set_seed_eager_ack_for_test | ah_flight_step 6 | Store eager switch |
| Session::set_seed_skip_encoder_reset_on_refuse_for_test | ah_flight_step 7 | Store reset switch |

The table describes the target. See [coverage.csv](coverage.csv) for
verified scope. The baseline workload is one million live sequence
queries per sample. Alternate optimized Rust and K, discard the first
pair, verify each checksum and retain all nine measured pairs. Compare
the median and the size of the live inputs. The K time includes its ABI.


The session lends the seven words of AhFlightState in declaration
order, followed by its last issued sequence number, queued theme,
whole recovery and the two fault switches for eager acknowledgement
and skipped reset. A thirteenth word tracks take attempts until
this turn finishes. Zero denotes Idle. Only the delta encoder touches
the bytes. A successful take lends its result until settlement.

The adapter enters ah_flight_step with an operation number. The
result is a final boolean, a scalar query result or the next effect.
For an effect the adapter forwards the operation and reenters with
its number and the observed completion. The completion contains
the caller sequence or revision session, revision, generation and
whole flag, the presence of roots, pending dialog tail, deferred
invokers and command support, a result code, a detail flag and
the three snapshot identity fields. No sequence comparison,
publication decision or retry takes place in the adapter.

The K owner matches settlement on sequence, revision and generation.
Engine rejection retains the live identity. A valid UI refusal
invalidates caches before contacting the engine. A theme refusal
queues another local whole without contacting the engine. A dialog
tail alone also uses a local settlement identity. A successful
engine acknowledgement retires the loan before applying commands
or flushing deferred invokers.

## Calls

The only external entry is `ah_flight_step`. The table gives its
operation numbers. A caller passes the last request number back
exactly once with its completion. An unsupported operation returns
zero. Sequence lookup returns the sequence itself. For all other
entries zero and one are terminal false and true.

| Operation | Meaning |
|---|---|
| 1 through 5 | Begin take, acknowledge, refuse, query pending, test for a current loan for acknowledgement |
| 6, 7 | Set eager acknowledgement and skipped reset for the original negative-control tests |
| 9, 10 | Inspect the live bit or sequence in a borrowed FlightState |
| 20 | Take a revision. The status is empty, ready, engine error or unsupported colour, numbered from zero. |
| 21 through 24 | Apply, refuse unsupported colour, refuse a bad snapshot, invalidate caches |
| 25 through 27 | Capture or clear navigation state, then read auth epoch and renewed views |
| 28 through 30 | Reconcile dialogs, synchronize the presented list, flush before publication |
| 31, 32 | Encode an engine revision with normal or forced-whole policy |
| 33, 34 | Encode a local whole or dialog-only frame |
| 35, 36 | Eager acknowledgement or deferred invocation before choosing a tail |
| 37 through 40 | Acknowledge through the engine or dialog command channel, apply commands, flush invokers |
| 41, 42 | Invalidate caches on UI refusal, submit refusal to the engine |

For a ready revision x[0..4] holds the new header through the
completion of encoding. On application x[8] is success and x[9]
reports entries. Reconciliation reports change in x[9]. Engine
settlement returns success in x[8] and the presence of commands in
x[9]. After local encoding the identity comes from the snapshot.
The component issuing these requests is in [take.lsrk](take.lsrk)
and [state.lsrk](state.lsrk).

The Rust type still stores the session's fields. The adapter borrows
them as numeric records, dispatches effects and restores the updated
fields on every step. The engine, revision application, cache storage,
the local byte buffer and non-native product branches still need the
remaining platform and session work. The original host takes an
owned copy for take_and_acknowledge_delta and exposes the stored
flight enum directly for flight_state.

## Reproduction

Run `./flight/check.sh` from the crate root. Capture observes the
actual test suite, including a private setter and release check.
The generated suite creates one session, then supplies a million
settlement attempts with high-word differences, wrong generations,
idle storage and theme-only publications. It compares all persistent
words, each requested reset and the final verdict. The counts in
`native.settle` give the total, then false and true for acknowledge,
then false and true for refuse. Run `bench` to time a million
sequence queries per batch. Run `audit` for fresh mechanical edits.

The two K implementation files have 145 lines. The adapter has 162
Rust lines plus the original platform cache clearing routine and
56 lines for the shared loan. Tracing, generated cases and boundaries
add 231 Rust lines. The group setup has 94 Python lines and its
launcher ten shell lines. The K replay uses 157 lines.

The group check captured 483 calls. The 293 distinct
inputs matched on optimized native, ASan/UBSan, Pilot and wasm32.
All seven replay cases passed. The integrated suite passed 58
cases and refused one general and 20 operation-specific bypasses.
It refused 16 directed changes and all 88 sampled edits.
Two device journeys remain ignored. See [evidence.json](evidence.json).
