# Response to the independent gesture audit

This is the historical G1–G5 review. See REPORT.md for the later
event storage, clock checks and current sample sizes.

The review found five gaps in the evidence for apple/src/gestures.rs.
The four K mutants M1, M3, M8 and M9 passed the earlier portable replay.
I reproduced those acceptances in scratch. On the revised replay each
one failed its new test. The original K and Rust agreed on the reported
inputs. The adapter controls below cover both missing and ignored calls.

## G1 — Queue accumulation and detach

The low three bits of the old generator cycled in step with the probes.
The generator now takes the length from the top three bits and the kind
from a different bit range. Across 40 recorded rows the batch sizes 0
through 7 occur 3, 2, 4, 6, 7, 6, 6 and 6 times respectively.

The new carry row starts with node zero in both queues and appends two
more batches before detaching node 3. The K replay checks each real
reservation against the published count. The native adapter uses those
reservations to size its grants. The first haptic drain returns codes
[1, 3], then (5, 0) remains. Commit pairs are (0, 10) and (4, 14).
M1, which purges node zero during ordinary reservation, failed
test_gesture_carry_40. See oracle/probe.rs, oracle/replay.py and
oracle/queue.lsrk.

## G2 — NaN time

The clock cases register a detent and establish a finite clock before
observing opacity on node 77. They compare both the original public
answer and the resulting clock against the adapted execution. The
portable replay checks the exact time passed to motion. NaN, negative
infinity, past, equal and later times exercise both sides of the
selection. M3 failed test_gesture_clock_41. Only the input uses a NaN
bit pattern. The expected output is finite.

## G3 — Non-finite reorder positions

test_gesture_row_y covers both signs of the largest finite f32, both
infinities, a signalling NaN and a quiet NaN. It tests the parent and
slot separately. A non-finite parent leaves no eligible slot. A
non-finite slot leaves the parent. M8, changing both the mask and
the comparison constant to 0x7fc00000, failed this test.

## G4 — Invalid transfer words

test_gesture_transfer_tags supplies valid indices with tags 0 and 1,
then replaces tag 1 with tag 2. The call must refuse without writing
even the valid first destination. M9 failed this test. This is a
private K misuse case because stock Rust has no transfer-word API.

## G5 — Rust answers after a K call

The check still compares the public trace against stock and injects an
early return at each C entry. It now also perturbs two specific results
in a test-only generated binding after a successful K call. Each altered
trace must show exactly the predicted public change. Returning a Rust
answer instead, even with other successful K calls, fails that test.

* F2 flips bit 2 of the K scroll result. The visible mask changes from
  2 to 6. The Rust recomputation control leaves it at 2 and is rejected.
* F3 stages real reorder drops of 1,023, 1,024 and 1,025 formatted bytes
  in both sessions. The normal emitter delivers the first two. Reversing
  the K cap verdict delivers only the third. Recomputing the original cap
  in Rust masks the change and is rejected.

The test driver and injections are in oracle/entries.rs,
oracle/entry_drops.rs and oracle/entries.py. The production bindings
contain no challenge switch. The evidence records both observed traces
and both discard controls under rung2.skip_adapter.result_controls.

## Remaining ownership

The gesture owner now uses the published visit rows, queue loans and
callback hooks. The adapter calls the motion facade, turns external
pointers into loans, invokes the callbacks, projects typed payloads and
uses motion’s formatter. It retains the exact-motion event batch to lend
a typed Rust slice. The shared IDs index that batch. See NOTES.md and
repro/event_loan.lsrk for the outstanding lifetime requirement.
The native owner rejects any single slice above i32::MAX. The compact
byte pool uses u32 offsets, so giant pending batches remain unverified.

## Further mutation testing

I used seed 43 and sampled 24 changes in each implementation file.
The first pass exposed the following gaps beyond M1, M3, M8 and M9.

* queues.lsrk line 60 had two survivors. Changing either queue capacity
  comparison to reject equality escaped because the fixture left one
  extra row. test_gesture_exact_queue_grants checks a one-row shortage
  on either side, absence of writes and an exact retry. Both incoming
  indices and both published counts must match.
* snapshot.lsrk line 28 treated a successful zero status as a failure
  without changing its numeric result. test_gesture_zero_status_publishes
  checks the actual number published, consumption and remaining rows for
  success and failure.
* Two line 42 mutants accepted a failed query with valid coordinates or a
  wrong-length viewport. test_gesture_viewport_query checks both answers
  from the provider and eight, nine and ten geometry fields.
* At line 73, ignoring the row stride allowed trailing words to disappear.
  test_gesture_partial_row checks eight, nine and ten words and verifies
  the output remains untouched on rejection.
* The initial store.lsrk line 34 mutant returned true after a failed
  byte push. The previous test exhausted a logical grant before reaching
  the push. I extracted the same append loop into apple_gesture_store_bytes.
  test_gesture_bounded_commit_bytes lends it a real one-byte arena. It
  observes refusal on the second byte, reuses the unpublished prefix,
  then rejects a further append. Changing the failure return to true
  again failed that test. The production owner still publishes only
  after the complete copy.

These fixtures cover K-internal grants and malformed inputs, alongside
the stock rows. The sweep hashes the exact tests it places in each copy.

The next sweep of store.lsrk caught one more case. Returning success in
the owner after the helper refused a push escaped the bounded helper test.
The helper now enforces the existing byte grant before writing anything.
The same owner branch handles a short grant and a failed arena push.
test_gesture_storage rejects two bytes with one left, retries at exactly
six total bytes and verifies the replacement row. The bounded helper
test supplies a larger logical grant than physical space so it still
exercises the actual push failure.

The next store sample rejected 22 faults. Two return-value changes
survived on allocation failure, after rows.push and cues.push or
kinds.push. The normal owner starts with unbounded arenas. For this
sample oracle/limits.py runs the normal fault replay and then changes
only the initial budgets of two arenas in its isolated K copy.

* test_gesture_descriptor_budget lends one byte to the record arena.
  It checks that a failed append returns false and leaves no readable row.
* test_gesture_cue_budget lends eight bytes to the node arena. It saves
  one cue, rejects two, and successfully retries with one.

These two Wasm tests are additional to the full native and Wasm replay.
They execute the same method bodies, including the seeded edit.

## Final mutation results on 3214567e

The six current samples each refused 24 of 24 seeded changes with no
timeouts. I verified each input digest, TSV digest and compiler pin
against the current files. There are no remaining survivors. The 144
are the final sample sizes, excluding superseded runs.

I also re-applied the four external mutations individually to temporary
copies of the final K. The unchanged Wasm replay passed 217 tests. M1
failed carry_40, M3 failed clock_41, M8 failed row_y and M9 failed
transfer_tags. Returning success on failed data.push failed
bounded_commit_bytes. Ignoring the helper's refusal in the owner failed
storage. These six deliberate reruns are separate from the 144.
