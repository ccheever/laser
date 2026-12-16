# Apple tool link lane

**Decision**  Keep shipping Rust. The work is experimental, with no
complete source file, fully replayed test file or rung 3 claim.
The coordinator's five assigned rows total 2,292 physical lines.

| Highest evidence for a subset | Files | Rust lines in those files |
| --- | ---: | ---: |
| 0 untouched | 0 | 0 |
| 1 only | 1 | 707 |
| 2 partial | 4 | 1,585 |
| 3 integrated | 0 | 0 |
| 4 | 0 | 0 |

The partial rows contain 1,166 production lines and 1,126 test lines.
These are file sizes, not counts of translated lines. See coverage.csv.
The partial guard row covers flag emission for three captured plans.
The product_paths row covers two real device cases below rung 2.
The five active tests concern Rust helper logic and do not demonstrate
product equivalence. The alternate checkout and capture inputs remain
unreplayed.

## Evidence

- ./check.sh build passed 366 checks per arm on optimized native,
  ASan/UBSan, Pilot and Wasm. There are 178 crate vectors, 167 private
  block comparisons and 21 tests of private state and refusals.
  Release Lean approved 1,455 of 2,223 sites and retained 768 checks.
- The version generator checked 1,000,000 native cases. Reversing
  BACK_GUARDS failed all three authored flag projections. kmutate
  sampled 35 faults across all nine local K sources. One fault in
  float error publication survived the integrated run. After one
  additional bounded-arena test the sweep refused 35 of 35. This is
  a sample. No exhaustive mutation coverage is claimed.
- The installed adapter reproduced all 178 crate vectors. The selected
  unmodified library tests passed 10 with one ignored, including nine
  Swift link tests. The active product_paths tests passed five with
  five ignored. The selected tests overlap the main library count.
- The lead inventory passed for 274 files and 117,666 lines. The joined
  release build passed with 511 sources across 15 groups, 17,250
  approved sites and 9,720 residual checks. See joined.json.

## Remaining ownership

K issues reads and builds SDK answers, fixture JSON, archive paths,
command directives, Swift hooks, flags, deployment targets and
ordered verification decisions. The harness projects the plan and
handles OS errors, materializes arguments and provider data, partitions
sources and holds the order-file lease. Rust still constructs marker
and plist data and cleans up. Swift and core group sources are absent
at this integration revision. The local overlay depends on real Rust
providers. It cannot serve as a thin replacement.

Full path ownership needs the product owner for the seed action,
the catalogue store for reads, and shared error and command storage.
The Swift tests rely on external admission, captured selection and
video retirement. The guard test needs an actual simulator catalogue
and the product tests need device inputs and a pinned checkout with
history. No substitute checkout was used.

## Performance

The 21-pair symbol checks cost 17.61 times Rust on clean input and
21.52 times Rust for a late rejection. Mappings cost 1.38 times Rust,
entitlements 1.27 times. The process peaked at 2,998,272 bytes across
both implementations. See research.md for controls, uncertainty and
the limits of these isolated comparisons. The lane brief excludes
reviewers. No panel or independent review ran.

## Integrated result and failures

The final linked library passed 423, failed one and ignored 43.
The lead excludes one PID 1 termination case. The unmodified
exact-macos dependent passed 128 with 77 ignored across 14 suites.
The stock control failed the same library test at ratchets_tests.rs:119
with "Swift has 23066 lines, ceiling 23000; reduce its source".
An early concurrent run also saw "package collision in the lockfile"
between scratch copies of exact-canvas and "E0463: can't find crate
for exact_apple_tool" in the macOS doctest. Both cleared on the
serialized rerun.

The explicit guard case failed with "simulator catalogue for inputs
698caa2ff5bab1b0c20bf7ea46db0fbe5dfe14dd179688fb475efa1c5e6ce75d
was not published or has a stale stamp". Both device_products_ cases
reported "git rev-parse HEAD refused (exit status: 128)" in the
source-only checkout. The original commit objects and the hourly
catalogue capture environment are absent. The probe supplied no fake
device products. The Notes core test passed. Hello failed at
product_paths.rs:654 with "the current engine's link holds no routing".

The runtime marker probe changed only K library output spellings.
All 48 expected responses across eight case families changed exactly.
The other 130 remained equal. See probe.json. The one additional
private refusal test ran after integration on identical production K.
evidence.json preserves both runs and the integrated failures.

## Device comparison

./check.sh products restored the original Rust bodies for the same
two device tests. Both implementations passed Notes and failed the
same Hello routing assertion. All 16 bundle file SHA-256 values matched
across all four builds. The stripped engine and core sizes were
4,996,264 and 1,650,696 bytes for Hello, 5,592,096 and 4,313,848 for
Notes. products.json preserves both results. This check ran in one
scratch checkout and cannot establish checkout independence.

## Repository checks

The unchanged npm run check passed in 52.65 seconds. Seven budget
categories, 22/22 checker tests, issue format and reference checks
passed. The final reference scan counted 337 LLP documents and
2,479 references across 74,474 files, with zero errors and zero
unchecked references. Earlier runs exceeded 60 seconds with "LLP
references and metadata: spawnSync python3 ETIMEDOUT" or timed out
during the caps scan. A standalone reference check passed, followed
by the successful full gate.
