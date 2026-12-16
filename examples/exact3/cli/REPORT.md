# Exact CLI lead report

## Handoff on December 16, 2026

**Keep shipping Rust.** The December 15 adapter run matched all
200 named Cargo outcomes at the pin. Both builds failed three unmodified tests.
The CLI has no direct Cargo dependent. Its real process client is
exact-session-verify. No independent review took place because the
lane brief excludes reviewers and remote calls.

The lead finished manual, parse, fix, dev, feedback, launch and process
up to the boundaries below. Catalog, admission and release already
have group directories and stay open to their writers. No open group
lacks a directory. The [ledger](coverage.csv) counts each original
file once. A partial row contributes the entire Rust file length even
when K replaces only some functions.

## File accounting

| Rung | Rust files | Rust lines | Evidence |
|---|---:|---:|---|
| 0 | 2 | 471 | One incomplete platform replay and one failing fixture replay |
| 1 | 1 | 343 | Partial build script |
| 2 | 61 | 18,245 | Twenty-six complete sources, thirteen partial sources and twenty-two passing test files |
| 3 | 0 | 0 | Three existing integration failures |
| 4 | 0 | 0 | No independent review |
| Total | 64 | 19,059 | Each original file appears in one group |

## Combined build on December 16

The fleet reported `unknown check mode` at 9103dc16d5. The CLI root
now accepts `./check.sh build`. I cloned the local integration branch
at 31a620780c, checked out only examples/exact3/cli and fast-forwarded
that scratch branch to the lane commits. The coordinator still needs
to merge those commits upstream. Both clean runs started with empty
compiler caches. At script entry RUST_TREE, CARGO_TARGET_DIR, K_PIN
and EXACT3_PIN were unset. A launcher refused Cargo, rustc and any
Laser command except build. Each ran exactly two release builds with
Lean and left a clean checkout. No tests ran in this mode.

| Lane commit | Wall seconds | Groups | Sources | Lean approved / residual per target |
|---|---:|---:|---:|---:|
| 31e2bb7405 | 31.98 | 10 | 249 | 11,905 / 6,244 |
| f30e5c7df2 | 44.14 | 10 | 249 | 11,905 / 6,244 |

The second run also checked for a nonempty archive and Wasm module.
A separate local driver substituted failed commands, false success
flags, omitted inputs, missing Lean verification and missing outputs
for each target. The build refused all ten cases and two malformed
trees with an absent group and a repeated group. The K sources and
vectors did not change, so no mutation sweep was due.

### Full integration clone

The CLI tree at both 9103dc16d5 and 31a620780c was e2ff6a49dd.
I reproduced exit 1 and `unknown check mode` on that tree. In a
scratch copy of port/exact3 I merged lane commit 8cefb6e589 and
cloned the merge result with a full checkout. The cold build took
40.34 seconds, invoked only the native and Wasm Lean builds and
left the checkout clean.

I also removed `diagnostic.lsrk` from `process/join.list` in a scratch
copy. The other 248 sources still built. The host calls
`xcli_dev_diagnostic` directly, leaving no unresolved K reference.
Commit 67f9dab960 checks each group's top-level K exports against
the assembled source list. The same omission now exits 1 before
compilation with `CLI export missing from join: process/diagnostic.lsrk`.
All twelve earlier refusal cases still passed.

I merged the guard into the scratch integration branch and made a
second full clone. With a fresh compiler cache, `./check.sh build`
took 45.69 seconds and exited 0. It joined 249 sources from ten
groups, including all 123 top-level files. Of those, 116 declare
287 exports. Both targets approved 11,905 sites with 6,244 residual
checks. The launcher recorded exactly two Laser builds and the full
checkout remained clean. The shared integration branch still awaits
the coordinator's merge.

The scope check matched all 64 files to their nearest Cargo package,
excluding the separate op and governs packages. All 43 seams remain
in descending order of affected lines. Twenty-four have consumers
and nineteen are published. The current import decisions are in
[LEAD-NOTES.md](LEAD-NOTES.md).

## Current checks

Compiler 3214567e49a7 and Exact3 fa6a2bcc0b30 on macOS arm64.
The two December 16 group replays with `./check.sh k` passed in
500.72 and 540.33 seconds. Each group produced the counts below.
The earlier clean clone ran `./check.sh join` in 78.57 seconds.
The final scratch integration merge ran it in 136.48 seconds and
reproduced `joined-targets.json` byte for byte.
The columns count test executions in each of optimized native, sanitized native and
Pilot, and calls in the release Wasm checks. Some groups exercise
common code. These are not distinct Rust cases.

| Group | Per backend | Wasm calls |
|---|---:|---:|
| parse | 262 | 1,137 |
| catalog | 448 | 1,826 |
| fix | 671 | 18,622 |
| admission | 3,577 | 19,690 |
| dev | 1,140 | 3,317 |
| feedback | 1,653 | 5,677 |
| release | 2,799 | 20,525 |
| launch | 129 | 1,797 |
| process | 96 | 5,301 |
| manual | 108 | 273 |
| Total | 10,883 | 78,165 |

The [target check](joined-targets.json) joined all 249 sources.
Each target verified 11,905 sites and kept 6,244 residual checks.
The 13 original shared records have 67 fields and the 19 additional
records have 75 fields. Both two-consumer probes and the 55 tests
in 19 shared modules passed per backend. See [EXPORTS.md](EXPORTS.md)
for the three new admission transfers and their provider lifetimes.

The [dev comparison](dev/evidence.json) refused all 193 directed
faults. Its 3,310 Wasm calls preceded seven extra spelling probes
in the full group replay. The [web handoff](dev/web-peer.json)
passed four tests per backend and four Wasm calls. The [root
comparison](evidence.json) refused 25 K changes and eight adapter
bypasses. Both generated tables matched Rust. The group replays,
dev differential suite, target check and paired root comparison
were run separately. The historical joined.json is from an older
full sweep.

| Unmodified Cargo suite | Rust pass / fail / ignored | K adapter pass / fail / ignored |
|---|---|---|
| exact-cli | 166 / 1 / 0 | 166 / 1 / 0 |
| exact-session-verify --test cli | 24 / 2 / 7 | 24 / 2 / 7 |

## What remains blocked

* **Original tests.** The CLI persisted-state fixture expects
  “The candidate failed the persisted-state compatibility check”.
  Both binaries emit “The candidate failed the compatibility check”.
  The verifier expects an action save declaration without the colon
  in the Notes source. Its lost-clear expectation is 8 held, 0 false,
  2 unknown. Both binaries report 9 held, 0 false, 1 unknown.
  No test or fixture was changed.
* **Platform coverage.** All eight Unix argument tests passed. The
  ninth is Windows-only. Windows paths and confinement still need
  verification. Dev also needs the complete TypeScript watch graph,
  web session with prepared output and caches, resident publication
  and signed Mac builds. No real simulator or GUI was launched.
* **Catalog, admission and release.** Table diagnostics, debug escapes
  and invalid schema panic text remain partial. Admission needs the
  compiler graph, larger source maps, host diagnostics, overlay and
  manifest error forms and the formatter. Release still requires
  typed receipt and session operations, provider builds and toolchain
  replies. See [NEEDS.md](NEEDS.md) for the consumer requests.
* **Repository gate.** The first December 16 `npm run check` timed out
  during cap tests with “4 check(s) failed in 60.03s.” The retry
  passed seven budget categories, all 22 cap tests and issue format,
  then timed out on the LLP scan with “2 check(s) failed in 60.01s.”
  The separate scan passed 337 LLP documents with 2,475 references
  in 74,642 files. The December 15 notes record the earlier attempts.
* **Adoption.** Device ranking, simulated runner plans and HTTP
  response writes regressed. Watch timings are inconclusive.
  [Research](research.md) and [dev measurements](dev/research.md)
  record controls, uncertainty, memory costs and follow-up proposals.
  Astra 6.3, Fable and Neon seats remain open.

