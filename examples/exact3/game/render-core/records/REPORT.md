# Render-core records handoff

No row was raised to complete. Four partial sources cover 1,662 lines,
five replayed tests cover 1,631 lines, and the partial release-layout
test covers 234 lines. All ten rows have differential evidence.

| Highest rung | Sources | Tests | Physical lines |
|---|---:|---:|---:|
| 0 | 0 | 0 | 0 |
| 1 | 0 | 0 | 0 |
| 2 | 4 | 6 | 3,527 |
| 3 | 0 | 0 | 0 |
| 4 | 0 | 0 | 0 |

## Shared contract results

| Rust file | Moved into K | Still required |
|---|---|---|
| records.rs, 908 | Sorted instance and overlay keys, shared lease rows, generational issue, lookup and retirement, producer ids and owner-change publication | Persistent instance and scope owners for the live lists and pending queues. The renderer must supply per-scope identity. |
| clip.rs, 328 | Producer-bound allocation and user capacity, checked edits, scissor overflow decisions, resumable span publication | Device Emit and the renderer's wake queue. |
| counted.rs, 262 | Registration-bound choice, pipeline descriptor validation, checked request pages including refusal prefixes | Producer-issued pipeline book and sample loans, target filter and ordinary pass. The declaration test consumes RcPipelineBook. Production still lends the Rust list. |
| records/seams.rs, 164 | Committed slot and registration checks, plain or spatial route, typed notice append and drain | Live Owner resolver, observer and open pose callback. |
| tests/unit/reaches.rs, 234 | Six original debug tests exercised on the combined adapter | Two unchanged Rust release size assertions fail on both trees. |

See NOTES.md for the requested provider signatures and the lane
BLOCKERS.md and repro directory for the compiler examples.

## Checks on 3214567e

* 782 Rust vectors, 42 tests each on optimized native, native
  ASan/UBSan, Pilot and Wasm, and 54 of 54 targeted faults refused.
  Recorded samples rejected 533 of 543 edits. The ten equivalent
  edits have individual explanations in mutation-survivors.tsv.
* Seven million generated comparisons across indices, scissors,
  records and cuts, policy, batches, leases and notices. A second
  million scissor comparisons used wrapping arithmetic with debug
  assertions. The comparison covers selected operations. Full renderer
  lifetimes and very large loans remain unverified.
* Lean approved 294/490 sites locally and 2,391/3,228 in the combined
  build on each target. The respective residuals are 196 and 837.
* All 46 direct calls failed a positive witness when skipped. All
  46 failed one when the binding substituted a wrong successful answer.
* Stock and adapter each passed 499 render-core debug cases, failed
  one and ignored eight. Each passed 236 exact-game-2d cases with
  two ignored. Three ignored counted cases passed separately on
  both builds, including Metal readback. All four frame files matched.
* Repository checks passed, including 22 cap tests and the reference
  scan with 2,549 references and zero errors.
* The recorded 21-sample counted index benchmark matched every digest.
  Median K time was 15.75% above stock and 508.01% above flat pairs.
  Explicit buffers used 49,152 bytes for nodes and 8,192 for packed
  pairs plus a 72-byte header. See research.md and paired-current.csv.

## Integration failures

The scoped check rejects any new debug failure or release failure
name against stock. evidence.json records integration_attempt with
passed set to false. No Rust tests changed. No production readiness
or performance parity claim is made.

* every_test_file_is_registered at tests/suite/registered.rs:12
  cannot start the pinned Bun 1.4.5. Both runs report
  `Os { code: 2, kind: NotFound, message: "No such file or directory" }`.
* At tests/unit/reaches.rs:225 and :233, stock reported 1,168 bytes
  against 1,152 twice. The adapter measured 976 bytes against
  1,032 and 1,152. The earlier adapter passed the field-sum test.
  Moving the map and queue storage changed its layout.
* The lead's manifest stops at game/render-core/src/faults.rs with
  237 physical lines against 238 in the inventory. The scoped check
  validates its own ten paths, calls the production join in group order
  and uses the unmodified lead overlay in scratch. The root witness
  list also needs the new K callers identified in NOTES.md.
