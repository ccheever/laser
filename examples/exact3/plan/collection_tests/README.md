# Collection test replays

The Rust tests keep their assertions and inputs. They build plans and
declarations with the Rust builder and then call the collection reader
and writer. Each of those calls is replayed in K, which must produce
Rust's result.

| Rust | K | Lifetime |
|---|---|---|
| CollectionPlan::decode, decode_flat, decode_extended, decode_served_extended | plan_collection_plan_read with the matching reader | The candidate borrows the input and the caller's normalized, scratch and map buffers for one call. |
| CollectionPlan::encode | plan_collection_plan_encode | The host supplies the plan's wire bytes and the declarations. K reads the plan lent from those bytes and writes the envelope into a caller arena. |
| Plan::decode, decode_terminal, decode_static, decode_snapshot | plan_decode_admitted in the GUI, terminal and snapshot modes | Lent from the input. |
| Error Display | plan_collection_error_display | The caller passes the table and field labels of a nested plan error, as the semantics adapter does. |

## Reproduction

Run ./collection_tests/check.sh in the lane environment. The steps are:

1. The four test targets run unchanged under Cargo. collection passes
   58 tests with one ignored, served_extended 2, collection_add_id 2,
   and collection_allocation 2 with one ignored.
2. oracle/harvest.py copies each file and inlines projected_order.rs, as
   oracle/format_inputs.py does. It routes every CollectionPlan and Plan
   decode or encode through oracle/capture.rs and runs the copies against
   the same exact_plan build.
3. capture.rs records Rust's result, Display text and error labels in
   the account record layout (../account/oracle/envelopes.py).
4. In collection_allocation, a decode is recorded only after the test's
   allocation window closes, so the probe doesn't disturb the count.

The harvest is 941 calls from 64 tests:

| Calls | Count |
|---|---|
| Collection decodes | 473 |
| Encodes | 366 |
| Ordinary decodes | 102 |

| Outcome | Count |
|---|---|
| Accepted | 345 |
| Format errors | 164 |
| Named refusals | 429 |
| Product-link refusals | 3 |

oracle/replay.lsrk, built through probe.lsrk with the Lean certify gate,
must match all 941 records:

- An accepted decode must reproduce the plan image, declaration name,
  policy, paging, each unit and the classification.
- An encode must reproduce the frame bytes.
- An error must agree on tag, name, refusal, nested plan error and
  Display text.

oracle/drive.rs replays every record natively. One small record per
op, outcome and refusal (45 records) also runs on the three arms.
Seventeen seeded edits and six early returns (R9) must each make the
native replay or the three-arm suite fail.

## What the host keeps

- **Building plans and declarations.** The Rust builder makes the typed
  values. K receives only their encoding. Declarations come through a
  harness reader with no wire limits, so a name the wire reader refuses
  still reaches K's validate. an_entity_name_the_reader_refuses_is_refused_by_validate
  tests exactly that case.
- **Allocation counts.** collection_allocation counts Rust allocations
  of particular sizes. K decodes into caller buffers and has no
  allocator to count, so those numbers stay host observations. The test
  results themselves are replayed in K.
- **The ignored damaged-tail test.** It still fails upstream. The
  decode returns the expected Truncated error, but Rust makes one
  body-sized allocation. The harness runs it in its own process and
  replays its encode and decode.
- **The ignored nm link check.** format/symbols.lsrk replays it.
- **Visits and set fields.** collection/oracle/admit.rs compares the
  site and instruction visits and set fields of every accepted decode
  from these tests.