## Vendor integrity

The branch whitespace check flags a blank line at the end of codec,
input and model in dev/vendor/location. All nine files match their
upstream counterparts byte-for-byte. Their original endings are
preserved as required. The remaining branch diff passes git diff
--check.

## Historical checkpoints

The dated checkpoints and earlier section notes below retain failures,
retries and previous compiler results. Their pending work and counts
apply to those snapshots.

## December 15, 23:53 Pacific

The dev suite passed 1,140 tests per backend, 3,310 Wasm calls
and 193 directed mutations. The subsequent seven ABI probes raised
the Wasm count to 3,317 on the all-group replay. The 50 nonzero
laser test exits in dev/evidence.json are expected mutant rejections.
All 618 runner cases, 1,010 commands, 877 simulator comparisons,
four Apple provider tests and the other dev host comparisons matched.
All seven embedded dev tests and six publication tests passed in
the joined adapter. The new watch benchmark is inconclusive.

The three partial dev files depend on the upstream web compiler and
asset cache, package graph and native builders. Windows path behavior
is unverified. See NEEDS.md and dev/research.md. The standalone
repository checks passed seven budget categories, 22 cap tests, issue
format and 337 LLP documents with 2,475 references in 74,642 files.
The original combined timeout remains a failure.

## December 15, 23:44 Pacific

All 249 selected sources joined on the pinned compiler. Neither
target had a pending group. Native and Wasm each have 11,905
approved sites and 6,244 residual checks. All 55 shared module
tests passed per backend across 19 modules. The target results
are recorded in joined-targets.json. The web publication peer
passed four tests per backend and four Wasm calls with prepared
handles supplied by the test. See dev/web-peer.json.

The watch spelling comparison passed nine additional filesystem
steps plus the previous 247 steps and two embedded tests. All four
new directed changes were refused. The sweep refused 35 changes,
then refused all five remaining changes with seven additional ABI
tests. The expanded Wasm control passed 3,317 calls. The combined
dev suite, all-group replay and full paired run are in progress.

The local upstream merge at 23:36 was current. npm run check
exhausted its 60-second budget during the budget scan and reported
ETIMEDOUT for all four children. Standalone checks are in progress.

## December 15, 23:36 Pacific

The Apple provider join passed the four additional interactive tests
on both implementations. The device group is vendored unchanged.
Dev passed 1,138 tests per backend, 3,308 Wasm calls, 189 directed
faults and the host comparisons. Rust still performs the actual
macOS build and iOS resident publication. No real device was started.

## December 15, 23:27 Pacific

All 618 platform runner traces matched the original. Dev passed
1,138 tests per backend and 3,307 Wasm calls. All 189 directed
changes failed. With the extra stale log probe the Wasm control
passed 3,308 calls and refused all 40 automatic runner changes.
The mixed runner benchmark remains slower. The RSS figures in
dev/research.md are maxima across runs. They were previously
mislabeled as medians in three places. The values are unchanged.

## December 15, 23:24 Pacific

Both command builds passed 166 CLI tests and failed the same
persisted-state fixture. The client passed 24, failed the same two
Notes cases and ignored seven on both builds. All 200 named outcomes
agree. The integrated archive has 11,643 approvals and 5,967 residual
checks. Both generated tables matched and all 25 root faults failed.

The root now intersects declarations with the paired Cargo logs.
This covers 36 table tests, eight authored tests, four iOS tests and
three module tests. Their inputs reach the joined K controllers.
The test files have replay coverage only. No additional handler
or provider receives implementation credit. The fixture loop reaches
its final assertion after visiting all entries. That file is replayed
at rung 0. The ninth arguments case requires Windows and remains
unexecuted. See File accounting below.

## December 15, 23:14 Pacific

All 39 source files have K implementations of at least part of their
behavior. Command and simulator selection add 1,227 partial lines.
The dev suite passed 1,098 tests per backend, 3,252 Wasm calls and
168 directed mutations. All 1,010 command comparisons and 877
simulator cases matched the Rust reference. Automatic sweeps on
four files left two equivalents in mutation-survivors.tsv after
follow-up probes. The command and ranking benchmarks favor Rust.
The platform runners and the new paired Cargo run are in progress.

## December 15, 22:53 Pacific

The lifecycle run matched every named outcome in both suites.
Both CLI runs passed 166 cases and failed one. Both verifier runs
passed 24, failed two and ignored seven. The preview and publisher
tests all passed with K selecting the response and generation.
The native archive records 11,145 approvals and 5,853 residual checks.
The root refused all 25 mutations. The original failures remain.

## December 15, 22:50 Pacific

The listener and publication comparison matched all 252 schedules.
The dev suite passed 793 cases per backend, 2,662 Wasm calls and
126 directed mutations. The extra ABI tests passed 2,677 calls.
Automatic changes to listener and publish gave 79 refusals and one
equivalent branch after follow-ups. The separate process rerun passed
96 tests per backend, 5,293 Wasm calls and 53 directed mutations.
All 96 single findings matched Rust. After the extra short loan
tests the full diagnostic mutation sweep gave 27 refusals and six
equivalent changes. See mutation-survivors.tsv. Both of these are
partial additions to the server path. The paired lifecycle run is
pending. The file totals have not changed.

## December 15, 22:42 Pacific

The paired request-path run matched all 167 named CLI and 33 verifier
outcomes. The three unchanged preview server tests passed with the K
request handler. Each arm passed 166 CLI tests and failed the fixture
test. Each arm passed 24 verifier tests, failed the two Notes cases and
ignored seven. The full output is summarized in evidence.json. Both
targets have 11,063 approvals and 5,839 residual checks. The 25 root
mutations were rejected. The Mac linker warned that the unwind section
exceeded 16 MB. No rung 3 claim.

## December 15, 22:39 Pacific

The server request path reached partial rung 2. The full dev run passed
727 cases per arm, 2,578 Wasm calls, 98 directed mutations, 345 route
cases, 890 response comparisons, 316 streamed requests and 617 file or
connection comparisons. A further Wasm run passed 2,596 calls. Across
six automatic sweeps 236 faults were rejected after additional tests,
three were equivalent and one timed out. See dev/research.md. The
native and Wasm join passed. The listener and publisher are next.

## December 15, 22:15 Pacific

After the TOML fix both table captures matched. The stock and adapted
logs matched all 167 named CLI outcomes and 33 verifier outcomes.
Each CLI passed 166 with the existing fixture failure. Each verifier
passed 24, failed the two Notes cases and ignored seven. See the
failures below. The six publisher tests and seven Studio tests
passed unchanged with the K watcher and K command path respectively.
Both test files have replay credit. This snapshot still used the
original server and dev.rs. The combined archive has 10,508 Lean
approvals and 5,497 residual checks. All 25 directed faults were
rejected. Rung 3 requires passing suites.

## December 15, 22:05 Pacific

The full feedback rerun matched 1,653 cases per backend, made
5,677 Wasm calls and refused all 222 directed faults. The watch
sweeps caught 79 of 80 automatic changes with one equivalent
header comparison. Before correcting the optional booleans the CLI
passed 166 stock tests and 164 adapted tests. The verifier matched
24 passes, two failures and seven ignored on both arms. That
snapshot did not include the watcher.

## December 15, 22:01 Pacific

Watch is partial at rung 2. The controller matched two private tests
and 247 edits across 18 sequences. The dev suite passed 130 tests
per backend, 1,080 Wasm calls and 31 directed mutations. The Rust
macOS provider and the remaining path cases are in dev/research.md.
The preview server and command runner remain.

The first 007 integration exposed incorrect defaults for missing TOML
booleans. The adapter failed hosts.rs:90 and the dev unsupported-host
test in addition to fixtures.rs. See research.md for the K fix and
the two byte-for-byte generated table checks. Rung 3 remains blocked.

## December 15, 21:48 Pacific

