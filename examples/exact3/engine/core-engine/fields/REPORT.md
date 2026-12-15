# Core engine fields after the second audit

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
The scratch overlay retains typed Rust scene maps and the three public
navigation indexes. K owns the compact stores in replay, decides
membership and computes the edits applied to the shared storage. See
AUDIT-RESPONSE.md for the two audits and the checks for findings A to F.

## Checks

Laser 91ed8193 and Rust 1.100.1 ran on Linux x86-64 with Exact3
fa6a2bcc. Every shared base file matched snapshot 006. A build with
RUST_TREE pointing to an absent directory produced the same joined
source, native archive and Wasm bytes as the full run.

| Graph | Approved per target | Residual per target | Tests per arm | Rust vectors |
|---|---:|---:|---:|---:|
| Fields | 3,145 | 3,135 | 310 | 441 |
| Paint, state, fields and engine | 7,602 | 4,735 | 314 | 441 |

Lean verification passed on native64 and wasm32. All tests passed in
each of three K arms and Wasm. The 72-part group join used the
lead assembler at 513a16a27. The wider 130-part assembly passed laser
check with zero diagnostics. See evidence.json, lead.json and
oracle/combined.log.

The previous adapter failed with OverflowTrap at 6,710,861 bytes.
K now uses word-indexed storage for structured Markdown and copies an
ASCII alphanumeric word directly. All five large documents matched Rust,
including a structured input of 6,710,861 bytes. The capacity limits in
README.md still apply. The ABI uses u32 slice lengths.

All 441 fixed vectors and one million seeded grammar rounds matched
Rust. All 1,112,064 Unicode scalars passed the table and whitespace
checks. NaNs compare by class. Other numeric results compare by bits.
The libm and platform comparisons found zero ULP differences across
14 range, 11 floor and 11 round calls.

K replay rejected 39 explicit edits, including M3, M10 and M11.
The new Markdown sweep on 9d7587d8 rejected all 40 mutations. The
other eight implementations retain their 320 archived trials from the
prior review. I used 91ed8193 to retest all 18 matching operator positions
from the 16 earlier survivors. The extra tests reject 14 of those
changes. Overall 358 of the 360 sampled edits were rejected. Two
equivalent sampled changes and the reviewer's equivalent M13 are
documented in mutation-survivors.tsv.

## Cargo integration

The first full run on 9d7587d8 exposed a regression in the revised Rust overlay.

```
publication::structure::structural_rows_move_whole_tables_into_empty_destinations
assertion `left == right` failed: rebuilt the text table
test result: FAILED. 89 passed; 1 failed; 4 ignored
```

That count includes the extra adapter probe. I interrupted the two
remaining integration batches for that superseded overlay. The corrected
adapter transfers an entire table when K requests a move. I repeated
the integration stage with the same verified K source, archive and
441 Rust vectors. The structural test then passed. Both the original
contract error and the four Lake failures remained. The compiler moved
to 91ed8193 before the native check. The following counts refer to the
new full run on that pin.

The dependent exact-engine-worker passed all 41 tests. The engine
library passed 89 original tests with four ignored. All 20 worker and 29
library binding traces were required. Removing any one failed the
corresponding check. The 19 integration targets outside
contract passed 155 tests with four failures and two ignored, including
the nine remaining targets run after the oracle failure. The default
engine total was 244 passed, four failed and six ignored.

The separate native and AppKit configuration passed 81 original library
tests, including both material tests. It enabled the two configuration
flags on Linux and exercised no Apple window system. Its counts overlap
the default configuration. Each library build ran an additional,
separately counted adapter probe. Native ran a second probe that
compared 42 outputs with the unmodified implementation. I added
ce_remove_table_key to the native requirements after observing it and
reran the trace checks and negative controls on the same Cargo log and
test binary. The checks rejected all 47 single omissions. Early returns
failed three default tests and six native tests. Returning the original
Rust answers left four traces missing in both configurations. See
native.json and evidence.json for the observed functions.

## Timing and storage

Eight paired batches of 128,000 video calls had identical checksums.
Median time was 21.02 ms for Rust and 21.89 ms for K. Neither inner
loop allocates per-call heap storage. K needs no caller scratch for
this workload. See bench.tsv and research.md.

Doubling the reverse-order XST input from 8,000 to 16,000 entries
increased K time from 1.35 to 2.77 ms. Sorting the same removal counts
took 0.93 and 2.11 ms. Rust took 2.81 ms for the larger read and 0.021
ms for the larger sort. Its stable sort recognizes a reversed run.
Shared-machine load affects these samples.

## Repository checks

`npm run check` exceeded the time budget on this shared host.

```
caps tests: spawnSync $NODE ETIMEDOUT
issues: spawnSync $NODE ETIMEDOUT
LLP references and metadata: spawnSync python3 ETIMEDOUT
Gate exceeded its 60-second budget.

4 check(s) failed in 60.86s.
```

All four commands passed when run separately in order at 0b618a2e6.

| Command | Result |
|---|---|
| `node scripts/caps.mjs` | All seven categories within budget |
| `node scripts/caps.test.mjs` | 22 of 22 passed |
| `node scripts/issue.mjs check` | Issue format passed |
| `python3 ref-check` | 299 LLP documents and 2,028 references in 45,948 files, zero errors and zero unchecked |

## Remaining blockers

* The stock contract target and adapted full engine command both exit
  101 with E0063. The Links initializer at
  engine/core-link/tests/fixtures/body.expr line 1 omits clipboard.
* Four oracle tests fail to launch Lake for the reference's Lean 4.36.0
  build. The separate pinned Laser Lean checker passed on both targets.
  No fixture or existing test was edited and no tools were installed.

The original diagnostics are in evidence.json and BLOCKERS.md.
