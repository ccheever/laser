# Static web history

All eleven assigned source modules reached rung 2. The audit found
an incorrect empty-token result in route_instances. The new
vectors failed first, then passed with the fix. K still refuses an empty
needle at an unquoted byte where Rust would loop. AUDIT-RESPONSE.md
maps all six findings to their checks. Rung 3 requires passing the full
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

The compiler pin is 335a4d45 and the Rust pin is fa6a2bcc with rustc
1.100.1. Both native and wasm32 release builds verified with Lean.
Each approved 3,155 sites and kept 1,966 runtime checks. The standalone
build verifies every vendored base file against snapshot 006.

* The Rust harvest matched 1,491 committed answers from 52 writers.
  The separate empty-needle refusal brought the ABI total to 1,492.
  Optimized native, ASan/UBSan and pilot passed all 1,526 tests,
  including 34 private, capacity and misuse tests. The wasm32 ABI
  replay matched all 1,492 results. The WebAssembly-only audit built
  and passed all 1,526 K tests with RUST_TREE unset.
* Twelve million generated comparisons passed across twelve entries,
  one million each. The generated script cases included 55,552 invalid
  UTF-8 sequences. The settings shape test compared 654,979 rejection
  messages. Another 34,704 malformed width inputs tested UTF-8 refusal.
  The new plan probes compare all site masks and all four slot flags
  against Rust. The check also regenerated the Unicode escape table.
* The early-return control skipped each of the 52 writers in turn.
  All 52 caused the expected byte mismatch. It tests the actual
  forwarding loop on committed vectors. The full suites remain the
  test of how the typed adapter constructs those arguments.
* The expanded mutation survey left 19 edits alive before the extra
  tests. The native and wasm32 samples produced identical results.
  Each rejected 42 targeted edits and 145 of 150 sampled edits
  across 22 files, with zero timeouts. mutation-survivors.tsv explains
  the five equivalent changes. The sample is deterministic and does
  not exhaust possible edits.

## Integration

The full `./check.sh` exited 1. Its only failed stages were stock
and linked. Both ran the unmodified crate and dependent tests with
`cargo test --offline --locked --no-fail-fast`.

| Suite | Stock passed / failed / ignored | Linked passed / failed / ignored | Completed K calls |
|---|---:|---:|---:|
| exact-static-web | 1,038 / 46 / 250 | 1,037 / 47 / 250 | 9,657,819 |
| exact-web-routes-check | 86 / 5 / 21 | 86 / 5 / 21 | 190,716 |

All 51 stock failures recurred with the adapter. The normalized
diagnostics matched in 50 cases. Only the routes source count differed,
at 5,723 lines with the adapter and 5,944 in stock Rust. Both exceeded
the limit. Matching failures cannot prove equivalence on the failed paths.

The linked web suite also failed every_mechanism_and_pair_publishes.
The native-select+design-mode pair reported Style(BadColor) for
TextColor at app/app.contract line 11. The suite accepted 2,693
cases, one short of the required count after seven expected refusals.
This additional failure remains in the totals and in the original log.

I reran the exact matrix test on the same binaries from their respective
web directories. Three alternating pairs produced one failure on each
side. Three extra stock runs produced another failure. The isolated
totals were 4/6 stock passes and 2/3 linked passes. Stock reported the
same BadColor for head+design-mode and nontext-input+design-token.
The linked retry failed on conditional-region+design-mode. Successful
runs checked 6,486 documents each. See oracle/matrix-retries.log.txt.
The cause is unresolved and occurs in stock Rust too.

The failures include missing TypeScript tools and Playwright, stale
or absent publication records, size and hash checks, a missing host
structuredClone, retired syntax in fixtures, unsupported style inputs,
and refusal and seed expectations. In the routes client, two cases
lack an awaited region record. The other three check the release
split byte delta, a keyboard seed and the source line limit.
BLOCKERS.md and repro/browser.log.txt describe the unavailable tools.

I ran both phases of the ignored routed_turn_batch in both trees.
All 26 publications for 13 fixtures were accepted. The linked build
made 252,213 K calls and all 313 published files matched stock Rust
byte for byte. The 648 journeys and 2,783 frames match too, but both
engine runs made those decisions in Rust. The linked journey phase
made zero K calls. The original driver requires rolldown/parseAst and
playwright-core. Chromium did not run, so routed_turn_differential.rs
has no replay credit.

The exact commands, pins, comparison and counts are in evidence.json.
integration.json holds the same run. stock.json holds the control.
The four current failure logs under oracle are named for the two
packages with the stock- prefix for the control. Run
`python3 -B oracle/compare.py` to reproduce the failure comparison.

The lead join on compiler 335a4d45 exported 52 history functions, ten
embed functions and sixteen sanitizer functions on both targets. Lean
approved 3,221 sites and retained 2,001 checks on each. The wasm32
embed smoke test made 189 calls on a 419,763-byte module. The web
sanitizer and routing helper are unchanged copies from the integration branch. See research.md
for the differences between the dependency revisions.

All three back_hint and seven multi_window_1212 cases passed with
the adapter. Nine of ten mechanism_matrix cases passed in the full run.
The omitted target passed twenty of twenty-one. It checked window keys in 215 documents
before release_publications_keep_every_byte reached the stale archive
assertion. The window test helper stays Rust.

Both current runs passed the shadow case. On compiler 91ed8193 I repeated
`source_shadow_edit_prepares_the_candidate_document_scheme` using
`--exact` on the two shadow test binaries from the Cargo logs in
their respective web directories. In 32 alternating pairs, only stock
Rust failed once. The last rows of oracle/shadow-retries.log.txt
capture that failure. The variation across runs remains unexplained.

## Measurement

The seven alternating pairs in baseline.txt measure 10,000 first
acceptance insertions. Median elapsed time was 68.48 ms for K and
3.95 ms for Rust. Median process peak RSS was 2,064,384 bytes for K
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
passed. The original list bound, digest exhaustion and path metadata mutations were caught by the subsequent private tests.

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