The terminal guard moved to rung 2. Its 13,392 simulated transcripts
matched, 96 tests passed per backend and Wasm made 711 calls. All 14
directed mutations failed, including the truncated UTF-8 case missed
by the initial sweep. The next file is dev/watch.rs. See the
[dev study](dev/research.md) for timings and the host boundary.

## December 15, 21:38 Pacific

The lead completed the manual, parse, fix, launch, process and feedback
source groups at rung 2 and took dev. The new catalog and admission
sheets replace their inherited entries in the root ledger. In particular
check_admit.rs is partial pending the group’s controls and oversized
map support. Its six shared interfaces remain adopted. Release keeps
its existing evidence until its own sheet arrives. Publication and
adoption are tracked separately in SEAMS.tsv.

The complete fix comparison matched all 4,007 lists, 48 decisions,
20 schedules, 40 path cases, 84 handler inputs, 18 file cases, six
replacement tests, two million-input generators and 1,334 compatibility
cases. All 87 directed changes were refused. The earlier check passed 614
cases per backend and 13,346 Wasm calls. The expanded full run passed
671 per backend and 18,622 Wasm calls.
The native build has 4,458 approved and 2,846 residual sites. Wasm
has 4,469 and 2,848. Both joined builds passed with 7,282 approved
and 4,232 residual sites. See [the fix study](fix/research.md) for
the invalid-record regression and unresolved comparisons.

The first integration attempt failed with E0425 after mixing a new
adapter with old bindings. The runner now freezes both inputs. The
controller snapshot matched all 167 CLI and 33 verifier outcomes,
with 190 passes, three failures and seven ignored per implementation.
The three failures remain blockers for rung 3. The normalization snapshot matched the same 200 named outcomes. No shipping code changed.

Terminal rendering passed 100 Rust comparisons, 12 cases on all
three K builds, 226 Wasm calls and 12 directed mutations. Its
nested diagnostic case regresses. The process checks now include all three panic payload types, 100,000 generated paths,
37 cases per backend, 323 Wasm calls and 19 directed changes. The
expanded boundary probes ran 471 Wasm calls. See process/research.md
for the manual timeout on one loop mutant. K now owns stream control. The output comparison passed 800 paired writers
and 100 JSON envelopes. The 48 tests on all three backends, 1,224
Wasm calls and 31 directed mutations passed. The expanded Wasm
probe passed 1,332 calls. JSON output regressed. The renderer
integration matched all 200 named outcomes. The stream and panic run also matched all 200 outcomes. Four tests in render.rs
call the separate governs provider directly. Its full CLI replay at
the same Rust pin reached command 19 and only the fixture failed.
The CLI and governs adapters run separately. A refresh of the five
render tests hit a cached adapter build script. Touching the scratch sources alone failed. Isolating the debug build output fixed it. All five cases passed on this compiler. All 18 process tests
matched with invocation installed. The support module is test-only
with no independent cases. See process/suites.json. OS decoding matched 100,008 lists and all 19 replay cases. Both initial mutation survivors fell to boundary tests. The invocation controller passed 94 replay cases per backend, 5,279
Wasm calls, 100 receipt projections, 64 decision comparisons and 15
invocations. All 51 directed changes were refused. The extended probe passed 5,285 Wasm calls. Dispatch integration matched all 200 outcomes with 7,851 approved and 4,446 residual sites. Invalid bytes regressed
and the dispatch interval is wide. Both timing studies are in
process/research.md.

The repo gate hit its 60-second limit on the LLP check after all
seven budgets, 22 cap tests and issue formatting passed. The standalone
ref-check passed with 2,305 references in 61,038 files and no errors
or unchecked references.

Launch is done. Feedback is the lead group. The two sibling tool paths and session
controller matched 65 paired processes, including startup with a
stand-in carrier. K passed 31 cases per backend, 1,131 Wasm calls
and 12 directed changes. Static web now passes 100,041 option lists and 96 output comparisons.
The combined run passed 87 cases per backend, 1,192 Wasm calls
and 32 directed changes. The expanded Wasm check passed 1,438 calls.
Startup matched 103 paired processes. All 129 cases per backend,
1,480 Wasm calls and 45 directed changes passed. The expanded Wasm
suite passed 1,797 calls. See launch/research.md for the two
equivalent mutations and startup cost. The first joined archive failed
with missing cache objects. The retry built its archive using a separate cache.
The joined run through static web matched all 200 named outcomes,
with 8,051 approved and 4,471 residual sites. The two preflight
cases and both sets of four web cases passed. Rung 3 stays blocked.

The December 15 release measurement with invocation installed
matched status and normalized output for 376 executions. Help and
general explanation regressed. The other six comparisons did not
establish parity. The adapter binary grew by 1,027,648 bytes.
The raw samples are in oracle/process.json.

Feedback redaction matched 20,146 pairs of calls, including all 19
fixture inputs. All 146 replays on each K backend, 566 Wasm calls
and nine directed changes passed. The expanded automatic sweep
caught 39 of 40. One equivalent comparison remains. See
feedback/research.md for the original failures and timing.

The entry integration matched 200 named outcomes with 8,152 approved
and 4,480 residual sites. Eight argument cases passed. The ninth is
Windows-only, so arguments.rs remains at rung 0.
All 33 structural summaries matched. The combined feedback suite
passed 179 cases per backend, 599 Wasm calls and 18 directed changes.
The extended Wasm probe passed 897 calls. The structural summary
regressed and depends on the Rust Contract parser. See feedback/research.md.

Identity and consent matched 52 recorded cases. The full suite
passed 231 cases per backend, 949 Wasm calls, 26 directed mutations
and all 40 identity mutations. The extended Wasm run passed 2,833
calls. Config reading and writing remain in Rust. The hash path
regressed. See feedback/research.md.

The joined redaction and surface build matched the 200 stock
outcomes. It had 8,366 approved sites and 4,578 residual sites.
The same three failures remain on both sides.

The ledger matched 66 cases and 100,000 generated UTC timestamps.
The 297 cases per backend, 2,899 Wasm calls and 37 directed changes
passed. The extended probe passed 3,586 calls and refused the
remaining automatic change. Full appends remain inconclusive.

Session audit matched all 21 directories. All 317 three-arm cases,
3,606 Wasm calls, 51 directed changes and 40 automatic audit
changes passed. The expanded Wasm test passed 3,773 calls.
Audit time is unresolved. See feedback/research.md.

Identity and ledger integration matched all 200 named outcomes.
The joined library had 8,574 approved and 4,620 residual sites.
The 19:53 Pacific fetch and merge was current. The compiler and
host request notes were unchanged. No CLI group lane had landed.

Action selection matched all 50 inputs and 4,096 exit traces.
The 385 cases per backend, 3,841 Wasm calls and 60 directed
changes passed. The expanded probe passed 3,988 calls. The first
adapter read one flag eagerly. The revised adapter checks that it
reads the flag only for always. Both dispatch timings regressed.
The joined dispatcher run predates the lazy flag fix. It matched
all 200 outcomes and had 8,714 approved and 4,813 residual sites.
The notes integration includes the revised adapter.

The four authoring handlers matched Rust on 53 requests. Nine
feedback_v2 cases passed on both binaries with the revised dispatcher
and note handlers. All nine exercise K through the library or CLI.
The policy comparison matched Rust on 7,168 decisions. The expanded
suite passed 473 cases on each backend and 4,177 Wasm calls.
Note handling improved by 39.8% in isolation. Policy was 19.6%
slower with a noisy control. The integration run through the notes adapter matched all
200 outcomes and had 8,794 approved and 4,836 residual sites.
The joined policy comparison remains pending. The automatic
sweep caught 40 of 40 policy mutations. Two of 40 note changes
survived at first. Both failed the added tests. The final run
refused all 81 directed changes. Several native jobs stalled from
20:09 to 20:17 before resuming. The three existing Rust failures
remain on both builds. The identity count above corrects an
earlier count using the 52 lines in identity.jsonl.

