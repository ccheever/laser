# Archive audit response

One file is assigned here, `session/src/abandoned.rs`. Its 980 lines
remain partial at rung 2. The independent audit found no incorrect
output in the cases it ran. The changes below cover the missing
regression checks, isolate integration failures and extend the range
of values accepted by the adapter.

## 1. Decoder boundaries and the encoder

The Rust harvest in `oracle/codec.rs` serializes a Studio Declare
record and varies Response.status through 0, 65534, 65535, 65536 and
65537. It asks serde_json to decode the entire SpillRecord. For
session it checks 0, 00, 02, 2, 20, u64::MAX and its successor.
`test_ses_archive_wire_status` and `test_ses_archive_wire_zero`
compare the committed answers against the decoder and its unsigned
number reader. The reader needs its own check because the outer field
scan can already reject bad digits. The status case also passes the
changed value directly to the tape writer, including the two values
a Rust u16 cannot hold. The mutation gate changes both u16 bounds
and removes the leading-zero refusal (m7, m11 and m13).

## 2. Segment retirement and loss order

`test_ses_archive_unlink_bitmap` preloads distinct values in all
512 words. It completes UNLINK for both indices with success,
already absent and failure. It checks every word of both segments
and the next action. A 255-word clear (m4) leaves a detectable value.
`test_ses_archive_saturated` uses Rust's actual lookup after a spill
and a recorded loss. It checks the two orders around u64::MAX and
equality at saturation. This catches m2 even when the ordinary
workload cannot reach the end of the sequence space.

## 3. Integration signal

`./check.sh compare` runs the full pipeline. It compares test targets,
names, outcomes, totals, exit status, failure sets and archive passes.
The report has separate comparison and rung 3 results. A different
inventory or failure set returns 2. A missing binding hit or a bypass
that leaves tests passing and no leak fails the run. The comparator
also receives a changed failure name and a changed digest as negative
controls. Both builds use the session lead's offline browser helper.

The default `./check.sh` additionally requires successful stock and
integrated suites. It returns 1 for matching nonzero suites and
preserves the captured diagnostics from both. The adapter replaces
only the implementation in scratch. The original archive tests and
the dependent run against both builds.

## 4. Oversized loans

The adapter counts fields and string bytes in u64 without allocating
a tape. K checks these counts and available blocks before a slice is
lent. An ordinary value lives in K's pool. On pool overflow K assigns
a typed Rust slot, retains the capability in its row and requests
the full projection on eviction. An individual tape beyond the ABI
range stays in a typed slot too. Its compact spill fits the usual
budget when the full tape cannot. K owns lookup, replacement, order,
retirement and the wire codec in both cases.

`test_ses_archive_loan_boundary` checks sizes on each side of the
slice and pool limits using logical counts. `test_ses_archive_typed_slot`
checks transitions through both routes and back to the pool. The
adapter probe changes only the measured lengths passed to K in the
original oversized generation test. It checks both returned route
IDs and the original assertions. No multi-gigabyte fixture was allocated.

Two physical limits remain. A single row loan holds 429,495,033
records. A larger live store can fail on growth. A custom segment
budget above u32::MAX may compact a representable Rust record too
early or exceed the read ABI. The coverage row explicitly retains
these limits and Rust's typed overflow storage. The update 5
reproducer guards its u64 index before conversion to u32. It builds,
and the emitted Rust binding still checks the slice length.

## 5. Rust expectations for m5 and m9

`test_ses_archive_clamps` uses both private capacities from
AbandonedStore::new at 0, 1, 2 and 3. `test_ses_archive_newest`
inserts 1,025 descending generations into 513 ticket buckets.
Rust checks every newest generation through both get_ram and
lookup_why, then emits their ordered digest. K traverses the rebuilt
index to reproduce it. The original private slot and capacity
checks remain. Both audited edits are in `oracle/mutants.tsv`.
