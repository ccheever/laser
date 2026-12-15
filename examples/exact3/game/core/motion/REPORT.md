# Motion in exact-game-core

## Result

All six rows reached rung 3. Two source files are complete (496 lines)
and four test files are replayed (1,562 lines).

| Highest rung | Files | Rust lines |
|---|---:|---:|
| Unverified | 0 | 0 |
| 1 | 0 | 0 |
| 2 | 0 | 0 |
| 3 | 6 | 2,058 |
| 4 | 0 | 0 |

The full ./check.sh run passed from a clean Git archive of 8b696cc67.
All motion files matched their starting hashes. Cargo ran the unmodified tests against
the K-backed library. Core passed 887 with 19 ignored and exact-game-clips
passed 99 with 4 ignored. There were zero failures. All assigned cases
passed, comprising 14 sampling, 5 deadlines, 2 track deadline and
15 track phase tests.

Both independent reviews confirmed all six paths at rung 3.
No open blockers. No assigned file is partial or untouched.
[AUDIT-RESPONSE.md](AUDIT-RESPONSE.md) maps each finding to its check.

## Ownership and scope

K owns the eight sampling functions, the WGSL definition, two deadline
index trees, staged updates, publication, storage requests, key
compaction and wake queries. The release join contains four files.
The build-time expander uses checked copies of math, data and base.

The adapter supplies storage, Rc uniqueness, registration and look
callbacks. Debug builds back borrowed owners with a cache tied to the
published root. K still orders and selects the rows. The portable
layout uses u32 word lengths, up to 4,294,967,280 aligned words per
loan. Native Rust can address larger buffers. The tests exercise wide
arithmetic at that limit without allocating 32 GiB. See NOTES.md.

Other groups stay in Rust for integration. Looks projections only run
in the test join. WGSL matched byte for byte. No GPU ran. The host was
Linux x86-64. macOS arm64 was unavailable.

## Verification

The receipt in evidence.json records the host, hashes, commands and pins.
The compiler was 91ed8193ec878057442a32463ff2c33e4a7b57be and Exact3
was fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f. Rust was 1.100.1.

* npm run check passed 22 of 22 regression checks, issue formatting
  and LLP validation with no errors or unchecked references.
* The unchanged core tests called 28 distinct K symbols. Independent
  matched probes called 29. All 16 outputs matched, including the 672
  panic and precedence cases. The new run passed all 74 core doctests.
* Native and Wasm release builds passed Lean verification with 241 of
  528 sites approved and 287 runtime checks retained on each. A separate
  clean archive built both targets with RUST_TREE unset.
* All 567 tests passed on native -O3, forced-check ASan/UBSan and Pilot.
  They include 503 phase tests exercising 90,599 phase calls and
  6,291,426 boundary inputs. All 27 sampler and 37 keeper mutations
  produced failing tests.
* Native comparisons matched one million sampling triples with 86,572
  NaNs compared by class. One million binary keys round-tripped.
* Wasm matched 28,404 samples and 65 Rust frames with 6,926 staged rows
  and 5,696 running rows. A separate reference checked 6,411 binary key
  outputs across 4,096 edits.
* The four kmutate runs sampled 160 changes with no timeouts. Initial
  refusal counts were 36, 37, 39 and 32. Eight more failed after new
  tests. See oracle/update5-mutations.tsv for the trials and
  mutation-survivors.tsv for the eight equivalent changes.
* In a separate scratch overlay, both original Rust modules stayed
  installed while the library remained linked. Core passed 887 tests
  and all 16 output files matched. The call check rejected both
  substitutions with `RuntimeError: no successful K return`.

## Audit rerun failures

The first regression cases reproduced the four direct empty-slice
traps and stale literal expansion.

```
FAIL test_gc_motion_empty_replay   slice.at(5)
FAIL test_gc_motion_empty_retain   slice.at(0)
FAIL test_gc_motion_empty_running  slice.at(19)
FAIL test_gc_motion_empty_end      slice.at(19)
3-arm parity test before.lsrk: 12/16 passed
'1u' !== ''
```

Refreshing the data dependency initially reported
`[LSR0102] unknown K function` for base_validate, base_digits and
base_find. Adding the matching base text source fixed that build.

In the 422300a79 run I launched a separate Cargo diagnostic in the
active target during doctests. Its rebuild removed rustdoc's extern
library. The first call check also expected the core suite to call
tracks_moving directly. Only the frame probe invokes that method.

```
error: extern location for exact_game_core does not exist
test result: FAILED. 41 passed; 33 failed; 0 ignored
16 outputs matched, including 672 Rust panic and precedence cases
RuntimeError: no successful K return for gc_sim_tracks_moving
```

The corrected check requires that call in the frame comparison and
requires copy and size in core. The fresh run has isolated targets.

## Earlier failures

The compiler changed during the first archive run at d2fc05b64.
All tests finished, but receipt generation stopped with
`AssertionError: compiler-pin changed during run`. The Update 3 rerun
used a new archive, checked the compiler hash and recorded 2f0700f0.

The first scratch rerun was interrupted during the large deadline replay.
It provided no complete receipt. The first refusal probe reported

```
FAIL test_gc_refusals_audit
3-arm parity test audit.lsrk: 5/6 passed
```

The standalone optimized Rust caller had disabled overflow checks.
Passing -C overflow-checks=yes on both sides matches the game's profiles.
The full archive rerun passed.

Initial kmutate results included

```
sampling.lsrk: 40 seeded, 36 refused, 0 timed out, 4 SURVIVED
sampling.lsrk: 40 seeded, 35 refused, 0 timed out, 5 SURVIVED
guards.lsrk: 40 seeded, 36 refused, 0 timed out, 4 SURVIVED
guards.lsrk: 40 seeded, 37 refused, 0 timed out, 3 SURVIVED
index.lsrk: 40 seeded, 28 refused, 3 timed out, 9 SURVIVED
deadlines.lsrk: 40 seeded, 34 refused, 0 timed out, 6 SURVIVED
```

Follow-up runs exercised each survivor and timeout with added inputs.
All three timeouts now fail the isolated rotation test before traversal.
The eight edits that preserve behavior are documented individually.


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
matching checksums. The current median was 17.79 ms Rust and 29.75 ms
K. Both processes peaked at 9,984 KiB including the harness. K was
slower on this workload, which includes one ABI crossing per sample.
Timing varied widely under shared machine load. The current raw pairs
are in oracle/update5-bench.csv. The earlier series are in
oracle/update3-bench.csv,
oracle/baseline.csv, oracle/joined.csv and oracle/audit-bench.csv.