The project consent map matched 87 Rust cases, including invalid
and duplicate fields. Session publication matched 84 real-directory
cases using a fixed clock and ID source in both builds. Git change
counts and the full file sets matched on 10,015 inputs. The larger
suite passed 671 cases on each backend and 4,444 Wasm calls. The
suite refused all 105 directed mutations. Automatic mutation and
integration checks are in progress. The consent row advances
to complete at rung 2. Session codecs and the remaining feedback
actions are still partial. See feedback/research.md for timings.

K now owns the record codecs, append requests, file names and clock
fallback in session.rs. The expanded suite passed 849 cases on each
backend and 4,749 Wasm calls. The Rust comparisons include 153 records
and nine mixed files. The configuration set now has 90 inputs. The
file-level codec measurement regressed. See feedback/research.md
for the control drift and paired data. The latest mutation sweeps
and the previous joined integration run are still in progress.
The 20:34 local merge was current. Compiler, delivery and filesystem
notes were unchanged and no CLI group lane had landed.

The lifecycle integration had 9,046 approved and 5,008 residual
sites. The joined run had the three known failures. Stock had
one additional failure in one_run_decides_every_file_on_its_own.
The command `exact fix records.json --dry-run --json` was still
running after 5 s. Both sides passed all nine feedback cases. The
200 outcomes did not match. A fresh paired run is required.

The session build refused all 123 directed changes. The staging
build passed 894 cases per backend and 4,828 Wasm calls. All 39
Rust staging cases matched, including preview text and payload
hashes. The isolated staging comparison regressed. See
feedback/research.md for intervals and mutation results.

Local actions matched 47 Rust cases. Each backend passed 954
cases. The Wasm run passed 4,900 calls and the new directed
mutations failed 10 of 10. Cost is unresolved. The full comparison,
automatic mutation sweep and paired integration are running.

Collector inputs matched 112 recorded cases and 20,000 generated
endpoints. Each backend passed 1,066 cases. Wasm passed 5,018
calls. Thirteen directed changes failed. Isolated cost regressed.
All 40 automatic local action mutations now fail after adding an
empty final receipt field. Live collector operations were excluded.

Send and delete matched Rust in 54 simulated scenarios. The 1,128
cases passed per backend, 5,088 Wasm calls passed and all 16 new
directed changes failed. Five new probes left one equivalent
collector change. Stock passed the prior fix timeout case on
rerun. The rest of the paired suite is running.

All 24 synthetic child runs matched. The expanded suite passed
1,154 cases per backend, 5,114 Wasm calls and nine new directed
changes. The prior full run passed all 143 directed changes.
All 40 automatic submission changes now fail. The reference can
leave its temporary file after a write or flush error. K preserves
the ordering. See feedback/research.md for measured costs.

Receipt files matched in 92 comparisons. Wasm passed 5,172 calls
and all eleven new directed changes failed. The 32-row benchmark
regressed. Both remaining transport changes failed the added tests.
The 21:11 local merge was current. The compiler and host notes
were unchanged. The full suite through receipts is running.

A fresh run through local actions matched all 200 named outcomes.
The library had 9,527 approved and 5,083 residual sites. Stock
passed the previously timed-out case without changes. Each side
passed 190 tests, failed the three recorded cases and ignored
seven. The full feedback run through sent.lsrk passed 1,208
cases per backend and 5,175 Wasm calls. Mutations are in progress.

All 84 incoming and 312 settings comparisons matched. Each backend
passed 1,604 cases, Wasm passed 5,576 calls and all 20 new directed
changes failed. Both paths regressed. All 40 automatic receipt
changes now fail. The local merge at 21:11 was current.

All 53 authoring cases, 47 local requests and 54 send and delete
requests matched after moving the remaining action text and JSON to
K. The updated suite passed 1,653 cases on each backend with 2,428
approved and 1,065 residual Lean sites. The Wasm run passed 5,634
calls. All ten new directed changes failed. The full joined check
through these results and the final automatic sweeps are pending.
Fresh paired intervals on all three mixes overlap zero. Keep Rust.

The feedback source milestone counts decisions and state machines.
The Rust host still performs physical I/O, projects typed values,
supplies Contract parser observations, and formats Serde diagnostic
locations after K rejects a record. See feedback/research.md for
the limits of the measurements and the two equivalent incoming
reader changes. This is not a shipping replacement.

## Earlier accounting notes

The lead froze shared.lsrk, committed PLAN.md and GROUPS.tsv, mapped
the public API in README.md, then ported manual, parse and parts of catalog and fix. All paths
below are relative to examples/exact3/cli. The coverage.csv ledger
counts no scaffolding or foreign source. The 44 table tests passed on both builds.
The budget and reference checks directly exercise the manual.
The others invoke the joined handlers. All 36 top-level tests
and eight authored tests have matching names and results.
The two model and six macOS replacement tests have replay credit.
All three hosts.rs tests run against the K parser and table generator.
The parser replay includes the five synthetic and three real commands.
Session dispatch remains Rust. All ten tests in fix.rs and the single
fix_scenario.rs case passed through the K file and input controllers.

## Shared module results

Four adopted admission interfaces cover three files totaling 1,999
distinct lines. One source, cli/src/ops/check_admit.rs (426 lines),
is complete at rung 2. The host retains only caller arguments,
provider conversions and requested calls for this source. The two
remaining consumers, check.rs (417) and release.rs (1,156), still
own work in Rust. SEAMS.tsv keeps the original waiting paths and
line counts so overlapping interfaces cannot inflate the total.
The Contract session consumer uses the owner's K key, range storage
and callback protocol. The 1,610-line request for a graph driver
remains open in NEEDS.md. Neither of the two admission rows advances.
The stream comparison matched 130 cases and ran one million generated
buffer and path inputs. Five outputs changed for each of two controls.
Paired median costs rose 126.40% for valid buffers and 300.54% for
invalid ones. See admission/research.md for intervals, memory and
the failed local record array and relative artifact path attempts.

The consumer sweep progressed from 29 to 38 to 39 refusals in 40
mutations. The extra pure clipboard lookup is equivalent. See
admission/research.md for the independent reruns of stalled Node
processes and mutation-survivors.tsv for the equivalence argument.
Neither partial caller gets file credit for this change.

## Checks

The December 15 shared admission consumer on 335a4d45 matched 264
comparisons on five CLI fixtures, 308 earlier finding cases, 130 input
cases, 336 report cases and 1,737 path cases. The generated path check
covered one million inputs. The first report rerun lacked contract_types
in a scratch flag list. Rebuilding that list from the locked artifacts
resolved it. The first path capture retained its private build directory.
The revised check compares live paths byte for byte before normalizing
the checkout-dependent part of the stored fixture. The first context
experiment omitted command and translation sites. The retained test uses
admission capture and asserts three native versus four preview calls.

The group check passed 3,282 tests per arm and 18,559 Wasm calls.
The adapter rejected eight skip or replacement faults. The focused
mutation check rejected 21 context faults and 22 path faults.
The first range sweep missed four changes. The next missed one.
A rerun timed out on the unchanged copy before seeding any faults.
The final sweep rejected 40 of 40 on each shared file. See
admission/context-comparison.json and shared/README.md.

