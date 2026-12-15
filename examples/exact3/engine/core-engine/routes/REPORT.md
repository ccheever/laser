# Exact3 core-engine routes

The six assigned paths reached rung 2. Three production paths remain
partial. The test files stayed in Rust. No shipping source, shared type,
lead file or other group's implementation was modified by this lane.

| Highest verified rung | Files | Rust lines |
|---|---:|---:|
| 0 | 0 | 0 |
| 1 | 0 | 0 |
| 2 | 6 | 4,692 |
| 3 | 0 | 0 |
| 4 | 0 | 0 |

The three partial source files account for 1,651 lines. The three
replayed test files account for 3,041 lines, including the 99-line
heading module classified as src in the inventory. See coverage.csv
in examples/exact3/engine/core-engine/routes for the per-file record.

## Verification

* Exact3 fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f, Rust 1.100.1,
  Laser 335a4d4504eec71fe52b2eec6c4cfcbad0c7b039. The group Lean
  checks approved 216 sites with 136 residual on each target.
* The joined engine at integration revision 549c1a092f plus this
  group checked with 138 inputs, 28,832 lines and zero diagnostics.
  The two base dependencies match snapshot 007.
* All 104 tests passed on native optimized, native ASan/UBSan, Pilot
  and wasm32. The K-only rerun with RUST_TREE unset passed too.
  Inputs include 96 selector vectors and 550 distinct observations
  from 91,643 captures. The two product-only cases are detailed in
  research.md. Native differential tests also passed a million
  navigation key cases, a million dialog and text cases, and a million
  movement and cache cases.
* The eight targeted changes failed as intended. The mutation sweeps
  rejected 311 of 313 changes. Both survivors are equivalent at equality.
  The four runtime bypass controls each broke its named test.
* The unchanged assigned tests passed 23 routing cases, two heading
  cases and nine scene cases across the portable and native builds.
  The filters include two additional local_drag cases outside this
  ledger. The dialog order and development diagnostic also passed.
  All 41 exact-engine-worker tests passed.
* The library and all integration targets except contract passed 248
  tests with six ignored. This includes 89 library tests with four
  ignored. The assigned-test and dependent counts are separate runs
  and must not be added to the engine total.
* The repository gate passed all four checks, including 22 caps tests.
  A separate git diff --check against the integration branch flags
  trailing blank lines in the byte copies of location/codec.lsrk and
  location/model.lsrk. Both match their upstream files exactly.
  The lane-authored files pass that whitespace check.

## Remaining blockers

The full command `cargo test --offline --locked -p exact-core-engine`
exits 101. The same issue occurs in the stock contract target.

```
error[E0063]: missing field `clipboard` in initializer of `Links`
 --> engine/core-engine/tests/../../core-link/tests/fixtures/body.expr:1:1
```

The fixture belongs to core-link. It was left unchanged. An earlier
standalone stock attempt exited 101 during compilation without an error
message in its log. Repeating it on a clean scratch copy reproduced the
diagnostic above. The full command and the separate remaining-target
command are both recorded in evidence.json.

Rust still owns typed storage, parts of the scene and session handoff,
route provider serialization and native flight transport. These cross
group boundaries. See README.md and NOTES.md for the integration points.
The resulting adapter is too substantial for a complete row. No compiler
change is requested. The lead can join the K sources and reuse the three
module transforms while those dependencies are being ported.

## Selector baseline

Six alternating pairs per order timed 5,000 calls each. The K path
requested 5,120,000 bytes versus Rust's 3,200,000. It ran about 8%
slower on shuffled entries and 16% faster on sorted entries at the
median. See oracle/bench.txt and research.md for scope and raw samples.
