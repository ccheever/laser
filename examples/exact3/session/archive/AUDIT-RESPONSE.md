# Archive audit response on compiler 91ed8193

This records the update 5 audit. The current storage model, counts and
remaining limits are in README.md and research.md.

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
inventory or failure set returns 2. The checked-in binding list must agree with the adapter calls and
the successful runtime hits. A missing binding hit or a bypass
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

## Additional mutation sample

I ran kmutate on the seven implementation files at d17d7ef11 using
seed 20261215 and 12 edits per file. Each clean control and each
mutated copy joined its own implementation, vendor sources and
committed corpus through `oracle/seed.py`. The table counts the
initial results before adding checks. No sampled process timed out.

| Source | Refused | Needed checks | Equivalent |
|---|---:|---:|---:|
| filters | 12 | 0 | 0 |
| ring | 12 | 0 | 0 |
| spill | 9 | 3 | 0 |
| pool | 5 | 5 | 2 |
| schema | 11 | 1 | 0 |
| encode | 7 | 2 | 3 |
| decode | 12 | 0 | 0 |
| Total | 68 | 11 | 5 |

The spill cases cover an older read failure before scanning the active
segment, a high payload bit in an acknowledgement and both view
preconditions. The pool cases cover metadata-only and suspended
residents, a six-word input, the non-power-of-two growth cap and both
edits that rebuild buckets with unchanged capacity. A canary in an
unrelated bucket detects the extra writes. The schema check looks up
the last valid settlement tag and the next tag. Two truncated tapes
stop just before an option marker and a Studio list count. A third
changes that count from u32::MAX to its successor.

The five equivalent positions are the initial loan check, clamping
at equality, decimal letter case, the negative padded-number result
and the positive tuple size. See `mutation-survivors.tsv` for the
reason at each location, including the earlier samples. Line numbers
refer to the current source. The directed set includes the other 11
edits and records the rejecting test names in `evidence.json`.

## Current run

Compiler `91ed8193` and `rustc 1.100.1 (20ddd0171 2026-11-25)` produced
[the recorded evidence](evidence.json). Lean approved 1,203 sites
and retained 824 checks. All 122 tests passed on optimized native,
ASan/UBSan, Pilot and Wasm, including 93 Rust-derived cases.
All 39 directed changes failed execution and the suite detected
all 24 binding bypasses.

Stock and adapter reported identical outcomes. Both session runs had
432 passes, 11 failures and 73 ignored tests. All 6 archive cases
and 14 dependent cases passed in both. The comparison passed.
The strict gate exited 1 because both session runs failed.

The generated comparison checked a million inputs at each codec
entry point. The separate pool stress test compared a million
insertions. The clean K-only build also passed with RUST_TREE unset.
The session build used the cached browser package from the local Bun
cache. No package was fetched.