Update 6 is active. The 11:49 Pacific merge incorporated b6a8643bd.
The compiler changed at 11:44 Pacific. Three ongoing runs with mixed
pins were stopped and retained as scratch/combined12.log through
combined14.log. The fresh comparison started at 11:50. The shared
record trial passed all 13 cases with edits and borrowed arenas.
The 12:32, 12:52 and 13:12 Pacific merges were current. No other CLI group
landed. At 12:52 the old combined15 group runner reached release,
which had appeared after its private copy. The first exception was
FileNotFoundError for tree/examples/exact3/cli/release. See the full
scratch/combined15.log. Admissions through module passed before the
exception, with 789 three-arm tests, 12,400 Wasm calls and 108
directed faults. The separate release driver completed all 352
three-arm cases, 2,278 Wasm calls and 64 directed faults. The new
driver checks and joins the same private tree. A simulated late
arrival and changed driver passed. The 12:53 copy still lacked a private
test helper in its mutation batch. Stopped that run and the earlier
one missing release after their active children exited. Their logs
are scratch/combined18.log and scratch/combined16.log. The corrected
combined19 run started at 13:01 Pacific. The 13:32 merge was
current and combined21 started with the push comparison.
Despite the earlier group exception, combined15 finished both Rust
runs at 13:37 on 335a4d45. This adapter included verification,
update and module paths. It approved 5,150 sites with 2,891 residual.
All 200 outcomes matched by test name and status. On each side
exact-cli had 166 passes and one fixture failure. The session CLI
had 24 passes, two failures and seven ignored. The same three
failures are recorded below. See scratch/adapter15 for this earlier run.
The overall run failed.
The 13:52 Update 6 snapshot through symbolication and the new
formatter range probes ran with RUST_TREE unset. All 5,774 tests
passed on each of three arms, plus 13 shared layout cases and 45,020
Wasm calls. Both joined builds approved 6,092 and retained 3,419
checks. This predates migration.
The subsequent K-only run through migration passed 5,824 tests on
each arm, 45,445 Wasm calls, 13 shared record tests and five new
admission context tests.
The 14:42 Pacific combined check included the admission consumer.
With RUST_TREE unset, 6,097 tests passed on each arm, plus 46,465
Wasm calls, 13 layout tests and seven shared admission tests. Both
joined targets approved 6,499 sites and kept 3,749 runtime checks.
The 15:00 and 15:09 reruns included the boundary probes. It passed 6,100 tests
per arm and 46,466 Wasm calls with the same layout and Lean counts.
The admission component passed 3,285 tests and 18,560 Wasm calls.
The 15:26 compiler switch invalidated the original mixed session
counts in 3958addc4c. The 14:41 full run was stopped during release
mutations for the same reason. See scratch/session/mixed.log and
scratch/combined26.log. The replacement combined check below used
3214567e throughout. The earlier session comparison, baseline and
mutation sample finished before the change on 335a4d45.
The Contract session client refused all nine mutations. Its
combined admission replay passed 3,287 tests on each arm and
18,583 Wasm calls.
On 3214567e the combined K check passed 6,102 tests per arm,
46,489 Wasm calls, 13 layout tests and 7 shared tests.
The native join approved 6,571 sites with 3,846 checks retained.
Wasm approved 6,571 with 3,846 retained.
The first scratch receipt check passed the join, then failed to
find base/refresh.py. The rerun with the original base directory
linked in passed. See scratch/receipt/combined-missing-base.log.
K now chooses and pairs release receipts. All 196 push cases,
25 document cases and one million generated requests agreed. Each of
four adapter controls changed 48 results. The incorrect error for
[]! was fixed. The final shared sweep refused 39 of 40. See
release/research.md for the equivalent guard and the paired +2.36%
change with an interval spanning zero.
On 3214567e the combined K check passed 6,131 tests per arm,
46,692 Wasm calls, 13 layout tests and 12 shared tests.
The native join approved 6,595 sites with 3,864 checks retained.
Wasm approved 6,595 with 3,864 retained.
The shared host selection record and its release consumer passed
128 differential cases covering 600 steps. Skipping or replacing
K changed all 128 results and all 128 traces. The shared sweep
refused 40 of 40 and the wrapper refused 36 of 40. The interval
for elapsed time includes a 25.27% slowdown. The release source
remains partial.
On 3214567e the combined K check passed 6,260 tests per arm,
47,166 Wasm calls, 13 layout tests and 16 shared tests.
The native join approved 6,655 sites with 3,866 checks retained.
Wasm approved 6,655 with 3,866 retained.
Build options, web decisions and SDK probes passed 266 cases,
one million generated requests and both Rust tests. The test file
advances to rung 2 (30 lines). The shared sweep refused all 40 and
the client refused 38. Median time rose 126.42% for web plans and
203.18% for other builds. See release/research.md for the remaining
provider work, compiler diagnostic and comparison limits.
On 3214567e the combined K check passed 6,639 tests per arm,
49,731 Wasm calls, 13 layout tests and 19 shared tests.
The native join approved 6,790 sites with 3,884 checks retained.
Wasm approved 6,790 with 3,884 retained.
The progress writer matched 51 events, including write failures.
Both controls changed all 51 outputs. One zero-increment mutation
was stopped manually. Eight changes are equivalent on valid inputs.
The in-memory timing regressed. See release/research.md for the
interval, memory, initial archive error and corrected boundary test.
On 3214567e the combined check passed 6,693 tests per arm,
50,190 Wasm calls, 13 layout cases and 20 shared tests.
Native approved 6,813 checks and retained 3,889.
Wasm approved 6,813 and retained 3,889.
The sign callback matched 32 command and completion cases.
Each request control changed 32 traces and each response control
changed 28 results. The two earlier sweeps missed a packet limit.
A read-only mapping now exercises that limit through the real ABI.
See release/research.md. The timing is unresolved.
On 3214567e the combined check passed 6,706 tests per arm,
50,245 Wasm calls, 13 layout cases and 22 shared tests.
Native approved 6,838 checks and retained 3,890.
Wasm approved 6,838 and retained 3,890.
Android staging matched 192 cases and 1,064 packets. Skipping or
replacing K changed 168 answers and 120 host traces each. The two
sweeps each left a relaxation of requires outside its domain.
The release Wasm rerun added 13 calls after the combined snapshot.
The release row still needs its providers. Timing is unresolved.
On 3214567e the combined check passed 7,018 tests per arm,
52,745 Wasm calls, 13 layout cases and 25 shared tests.
Native approved 6,902 checks and retained 3,896.
Wasm approved 6,902 and retained 3,896.
K now selects and repairs the Android diagnostic tail. It agreed
with 130 examples and one million generated inputs. Skipping K changed
127 answers. Replacing it changed 130. The delivery payload is still
open for the owner. The timing comparison is unresolved.
On 3214567e the combined check passed 7,148 tests per arm,
53,398 Wasm calls, 13 layout cases and 28 shared tests.
Native approved 6,918 checks and retained 3,902.
Wasm approved 6,918 and retained 3,902.
Migration names now live in K between list and read. All 48
comparisons agreed. Both controls changed the six relevant results.
The sweeps rejected 37 shared and three client mutations after adding
zero-capacity loans to the Wasm driver. The combined snapshot preceded
those extra checks. The walk is unresolved and inventory regresses.
On 3214567e the combined check passed 7,148 tests per arm,
53,521 Wasm calls, 13 layout cases and 30 shared tests.
Native approved 6,921 checks and retained 3,909.
Wasm approved 6,921 and retained 3,909.
The admission map matched 15,625 generated maps and 1,000,000
insertions. Each control changed 32 collections. The final sweeps
rejected 38 of 40 shared changes and three of three client changes.
Two tests of equality under inequality were equivalent. Larger maps
regressed. The combined snapshot preceded seven more Wasm queries.
On 3214567e the combined check passed 7,149 tests per arm,
53,927 Wasm calls, 13 layout cases and 33 shared tests.
Native approved 6,954 checks and retained 3,957.
Wasm approved 6,954 and retained 3,957.
The K platform guidance callback matched all 288 comparisons.
Both controls changed 130 answers. The shared sweep rejected 40 of
40. The fixed provider makes nine of the 35 client changes equivalent.
Both timing comparisons regressed. The CLI keeps Rust.
On 3214567e the combined check passed 7,437 tests per arm,
54,772 Wasm calls, 13 layout cases and 35 shared tests.
Native approved 6,988 checks and retained 3,966.
Wasm approved 6,988 and retained 3,966.
K retained both file name forms across scheduling and projection.
All 4,007 lists, 48 decisions, 20 schedules, 40 path examples and 84
handler cases matched. Both controls changed 14 schedules. The second
sweep caught a high-byte fault at 16 MiB. The remaining shared change
is equivalent. Projections and rehearsal regressed.
On 3214567e the combined check passed 7,444 tests per arm,
54,870 Wasm calls, 13 layout cases and 37 shared tests.
Native approved 7,006 checks and retained 3,981.
Wasm approved 7,006 and retained 3,981.
K now binds the scheduled edits in order. The 4,007 lists, 48
decisions, 20 schedules, 40 path examples and 84 handler cases
matched. Both controls changed 14 schedules. The updated sweeps
refused 38 of 40 shared changes and all three client changes. Two
equivalent boundaries are recorded. Scheduling regressed.
On 3214567e the combined check passed 7,464 tests per arm,
55,298 Wasm calls, 13 layout cases and 40 shared tests.
Native approved 7,022 checks and retained 4,005.
Wasm approved 7,022 and retained 4,005.
See k-only.json. The full Rust comparison runs separately.

