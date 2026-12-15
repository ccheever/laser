# Core engine fields after the independent audit

All three assigned sources have K implementations. The original Rust
video test is replayed. All four paths reached rung 2. The full check
exits 1 because the stock contract fixture does not compile and the
Rust oracle cannot start Lake. The coordinator assigns rung 4.

| Highest rung | Files | Rust lines |
|---|---:|---:|
| 0 | 0 | 0 |
| 1 | 0 | 0 |
| 2 | 4 | 1,777 |
| 3 | 0 | 0 |
| 4 | 0 | 0 |

The three source rows account for 1,756 lines and the test for 21.
The adapter borrows session, plan, scene and paint data. K makes the
decisions and issues edits. The projection group supplies Sites::kind.
See AUDIT-RESPONSE.md for all seven findings and their regressions.

## Checks

Laser 2f0700f0 and Rust 1.100.1 ran on Linux x86-64 with Exact3
fa6a2bcc. Every shared base file matched snapshot 006. A build with
RUST_TREE pointing to an absent directory produced the same joined
source, native archive and Wasm bytes as the full run.

| Graph | Approved per target | Residual per target | Tests per arm | Rust vectors |
|---|---:|---:|---:|---:|
| Fields | 2,761 | 4,884 | 260 | 396 |
| Paint, state, fields and engine | 6,474 | 6,044 | 265 | 396 |

Lean verification passed on native64 and wasm32. All tests passed in
each of three K arms and Wasm. The 57-part group join used the latest
lead assembler at f871cbfb9. The wider 102-part assembly passed laser
check with zero diagnostics. See evidence.json, lead.json and
oracle/combined.log.

All 396 fixed vectors and one million seeded grammar rounds matched
Rust. All 1,112,064 Unicode scalars passed the table and whitespace
checks. NaNs compare by class. Other numeric results compare by bits.
The libm and platform comparisons found zero ULP differences across
14 range, 11 floor and 11 round calls.

K replay rejected 36 explicit edits. The new kmutate sample across
nine files rejected 344 of 360 immediately. Additional assertions
caught 14 of the 16 survivors. Two equivalent changes are documented
in mutation-survivors.tsv. The retests cover 18 operator positions.

## Cargo integration

The original dependent exact-engine-worker passed 41 tests. The trace
showed 17 distinct successful binding calls. The engine library passed
89 original tests with four ignored. The 19 integration targets outside
contract passed 155 tests with four failures and two ignored, including
the nine remaining targets run after the oracle failure. The default
engine total was 244 passed, four failed and six ignored.

The separate native and AppKit configuration passed 81 original library
tests, including both material tests. It enabled the two configuration
flags on Linux and exercised no Apple window system. Its counts overlap
the default configuration. Each library build ran an additional,
separately counted adapter probe. The negative controls caught both
early returns and a fallback returning the original Rust answers.
See native.json and evidence.json for the observed functions.

## Timing and storage

Eight paired batches of 128,000 video calls had identical checksums.
Median time was 27.57 ms for Rust and 31.11 ms for K. Neither inner
loop allocates per-call heap storage. K needs no caller scratch for
this workload. See bench.tsv and research.md.

Doubling the reverse-order XST input from 8,000 to 16,000 entries
increased K time from 1.34 to 2.71 ms. Sorting the same removal counts
took 0.91 and 2.11 ms. Rust took 2.91 ms for the larger read and 0.021
ms for the larger sort. Its stable sort recognizes a reversed run.
Shared-machine load affects these samples.

## Repository checks

`npm run check` timed out during reference checking.

```
LLP references and metadata: spawnSync python3 ETIMEDOUT
Gate exceeded its 60-second budget.

2 check(s) failed in 60.03s.
```

All four commands passed when run separately in order.

| Command | Result |
|---|---|
| `node scripts/caps.mjs` | All seven categories within budget |
| `node scripts/caps.test.mjs` | 22 of 22 passed |
| `node scripts/issue.mjs check` | Issue format passed |
| `python3 ref-check` | 271 LLP documents and 1,707 references in 32,136 files, zero errors and zero unchecked |

## Remaining blockers

* The stock contract target and adapted full engine command both exit
  101 with E0063. The Links initializer at
  engine/core-link/tests/fixtures/body.expr line 1 omits clipboard.
* Four oracle tests fail to launch Lake for the reference's Lean 4.36.0
  build. The separate pinned Laser Lean checker passed on both targets.
  No fixture or existing test was edited and no tools were installed.

The original diagnostics are in evidence.json and BLOCKERS.md.
