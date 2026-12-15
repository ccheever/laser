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

The full ./check.sh run passed. Cargo ran the unmodified tests against
the K-backed library. Core passed 887 with 19 ignored and exact-game-clips
passed 99 with 4 ignored. There were zero failures. All assigned cases
passed, comprising 14 sampling, 5 deadlines, 2 track deadline and
15 track phase tests.

No open blockers. The lead can use the join manifest and NOTES.md for
frame and Looks integration. Independent review remains with the coordinator.

## Seven pre-audit checks

1. Compiler 2f0700f0 and Rust 1.100.1 passed the complete run. The generator now binds typed f32 locals. SILENT-FINDINGS lists no motion defect.
2. A clean git archive of 01a52eee4 passed on Linux x86-64 with all motion files unchanged. Portable shell and Python replaced platform-specific utilities. macOS arm64 was unavailable here.
3. The same archive built both targets with RUST_TREE unset, including regeneration of K and the WGSL constant from committed inputs.
4. The adapter dispatches the sampling functions, guards and keeper operations to the K library at runtime. Only the shader text is precomputed.
5. wc -l gives 2,058 lines across the two complete sources and four replayed tests. The receipt reads the compiler revision and rustc version at run time.
6. All 672 checked subtraction cases matched Rust, including 84 past and 68 fraction panics. The adapter checks conversions and K tests cover invalid extents, retry, cancellation and limit precedence.
7. kmutate sampled 40 changes in each production file. Of 160 distinct edits, 152 were refused and eight were equivalent. See mutation-survivors.tsv and oracle/mutations.tsv.

## Ownership and scope

The six assigned files cover 2,058 Rust lines. K owns the eight sampling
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
The compiler was 2f0700f0c59dbe568fb89bcc0548a577065dcede and Exact3
was fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f.

* npm run check passed 22 of 22 regression checks, issue formatting and
  the LLP reference check with zero errors and zero unchecked references.
* Native and Wasm release builds passed Lean verification with 236 of
  522 sites approved and 286 runtime checks retained on each.
* All 556 tests passed on native -O3, forced-check ASan/UBSan and Pilot.
  They include 503 phase tests exercising 90,599 phase calls and
  6,291,426 boundary inputs. All 22 sampler and 33 keeper mutations
  produced failing tests.
* Wasm matched 28,404 samples and 65 Rust frames with 6,926 staged rows
  and 5,696 running rows. A separate reference checked 6,411 binary key
  outputs across 4,096 edits.
* A separate clean archive of 6d86e68b1 passed 25 focused audit tests
  with RUST_TREE unset. They overlap the full suite. Source hashes
  were unchanged.

## Earlier failures

The compiler changed during the first archive run at d2fc05b64.
All tests finished, but receipt generation stopped with
`AssertionError: compiler-pin changed during run`. The final receipt
uses a new archive, checks the compiler hash and records 2f0700f0.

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
matching checksums. The current median was 20.92 ms Rust and 29.42 ms
K. Both processes peaked at 10,752 KiB including the harness. K was
slower on this workload, which includes one ABI crossing per sample.
Timing varied widely under shared machine load. The current raw pairs
are in oracle/update3-bench.csv. The earlier series are in
oracle/baseline.csv, oracle/joined.csv and oracle/audit-bench.csv.