The module study uses 335a4d45. Earlier figures below use Update 5. This section uses the last completed
comparisons for each component. The compiler changed during one run
at 09:18 Pacific. That run was discarded. The unchanged decimal
module initially failed Lean with the new compiler during installation.
It passed with the matching checker, as recorded in the lane blockers.
The first full 91ed8193 comparison finished at 10:18 Pacific. Its
Cargo adapter included both file controllers and the complete model.
That joined library approved 3,816 sites with 2,277 residual. The
group snapshot at the start of that run still contained just the model
for fix. The 10:41 Pacific
comparison included the scheduler and input selector. The linked K
library approved 4,118 sites and kept 2,556 residual checks. That
run began with the group snapshot through file decisions, which passed
121 tests, 4,713 Wasm calls and 40 directed faults. The typed decoder
has separate comparison records.
The first 91ed8193 K-only run passed all 744 tests on three arms
and 4,063 Wasm calls. Native and Wasm each approved 3,687 sites
with 2,251 residual on the joined build. The following counts for
individual groups include the previously recorded runs.


* The native and Wasm Lean builds each approved 619 sites with 444
  residual checks across the imported graph. Six base files match
  snapshot 006. No local stand-ins were needed.
* All 108 tests passed on optimized native, ASan/UBSan and Pilot.
  No test exhausted its fuel. The K-only run with RUST_TREE unset
  also passed, including 273 Wasm calls in Node.
* All 52 real rows and 34 synthetic rows matched Rust. The reference
  page matched all 118,591 bytes. Help used 46,287 of 46,327 bytes.
  A separate native probe matched writes, usage and verb on 1,000,000
  generated rows and 852,505,854 output bytes.
* The suite rejected 8 adapter bypasses and 25 directed K mutations.
  The first automatic sample rejected 135 of 138. On all available
  mutations it rejected 289 of 310. Direct record checks, two more Rust
  inputs and a shared target decoder brought that to 300 of 306, with
  no timeout. The six survivors are recorded in mutation-survivors.tsv.
  One assigns an equal width. Three affect only unused counting storage.
  Two differ on an impossible empty JSON result. The grammar literal had
  no automatic mutation sites.
* The two-module record test passed 13 records and 67 fields in both
  directions. The last 9d7587d8 join approved 3,578 sites with 2,148 residual.
  The parser matched 262 cases on all three arms and 1,137 Wasm calls.
  Its Wasm test export adds one approved site. The generated command
  comparison matched 86,014 successes and 913,986 refusals. The parser
  suite detected ten disabled adapter calls and 27 directed changes.
  The automatic sample rejected 189 of 200. Expanded vectors rejected
  eight of the remaining eleven. The last three leave the result unchanged.
  See parse/mutation-survivors.tsv. The edited words and text cases
  now pass, including preservation of the original token starts.
* Catalog passed 331 cases on all three arms, 1,478 Wasm calls and
  35 directed changes. This includes 52 input and 52 output schemas,
  60 operation listings and 63 version or help calls. The schema panic
  strings for synthetic invalid data still differ. A separate trial
  matched all 69 explanation calls and 35 build-script cases on the
  three arms. The automatic catalog sample has 180 rejections,
  ten equivalent outcomes and two timeouts.
* The fix model matched 4,007 lists, including both orders of the
  2,000 lists from model_tests.rs. The 43 saved vectors passed all
  three arms and 2,194 Wasm checks. The earlier five projections
  rejected eight directed faults. All seven now reject 18 directed
  changes and all 48 automatic samples after adding boundary tests.
  Rerunning the typed adapter matched all 4,007 cases. Grouping took
  216% longer and the five envelope projections took 15% longer at
  the paired median. See fix/research.md for controls and memory.
* The records selector matched 1,000,000 generated inputs, including
  all 20 JSON error classes. On 84 stock and K-backed runs the result,
  text, findings, next steps, artifacts and final bytes matched. All
  90 replay cases passed on three builds. The fix Wasm suite made
  11,214 calls. All 17 directed reader faults were rejected.
  Of 48 automatic faults, 46 were caught immediately and one more
  with an unrelated array after findings. The other preserves the
  requested length. The handler timings in fix/research.md leave
  parity unresolved on all three workloads.
  A second generated million matched the Rust typed decoder with
  499,996 accepted forests and 500,004 refusals. The 100 new replay
  cases passed on all three arms and caught twelve directed faults.
  There were 11,668 Wasm calls across fix. The automatic decoder
  sample rejected 23 of 24 after refinement. The changed root exit
  timed out after 600 seconds. Rust still supplies exact
  field errors and alternate representations. See fix/decode-comparison.json
  and fix/research.md. Malformed inputs regressed 41.41% at the median.
* The schedule matched 20 runs and 40 paths. Its 50 distinct vectors
  passed on all three builds. All twelve directed faults and 32 automatic
  samples were rejected after expanding the boundary checks.
  Before those probes the Wasm suite passed 5,299 calls across the expanded fix group.
  See fix/research.md for uncertainty on the integrated file path.
* The file controller matched 48 real-file outcomes, then replayed
  those decisions on all three K builds. Wasm exercised 4,713 calls
  across the fix group. All twelve directed faults were rejected. The automatic
  sample detected 23 of 24 after retesting. The remaining guard checks
  the same sticky error as the next function. See fix/decision-faults.json
  and fix/mutation-survivors.tsv.
* The replacement driver matched 18 directories and the six original
  tests. All 30 traces passed on the three K builds. The automatic
  sample rejected 31 of 32 after refinement. One change is equivalent.
  The suite rejected all ten directed faults after adding an exact
  check for the collision count. See fix/replacement-faults.json. Rename and rehearsal showed
  paired changes of +15.31% and +2.91% with wide intervals.
* The formatter matched 96 real runs and 1,000,000 span decisions.
  All 119 cases passed on native, sanitized native and Pilot. Wasm
  checked 9,097 calls. All 24 directed changes were detected. Neither
  checking nor replacing established parity. The automatic sample
  rejected all 24 changes to the atomic writer. Contract still supplies
  the formatter itself. See admission/research.md.
* The editor input checks reproduced 126 Rust answers and one million
  generated buffer and path cases. All 156 replays passed on three arms
  and caught 24 directed changes. The formatter and editor suite passed
  all 275 tests and 9,775 Wasm calls, with 4,329 sites approved and
  2,615 residual on native and Wasm. All 48 directed faults were refused.
  See admission/evidence.json and admission/editor-comparison.json.
  The first harness splice reported E0425 for check::run. Narrowing the
  source match restored the entry point. The adapter still uses Rust for
  serde errors, compilation and the Contract session.
* Admission diagnostics matched 308 Rust cases. These include four full
  handlers from table/authored.rs, the 32 list repairs, target overrides,
  root drawings, iOS key parsing and range ordering. All 304 lower-level
  replays passed on three arms and caught 24 directed changes. The joined
  admission Wasm suite passed 10,928 calls. Native and Wasm approved
  4,497 sites with 2,680 residual. See admission/site-comparison.json.
  A short key first trapped in eq_at and the longest list hint ran out
  of space. Explicit length checks and a larger hint buffer corrected both.
