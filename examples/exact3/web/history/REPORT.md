# Static web history

The eleven assigned source modules reached rung 2. I replaced the
remaining seven partial implementations and linked the history K library
into a scratch copy of the web crate. Rung 3 requires passing the full
crate and dependent suites. The tests, expected bytes, size ceilings
and Rust reference tree are unchanged.

| Rung | Status | Files | Rust lines |
|---|---|---:|---:|
| 2 | complete | 11 | 2,832 |
| 0 | replayed | 2 | 400 |
| 0 | untouched | 1 | 477 |
| 1, 3, 4 | no claims | 0 | 0 |
| Total | | 14 | 3,709 |

The web ledgers list each of the assigned Rust paths once. The lead
owns the shared records and coordinates publication. The adapter still
borrows the original plan, snapshot, typed values, expression results,
sibling services and diagnostic constructors. The history writers in K
make decisions on those inputs and return indices, requests, bytes and
refusals. README.md lists the boundary for each module. The generated
settings tests use the Rust derives as a reference. The adapter transfers
the raw Value tree to K before reconstructing a typed result.

## Compiler and comparison

The compiler pin is 91ed8193 and the Rust pin is fa6a2bcc with rustc
1.100.1. Both native and wasm32 release builds verified with Lean.
Each approved 3,155 sites and kept 1,966 runtime checks. The standalone
build verifies every vendored base file against snapshot 006.

* The Rust harvest matched all 1,275 committed vectors. Optimized
  native, ASan/UBSan and Pilot passed all 1,296 tests, including the
  private state, capacity and misuse tests. The wasm32 runner matched
  the 1,275 vector answers. All 52 exported writers have vectors.
* The optimized native comparison generated 1,000,000 cases each for
  nine script, fragment, width, visit and session operations and
  1,000,000 for settings. All ten million matched. The inputs included
  55,552 invalid script byte sequences and 654,979 rejected settings
  shapes. The check regenerated the diagnostic escape table across all
  Unicode scalars.
* The early-return control skipped each of the 52 writers in turn.
  All 52 caused the expected byte mismatch. It tests the actual
  forwarding loop on committed vectors. The full suites remain the
  test of how the typed adapter constructs those arguments.
* The initial audit of the full run exposed three undetected edits in
  the list bound, digest exhaustion and path metadata guards. Two new
  tests now catch all three. The original failure remains recorded.
  On the current pin the tests rejected 35 targeted edits and 64 of
  66 sampled kmutate edits across 22 files. There were no timeouts.
  The two equivalent edits are explained in mutation-survivors.tsv.
  The sample is deterministic and covers only three mutations per file.

## Integration

The full `./check.sh` exited 1. Its only failed stages were stock
and linked. Both ran the unmodified crate and dependent tests with
`cargo test --offline --locked --no-fail-fast`.

| Suite | Stock passed / failed / ignored | Linked passed / failed / ignored | Completed K calls |
|---|---:|---:|---:|
| exact-static-web | 1,038 / 46 / 250 | 1,038 / 46 / 250 | 9,653,232 |
| exact-web-routes-check | 86 / 5 / 21 | 86 / 5 / 21 | 190,716 |

All failing names matched. Of 51 normalized failure messages, 49
matched. The linked seeded_text_geometry log has one extra Cargo line
about waiting for the package cache lock. The routes source limit
counted 5,723 lines with the adapter and 5,944 in stock Rust. Both
exceeded the limit. Matching failures cannot prove equivalence on
the failed paths.

The failures include missing TypeScript tools and Playwright, stale
or absent publication records, size and hash checks, a missing host
structuredClone, retired syntax in fixtures, unsupported style inputs,
and refusal and seed expectations. In the routes client, two cases
lack an awaited region record. The other three check the release
split byte delta, a keyboard seed and the source line limit.
BLOCKERS.md and repro/browser.log.txt describe the unavailable tools.

The ignored routed_turn_batch ran twice. All 26 publications for
13 fixtures were accepted, with 252,213 calls to K. The other Rust
phase returned 648 journey answers with zero K calls. Chromium did
not run, so routed_turn_differential.rs has no replay credit.

The exact commands, pins, comparison and counts are in evidence.json.
integration.json holds the same run. stock.json holds the control.
The four current failure logs under oracle are named for the two
packages with the stock- prefix for the control. Run
`python3 -B oracle/compare.py` to reproduce the failure comparison.

The updated lead join at 513a16a27 exported 52 history functions, ten
embed functions and sixteen sanitizer functions on both targets. Lean
approved 3,221 sites and retained 2,001 checks on each. The wasm32
embed smoke test made 189 calls on a 419,623-byte module. The web
sanitizer and routing helper are unchanged copies from the integration branch. See research.md
for the differences between the dependency revisions.

The three back_hint cases, ten mechanism_matrix cases and seven
multi_window_1212 cases passed with the adapter. The omitted target
passed twenty of twenty-one. It checked window keys in 215 documents
before release_publications_keep_every_byte reached the stale archive
assertion. The window test helper stays Rust.

In the current run both suites passed the shadow case. I repeated
`source_shadow_edit_prepares_the_candidate_document_scheme` using
`--exact` on the two shadow test binaries from the Cargo logs in
their respective web directories. In 32 alternating pairs, only stock
Rust failed once. The latest rows of oracle/shadow-retries.log.txt
capture that failure. The variation across runs remains unexplained.

## Measurement

The seven alternating pairs in baseline.txt measure 10,000 first
acceptance insertions. Median elapsed time was 182.41 ms for K and
4.94 ms for Rust. Median process peak RSS was 2,064,384 bytes for K
and 2,113,536 for Rust. K checks UTF-8 and crosses an ABI per call.
These samples include scheduling delays on a heavily loaded shared
machine. They describe one workload only.

## Earlier runs

Commit 1871f3f0f retains the first full run after the source ports.
The linked web suite had 1,037 passes, 47 failures and 250 ignored.
It shared 46 failures with stock Rust and the normalized messages
matched. It also failed a shadow-edit refusal at shadow.rs line 246.
Both routes builds passed 86, failed five and ignored 21. The failing
source limit measured 5,944 lines in stock Rust and 5,723 in the
scratch adapter. All 26 routed publications and both Rust test phases
passed. The unresolved mutations in that run are discussed above.

I ran the exact shadow case on those two binaries, first in two groups
of 30 and then alternating them for 32 pairs. The stock binary failed
0 of 30 and 4 of 32. The linked binary failed 19 of 30 and 21 of 32.
All failures returned None for a token edit that should have reported
a change to the document scheme. See oracle/shadow-retries.log.txt.
The stock reproduction rules out a failure exclusive to the adapter.
The frequency difference is unresolved.

The earlier focused checks and the initial dependent experiment at
a5b6618bc predate the seven completed modules. The original
exact-session-web experiment could not locate history_ffi. The first
routes run lacked a scratch report directory. The retry fixed that
directory. The focused, retry and exact-session-web logs remain under
oracle. They do not count toward current coverage.

An intermediate differential run wrote its results and then the Bash
wrapper failed with `syntax error near unexpected token fi`. I had
changed the wrapper during the run. It now uses exec to hand off to
Python. I stopped the next retry after the active compiler changed.
The full run on the new pin replaces both. An initial benchmark retry
reported `mkdir: .../history/bench: File exists` because the old
executable used that name. Its work directory is now bench-run.
