# Core engine fields report

All four assigned paths reached rung 2. All three source files have K
implementations (1,756 lines). The Rust video test remains unmodified
and is replayed (21 lines). The full check returns 1. Two external
test dependencies keep this group below rung 3.

| Highest rung | Files | Rust lines |
|---|---:|---:|
| 0 | 0 | 0 |
| 1 | 0 | 0 |
| 2 | 4 | 1,777 |
| 3 | 0 | 0 |
| 4 | 0 | 0 |

The new calls cover retained data, modal decisions, publication caches,
keyed edits, enclosing declarations, typed scene diffs, controls,
transforms and owned or borrowed paint lists. The adapter loans data
from the rest of the engine and applies K decisions. The projection
group still supplies Sites::kind. No production caller outside fields
was edited. See README.md for the ABI and research.md for observations.

## Checks

The checks use Laser 378c10b8 and Rust 1.100.1 with Exact3 fa6a2bcc.
The native64 and wasm32 K builds verified with 2,727 approved and
4,803 residual sites each. A separate K-only build with an absent
reference tree reproduced the joined source, Wasm and native library
byte for byte. The 43-source paint, state, fields and engine join verified
with 3,748 approved and 5,397 residual sites each. Its 220 tests passed
in every K arm and in Wasm. See lead.json.

Both Unicode generators matched the active K tables for 1,112,064
scalars. Markdown now uses 1,710 alphanumeric boundaries. Signed zero
is bit-exact. NaNs compare by class for numeric results. The libm and
host comparisons agreed on 11 range results, eight floors and eight
rounds with maximum difference zero ULP.

All 357 Rust vectors matched. All 217 tests passed in each of the
three K arms and in Wasm. The differential check rejected 32 explicit
edits. Across nine implementation files kmutate sampled 360 changes.
The archived runs rejected 321 immediately. New tests caught 36 of
the remaining 39. The replay checks every matching operator on each
affected line, so its 45 trials include six extra occurrences.
Three equivalent changes are explained in mutation-survivors.tsv.
The repository check passed, including 22 cap tests, issue validation
and 1,538 LLP references.

The K-backed dependent exact-engine-worker passed all 41 tests.
The default engine library passed 89 with four ignored. Across the
19 additional engine integration targets 155 tests passed, four
failed and two were ignored. The driver preserved the failed oracle
result and ran the nine outstanding targets separately. The default
engine total was 244 passed, four failed and six ignored.

The separate native and AppKit configuration passed 81 library tests,
including both original material tests. This is a Linux build with
both configuration flags. It exercises no Apple window system. The
counts in native.json overlap the default configuration.

Eight paired 128,000-call video batches produced identical checksums.
Median elapsed times were 70.54 ms for Rust and 91.99 ms for K. The
inner loops allocate no per-call heap storage and K requires no scratch
buffer for this workload. See bench.tsv for the raw timings and
research.md for limits of the measurement.

## Blockers and handoff

* Both the stock contract target and the K-backed full crate command
  fail with E0063 in engine/core-link/tests/fixtures/body.expr at line
  1. The initializer for Links lacks clipboard.
* The four failed oracle tests cannot launch Lake for the external
  Lean 4.36.0 build. The pinned Laser Lean checker is present. Neither
  the fixture nor any test was changed. No tool was installed.
* At 57ddbe47c the full assembly stops at the missing base 002
  text dependency in windows/join.list. Assembling without windows
  also finds two declarations of NumDecimal in snapshot. See
  oracle/combined.log. The lead's aggregate table still includes
  the four fields paths. The group rules reserve this edit for the
  lead. See NOTES.md for the R6 handoff.

Detailed commands and failure output are in evidence.json and
BLOCKERS.md. Earlier K issues have reproductions under repro/.