* All 78 module comparisons and 1,000,000 generated manifest cases
  matched. The module suite passed 210 tests on three builds, detected
  all 36 directed faults and brought the admission Wasm probe to 12,400
  calls. Native and Wasm approved 4,841 sites with 2,795 residual. See
  admission/module-comparison.json. Receipt publication and manifest
  changes remain experimental. The paired creation and inspection
  medians fell 32.09% and 75.78%, but control variation precludes
  adoption. See admission/research.md for memory costs and intervals.
* The 335a4d45 report projection matched 336 cases, including the
  original Rust loops for diagnostic, target and final results. A
  further 1,000,000 generated reports agreed. All 432 tests passed
  three arms and rejected 24 directed faults. The admission Wasm
  probe passed 14,496 calls, with 4,941 approved sites and 2,807
  residual on both targets. The paired medians for one and 64
  diagnostics regressed 53.21% and 101.79%. Retain Rust.
  See admission/report-comparison.json and admission/research.md.
* The Update 6 path and schema comparison matched 1,737 cases and
  1,000,000 additional prefix comparisons. All 1,764 replays passed
  on three builds and caught 20 directed changes. The expanded
  admission Wasm suite passed 16,562 calls. Native and Wasm approved
  5,006 sites with 2,839 residual. See admission/path-comparison.json
  and admission/research.md. Relative paths and vocabulary lookup
  regressed by 51.03% and 640.82% in paired handler samples.
* Inspection on 335a4d45 passed 217 module tests per arm, 17,477
  admission Wasm calls and four new directed faults. The automatic
  sample recorded 18 rejections, five survivors and one 120 second
  timeout in scratch/inspect-6.tsv. The first harness build stopped
  on LSR0002 for the reserved name out. See admission/research.md.
* The module and admission samples caught 14 and 21 changes out of
  24 respectively. The revised packet and duplicate probes passed
  526 tests per arm, eight directed mutations and 17,488 Wasm calls.
  See scratch/module-6.tsv, scratch/admit-6.tsv, the survivor ledger
  and admission/research.md for the remaining equivalences.
* The repository gate passed all seven budget categories and 22 of 22
  regression tests. Issue format passed. The reference check covered
  299 documents and 1,842 references with zero errors or unchecked items.
  After Update 5 the two full reruns both reached reference validation,
  then reported “LLP references and metadata: spawnSync python3 ETIMEDOUT”
  and “Gate exceeded its 60-second budget.” Running the same reference
  checker alone passed 310 documents and 2,089 references in 47,056 files
  with zero errors or unchecked items. On the first Update 6 rerun
  the seven budget categories passed. Caps tests, issues and references
  then timed out under the shared 60-second limit. See scratch/gate-1201.log.
  Separate runs of the identical three commands then passed all 22 caps
  tests, issue format and 328 documents with 2,169 references across
  49,181 files, zero errors and zero unchecked. See scratch/caps6.log,
  scratch/issues6.log and scratch/refs6.log. The timed gate remains unresolved.
* The integrated command ./check.sh exits 1. It retains the evidence
  and fails if either Cargo suite fails. See evidence.json for pins,
  actual commands and outcomes. Full Cargo logs are in the lane's
  scratch/target/xcli directory.

## Integration blockers

The 16:23 Pacific rerun on 3214567e through migration storage passed
the installer checks. It exercised both Android changes, list storage,
signing, all earlier release, admission, fix, catalog, parse and manual
adapters. The joined library approved 6,921 and retained 3,909 checks.
All 200 named outcomes matched, with 166 CLI successes, one failure,
24 verifier successes, two failures and seven ignored on each side.
All eight bypass checks and 25 directed mutations were rejected.
The root driver exited 1 for the Cargo failures. See evidence.json
and scratch/files/stocklogs for the full test output. The separate
combined K results are in k-only.json.

At 16:13 Pacific the Update 7 integration through signing exited 1
after all four Cargo suites. The installer check at integration.py:232
raised AssertionError for the suffix of check.rs. The check and release
installers had appended their session and signing helpers after the
original test modules. Each original test suffix occurred once, but
neither was at EOF. The two installers now put those functions before
the tests. Independent installation into scratch copies passed both
suffix checks. No test or assertion changed. Logs in scratch/sign/stocklogs
show identical 167 CLI and 33 verifier outcomes in both builds, including
the three failures below. This aborted run did not update evidence.json.

No Cargo package depends directly on exact-cli. The real downstream
client was exact-session-verify's cli suite, which invokes the CLI binary.
The 10:41 Pacific Cargo comparison bypassed fourteen implementations
wholly or in part, including all fix projections, file decisions and
replacement, scheduling and input selection. It predates the typed decoder. All 24 test files and the downstream test were
byte-identical to the originals. All 200 named outcomes agreed.

| Suite | Stock passed / failed / ignored | Adapter passed / failed / ignored | Cargo exit on both |
|---|---:|---:|---:|
| exact-cli | 166 / 1 / 0 | 166 / 1 / 0 | 101 |
| exact-session-verify --test cli | 24 / 2 / 7 | 24 / 2 / 7 | 101 |

1. In every_cli_id_is_produced_by_its_fixture, cli/tests/fixtures.rs
   line 237, the release handler and push.evolution-refused fixture
   disagree on the message. The actual line precedes the expected one.

       The candidate failed the compatibility check: RequiresStagedRecovery { surface: "byte_store", recovery_max_reader: 1, candidate_written: 2 }
       The candidate failed the persisted-state compatibility check: RequiresStagedRecovery { surface: "byte_store", recovery_max_reader: 1, candidate_written: 2 }

2. In seeded_notes_save_reports_the_wire_body_and_replays_the_two_inputs,
   session/verify/tests/cli.rs line 189 splits on a save action followed
   immediately by a newline. Line 60 of apps/notes/app.contract has a
   colon there. The later view marker has the same mismatch.

       called `Option::unwrap()` on a `None` value

3. In seeded_lost_clear_replays_each_edit_and_reports_the_missing_patch,
   session/verify/tests/cli.rs line 217 fails on the initial hostless
   verification counts before the test seeds its edit.

       left: String("incomplete (hostless): 9 held, 0 false, 1 unknown")
       right: "incomplete (hostless): 8 held, 0 false, 2 unknown"

The 12:00 Pacific comparison linked the editor input and overlays as
well as the decoder and formatter. The library was built before the
compiler switched, on 91ed8193, with 4,329 approved and 2,615 residual.
This run matched all 200 named outcomes, including the three failures
above. See evidence.json and scratch/adapter11. The full driver exited
1. It does not count as an Update 6 comparison.

At 11:25 Pacific, after adding the typed decoder and formatter,
stock passed 166 and failed one. The adapter passed 165 and failed two.
Both verifier runs passed 24, failed two and ignored seven. Logs for the
four commands are in scratch/adapter10. The adapter timed out in cli/tests/fix_scenario.rs
at line 80. The test reported “exact fix records.json --dry-run --json”
was still running after 5 s. A direct repeat of the same test binary
passed the complete scenario in 5.41 s with the original per-command
limit. See scratch/reprobe10.log. The timeout remains a failed run. Of the 200 named outcomes, 199 matched.

Two earlier failures occurred while extending the integration.
The joined Wasm build failed with “stack frame size (65808) exceeds
limit (65536) in 'laser_xcli_explain'”. It passed with the catalog
stack setting and the updated diagnostic reader. The first model
overlay failed before any CLI case ran with “error[E0753]: expected
outer doc comment”. The overlay now preserves inner docs at the
beginning of the module. The verification client in that failed
run used the previously built binary and gets no integration credit.
The repaired run matched all 167 CLI and 33 verification outcomes.
Logs for this rerun are in scratch/adapter6. The newer checks use the matching compiler and all seven projections.

