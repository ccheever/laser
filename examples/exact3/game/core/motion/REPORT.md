# Motion in exact-game-core

## Result

All six rows reached rung 3. Two source files are complete (498 lines)
and four test files are replayed (1,566 lines).

| Highest rung | Files | Rust lines |
|---|---:|---:|
| Unverified | 0 | 0 |
| 1 | 0 | 0 |
| 2 | 0 | 0 |
| 3 | 6 | 2,064 |
| 4 | 0 | 0 |

The full ./check.sh run passed. Cargo ran the unmodified tests against
the K-backed library. Core passed 887 with 19 ignored and exact-game-clips
passed 99 with 4 ignored. There were zero failures. All assigned cases
passed, comprising 14 sampling, 5 deadlines, 2 track deadline and
15 track phase tests.

No open blockers. The lead can use the join manifest and NOTES.md for
frame and Looks integration. Independent review remains with the coordinator.

## Ownership and scope

The six assigned files cover 2,064 Rust lines. K owns the eight sampling
functions, the WGSL definition, and the deadline index including staging,
publication, serial checks, storage requests, key compaction and wake
queries. The index in index.lsrk replaces the two Rust ordered maps.
The generator uses the vendored math port and the lead's data prelude.
There is no request for a shared type change.

The adapter supplies storage loans, Rc uniqueness, registration and
look callbacks. It materializes private diagnostic rows as owned Rust
values. Other core groups remain Rust in the integration run. The test
projections for Looks do not enter the production join. The WGSL text
was compared byte for byte. No GPU ran.

## Verification

The receipt in evidence.json records the host, hashes, commands and pins.
The compiler was dc92ac9bdf9c69cb80b57c2959c232341494323a and Exact3
was fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f.

* npm run check passed 22 of 22 regression checks, issue formatting and
  the LLP reference check with zero errors and zero unchecked references.
* Native and Wasm release builds passed Lean verification with 221 of
  490 sites approved and 269 runtime checks retained on each. A combined
  28-file core build also passed on both targets with 940 of 1,779 approved.
* All 542 tests passed on native -O3, forced-check ASan/UBSan and Pilot.
  They include 503 phase tests exercising 90,599 phase calls and
  6,291,426 boundary inputs. All 22 sampler and 33 keeper mutations
  produced failing tests.
* Wasm matched 28,404 samples and 65 Rust frames with 6,926 staged rows
  and 5,696 running rows. A separate reference checked 6,411 binary key
  outputs across 4,096 edits.

## Earlier failures

The first reduced mutation vectors missed the doubled denominator and
far interpolation. A rerun still missed far interpolation. The retry
case lacked space for a second publish, masking a duplicate publication.
The relevant output was

```
mut_duration.lsrk: 5/5 passed
mut_far.lsrk: 5/5 passed
AssertionError: ['far']
edge_retry.lsrk: 5/5 passed
AssertionError: ['retry']
```

The stronger inputs vary precision with the generator high bit, include
extreme signed endpoint pairs and allow space for the duplicate publish.

The initial adapter suite used the older default Bun. Its output included

```
test every_test_file_is_registered ... FAILED
error: Bun 1.3.14 is older than the pinned Bun 1.4.5
test result: FAILED. 558 passed; 1 failed; 17 ignored; 0 measured; 0 filtered out; finished in 43.97s
```

The adapter now selects the installed Bun 1.4.5 from the workspace pin.
The registration test passed on its own with that executable.

## Measurement

For exact_track_fraction, each of ten pairs ran 1,817,856 calls with
matching checksums. The joined median was 9.06 ms Rust and 13.98 ms K.
Peak RSS was 9,984 KiB for each process including the harness. K was slower
in this workload, which includes an ABI crossing per sample. Raw pairs
are in oracle/joined.csv. The earlier baseline is in oracle/baseline.csv.