An earlier adapter attempt used a longer temporary path. Its output
included “path must be shorter than SUN_LEN”. It passed 152 CLI cases
and failed 15, then passed 9 downstream, failed 17 and ignored 7.
Both runs now use the same short scratch root. No original code, test,
fixture or expectation was edited.

## Performance and next work

On the new context workload the median paired increases were 777.8%
for the binding and 282.7% for the root drawing. The remaining three
workloads are unresolved. See admission/research.md for timings,
uncertainty and memory. These costs include converting the entire
provider input for a lookup. Keep shipping Rust.

On 15 pairs of 5,200 verb renders, K used 74.66% less time with a
prepared table and 63.34% less with projection than the source Rust
formatter. K took 2.30 and 3.29 times as long as matched two-pass Rust.
Peak RSS was 8,978,432 and 9,011,200 bytes for K and 8,945,664 for
matched Rust. On 760 commands, warm parser medians were 1,090,000 ns
prepared and 1,072,541 ns with the cached projection against 1,120,875
ns for Rust. Neither parser interval establishes parity. Peak RSS was
9,764,864 and 9,879,552 bytes for K and 9,633,792 for Rust. See
research.md and parse/research.md for paired intervals and controls.
These library comparisons omit ThinLTO.

The first ThinLTO process comparison includes only manual and parse.
It preceded the command-line edits. All 188 invocations agreed after
normalizing the receipt clock. The four paired intervals include
slowdowns. See research.md for memory and uncertainty. The schema and
handler measurements are in catalog/research.md. Input and output
construction took 150% and 301% longer respectively on the paired
median. No adoption case has been established.

The second process comparison matched all 376 invocations across
eight workloads. No interval excludes a slowdown. With precomputed
diagnostic rows, the isolated 138-call explanation time fell from
50.46 ms to 3.85 ms against Rust at 1.64 ms. See catalog/research.md.

The 91ed8193 release build matched 376 invocations with the catalog
and fix model linked. Single-id explanation regressed by 45.6% with
a 95% interval of +31.8% to +69.7%. No other request establishes parity.
See oracle/process-91ed8193.json for raw data and research.md for memory costs.

The six-workload admission comparison found +982.38% for stdin and
+398.08% for malformed buffer sets. Their peak RSS increased by
393,216 and 835,584 bytes. The other four comparisons remain unresolved.
See admission/research.md for paired intervals and memory, and
admission/oracle/editor-timing.json for samples. Keep Rust in place.

The lead took admission after the 10:33 Pacific fetch of 513a16a27.
The 11:13 Pacific merge integrated 7ed7c602a. The remaining admission
work includes source lookup, diagnostics, compilation and provider inspection. The lead took release after
the 12:12 Pacific fetch of b6a8643bd. Dev, feedback, launch and process
were absent. No shared-type request was pending.
The verification study on 335a4d45 matched all 196 replay cases on
three arms, 1,342 Wasm calls, 1,000,000 generated commands and 32,259
mixed result documents. It rejected all 32 directed faults. Paired
median times rose 23.48% per argument batch and 323.29% per result
batch. Peak RSS was unchanged and up 245,760 bytes respectively.
See release/research.md for uncertainty and the typed session boundary.
Update matched 104 provider cases, 156 K request and completion
checks on each arm, the four original commands against an empty local
origin and 1,000,000 generated offline requests. The release Wasm
run passed 2,278 calls and the update probes caught 32 mutations.
Median time rose 87.38% on flag handling and 87.65% with providers.
Build explanation matched 152 Rust cases, 162 tests per K arm, 12
direct calls and one million generated paths on 335a4d45. It caught
24 directed mutations. The release group now has 2,886 Wasm calls.
The first empty-subject probe trapped in eq_at. Explicit length guards
fixed it. Time increased 110.94% for revision queries, 493.96% for
routing and 314.79% for results. Costs and intervals are in the
release study.
The host comparison on 335a4d45 matched 256 setup renders, eight
signing diagnostics and two unmodified setup calls. The 256 probe
traces check request order against the model. All 520 three-arm tests
passed and the expanded release suite passed 7,270 Wasm calls. The
first fault run stopped at an ambiguous match for unavailable. The
narrowed selection rejected all 32 directed mutations. Setup took
47.84% longer and signing took 30.93% longer on paired medians.
See release/research.md for intervals, memory and provider assumptions.

The 335a4d45 push comparison matched 196 calls and 1,000,000
seeded requests. The first pass reported an untagged enum named
PushReceipt instead of Receipt. The generated pass then exposed
incorrect escaping of U+3DC77 by the toolchain table. The CLI uses
the unmodified module schema escape table matching the pinned
Rust compiler. After both fixes the suite passed 456 tests per arm,
33 directed faults and 11,642 Wasm calls across release. The profile
batch took 181.53% longer. The receipt interval includes a 14.14%
slowdown. See release/research.md. A whitespace check found a blank
line at EOF in the unchanged copy of modules/schema/fields.lsrk.
Kept it to preserve the provider byte for byte.

The 13:30 timed repository gate reported ETIMEDOUT on budgets,
caps tests, issues and references, then “Gate exceeded its 60-second
budget.” See scratch/gate-1330.log. Rerunning each command separately
passed seven categories, all 22 regression tests, issue formatting and
2,169 references in 328 documents across 49,281 files with zero
errors or unchecked references. See scratch/{budget,capstests,issues,refs}1332.log.

The overlay and check samples caught 19 and 23 of 24 changes on
335a4d45. Four new direct cases matched both implementations,
bringing the editor comparison to 130. Replays now include short
duplicate scratch and empty output space. All 162 cases passed on
three arms, four new directed changes were refused, and 17,503
Wasm calls passed. See admission/research.md for two equivalent
changes.

Symbolication on 335a4d45 matched all 72 file cases and 1,000,000
generated typed records. The 213 three-arm replays and 36 directed
changes passed. The expanded release suite passed 12,924 Wasm calls.
The resolver took 165.46% longer by paired median. The full handler
interval allowed a 32.75% regression. See release/research.md.
Rust still decodes the input records.

The fmt automatic sample on 335a4d45 caught 23 of 24. Four new
private range cases passed in a 123-case three-arm rerun and refused
all four directed changes. Admission passed 17,539 Wasm calls.

The 13:52 Pacific merge was current. No other CLI groups or
requests had landed. The latest automatic sample for the admission
atomic writer refused all 24 changes.
The 335a4d45 migration comparison matched all 48 shipping commands.
The first build returned LSR0002 for project. The next returned
LSR0105 because only one of two buffers had the edit marker.
Renaming the parameter and marking both loans fixed the build.
All 50 replay cases passed per arm, all 33 directed changes were
refused and the release suite passed 13,349 Wasm calls. The paired
medians were 259.38% higher without a walk and 22.91% higher with
a walk. The walk interval is inconclusive. See release/research.md.

The lane brief excludes reviewers and remote calls. Astra 6.3, Fable
and Neon seats remain open. The port is experimental. Keep Rust in place.

## December 15 handoff and fix recovery

Manual and parse are done. Fix is the only lead group. Catalog,
admission and release are open to inherit the existing code. All seven
open groups are ready. The imported records test passed 13 original
types and 16 new transfer types in all three modes. The new declarations
cover 61 fields. The Contract graph driver still needs its provider.

The fix comparison matched 4,007 model cases, 48 decisions, 20 schedules,
40 path cases and 84 handler inputs. The item and outcome build passed
456 three-arm tests, 12,457 Wasm calls and both million-input generators.
Each of the two shared sweeps rejected 39 of 40 mutations. The remaining
comparisons are equivalent. The boundaries are in mutation-survivors.tsv.
A scratch comparison initially failed with FileNotFoundError for
cli/admit-input/input.log when invoked by a relative path. The retry
uses the absolute script path. Neither partial file gains coverage yet.
