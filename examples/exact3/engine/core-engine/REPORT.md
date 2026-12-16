# Core engine lead report

## Current snapshot at 9103dc16d5 on 3214567e

The partial port assigns 116 files to twenty fixed groups. Sixteen
production groups supply the combined build. Geometry, traces, scroll
and contracts have completed their assigned differential replays.
All 16 open groups have directories and are ready for their own writers.
The five untouched test files belong to engine. Paint and engine use
the handoff index in EXPORTS.md. Remaining session, scene and event
dependencies are tracked in NEEDS.md and BLOCKERS.md. The authoritative
aggregate is the output of `python3 -B oracle/inventory.py`.
Counts use the original census.

| Highest rung | Files | Census lines | Status |
| --- | ---: | ---: | --- |
| 0 | 5 | 2,473 | Untouched |
| 1 | 0 | 0 | No rows held here |
| 2 | 111 | 58,927 | 23 complete, 25 partial and 63 replayed |
| 3 | 0 | 0 | Stock fixture fails to compile |
| 4 | 0 | 0 | Coordinator review |
| Total | 116 | 61,400 | Each path counted once |

### Contracts

[The 13 files](contracts/coverage.csv) cover 85 unique cases and two
test helpers. The stock and adapted contract builds report E0063 in both
configurations. The pinned generator in scratch added one field to the
external fixture. The portable differential then passed 80 tests. The
expanded native selection passed 69 and failed 16. All three builds
failed at contract.rs line 62 on the same absent revisions. Those
16 tests passed in portable mode. The helper probes passed five
portable and seven native cases in observed and adapted runs.

[The 333 K tests](contracts/evidence.json) passed on all three arms
and Wasm. They cover 919 posts, 2,310 polls, 720 masks, 710 opens
and four key effect decisions. All five seeded changes were detected.
Rust retains the assertions and the underlying session, projection and
event operations. The regenerated fixture is diagnostic only.

### Scroll

[The five files](scroll/coverage.csv) cover 53 distinct cases.
The original, observed and adapted targets each passed 30 portable
and 51 standard native tests. With exact_host_appkit they passed
52 and failed one. The iOS sheet case at audit_p2p3_regressions.rs
line 925 requires unsupported navigationDetent and navigationGrabber
properties in that configuration. It passes in standard native mode.

[All 215 K tests](scroll/evidence.json) passed on all three arms
and Wasm. The 122 dispatch and 65 motion tests include 363 motion
samples and 57 quiet interval requests. Fourteen tests compare scene
packing. Fourteen cover refresh sites and edge declarations. All
seven seeded changes were detected. Allocation counts stay in Rust.

### Other group diagnostics

The native mirror still fails three tests at mirror.rs line 176. The
data and drawing groups report two native clipboard failures. The
drawing group's Apple product reports 24 failures and 16 passes.
The data group reports its blocker as a rung3 string. The aggregate
rejects this shape and now keeps the full diagnostic. Eight checks
covered current and malformed reports, nonzero exits and missing files.

The actual data header batch builds as a separate module against the
frozen CeSpan on both targets. Lean approved 54 sites with 50 residual.
Its three sibling tests passed on all three arms and Wasm. See
[the import recipe](LEAD-NOTES.md) for the initial test module's missing
imports. The data group retains ownership of its ledger.

### Generated traces

All 28 cases passed in the stock, observed and adapted runs,
including four normally ignored probes. The 68 K tests reproduced
46,688 posts and 43,394 revision polls on all three arms and Wasm.
The session mutation failed 68 tests and the raw clock mutation
failed 67. These test-only files retain the census kinds. Their
oracles and the providers underlying K dispatch remain Rust.
[Trace evidence](traces/evidence.json) records the exact roster.

### Geometry

[The six files](geometry/coverage.csv) account for all 72 assigned
tests. The original and adapted targets passed 79 portable and 83
native cases including 11 sibling cases. All 430 portable and 445
native observations matched. The 66 K tests passed on all three
arms and Wasm, including eight grouped class cases. Six negative
controls failed as expected. The local providers refused 93 of 95
seeded changes, with two equivalents documented.

### Web request

[The public interface](EXPORTS.md) and [the K module](shared/web.lsrk)
supply the web job, batch settlement and the static initializer path.
They cover mounted order, mapped site zero, inactivity, property
handles, publication and the root evaluation request. The consumer
still needs the providers in [NEEDS.md](NEEDS.md) for admission, session
work, routes, evaluation and style application. Publication makes no
claim on a consumer's coverage.

The current steering table listed zero lines. The consumer's actual
SEAMS.tsv and four group ledgers identify snapshot.rs (173), head.rs
(517), native_route.rs (902) and plan.rs (703). The audit keeps
those 2,295 lines separate from the 25 partial engine rows with
19,439 physical group lines. Of 123 interfaces, six are adopted,
63 published and 54 open.

The four-file vendor recipe passed all four cases on optimized native,
ASan/UBSan, Pilot and Wasm. The constrained Wasm mount rejected growth
without appending a row. The additional checks for bad phases, bounds
and cursors caught the seven surviving faults in the original sweep.
The final web sweep rejected 40 of 40 mutations.

[The products replay](oracle/web/README.md) passed 16 cases on all
three arms and Wasm. Four URLs produced 12 deliveries, eight published
snapshots with 108 views, four malformed replies and four missing
replies. Inverting the failed-resource branch failed 12 cases.
The Rust fixture provides the batches, verdicts and projection rows.

### Merge 9103dc16d5

Nine groups changed. The 25 partial paths now include gesture_commit.rs
in place of carried.rs. The new 464-row fields file matched the stock
harvest after applying the target signed-zero policy, including all
eight keyframes. This resolves the stale-vector mismatch. The previous
group results below predate these changes. The first 258-input
assembly passed laser check. The lead then refreshed core-route's
location and declaration sources and staged all 16 group adapters.

The first worker run on the refreshed archive passed 38 tests
and failed three in tests::reader. The generated state.rs line 929
expected handle 2 and received 0. The copied timer writer accepted
a mutable Vec<Turn>, bypassing OriginTurns::push. After changing
the joint writer's parameter to OriginTurns, the new run again
matched all 551 engine observations and passed all 41 worker tests.
TurnLog.turns is now adopted. The API still owns the Turn payloads.

[The combined build](shared/evidence.json) at 9103dc16d5 has
258 inputs and source digest
`c77e2a4aed7e22d9205c426ab921984b6af5984f6d5e5eeae2303d9e5662dc3e`.
Native64 and Wasm each had 15,130 approved sites and 9,444 residual
checks. All 70 layout cases, nine provider cases and 70 shared tests
passed. Of 954 historical and current faults, 936 were rejected and
18 have equivalence notes. The two new sweep reports have verified
input hashes. The 22 earlier reports retain their original scope.

The first shared run passed its tests but exited 1 when the source
fingerprint changed during work on the adapter. The new full run
produced identical native bindings, archive, Wasm and shared results.
The linked evidence covers the stage before individual group checks.
[The integration](shared/integration-evidence.json) used that same
native archive. It passed 89 original library tests and four probes,
with four originals ignored. Stock and adapted Cargo builds failed
on the missing clipboard field in the external fixture. Regenerating
only that file added one line. The diagnostic passed 330 tests and
ignored six. Rung 3 remains blocked.

[The URL test](shared/urls-evidence.json) passed 33 cases, three
fixed negative checks and one million generated comparisons. The
repository passed 22 checks and verified 2,475 references in 337
LLP documents.

### Independent groups on the 258-input build

State passed 89 library, 41 worker and 159 other target tests.
Windows replayed all 144 K tests and verified the sampling result
against the original inputs. Fields passed 356 K tests and 44
fixed fault checks with the refreshed 464-row file. Its worker
passed 41 tests, library passed 89 and other targets passed 159.
All three still report E0063 on the contract fixture.

Native stopped on a stale vendor/location/url.lsrk at audit.py:54.
See BLOCKERS.md. Its missing oracle.json was a secondary symptom.
The lead runner now preserves the inventory error and exit code.
In scratch the location owner's new file alone restored inventory
and all 147 ce_native cases passed on the three arms and Wasm.
The lead did not edit the native group or credit that diagnostic
as an aggregate pass.

Snapshot repeated 206 K passes, seven dependent passes, 94 engine
library passes and 160 other passes. Viewport passed 144 K tests,
79 layout tests, 41 worker tests and 248 other tests. Both reported
the unchanged stock E0063. The aggregate rejected viewport's false
rung 3 result despite exit 0. Data passed 92 K tests but still has
no rungs object. Both native development suites reported 100 passes
and two failures.

Routes stopped on the changed core-route declaration prefix. A
scratch refresh passed all 44 provider comparisons and laser check.
Input first stopped on the lead's premature deletion of its receiver
evidence. The new runner retains the original file and requires a
fresh report. With the original file present, input rejected its
stale source digest. No standalone pass is claimed for either group.

Projection passed 183 cases per arm and Wasm, rejected 39 fixed
changes and caught 58 adapter bypasses. The assigned, library and
dependent suites passed 17, 81 and 41 tests. Publish passed 236
cases per arm and Wasm, rejected 57 fixed changes and caught all
75 early returns. The lead originally looked for publish/evidence.json
in the scratch copy and saw a missing file. The corrected reader
checked the actual ce-publish report against its production digest
and rejected incomplete and stale reports in separate tests. Both
groups matched stock on the contract compile failure. Publish's
regression gate passed and its rung 3 result remained false.

The preceding full group run on aa4e82d684 reached snapshot before
the merge superseded it. Snapshot passed 206 K tests, seven tests
of exact-style, 94 engine library tests and 160 other engine tests.
Four library tests and two other tests were ignored. The contract
fixture still failed on E0063. I saved the reports through snapshot
and stopped the obsolete aggregate before viewport (exit 241).
There is no full-suite pass on that revision.

### Joined checks at aa4e82d684

After the dependency refresh, the previous shared check
passed on the 255-input graph with source digest
`4bc404407539039e1377a00b3fc751cedf83b9c03f04da990cf0ec121ac9638e`.
Native64 and Wasm each had 14,662 Lean approvals and 9,287 residual
checks. All 70 declaration cases, nine scene and schema cases, and 70
tests in 24 shared modules passed. The seam and mutation audit passed.
Of 954 recorded faults, 936 were rejected and 18 have equivalence
notes. Only the two fresh sweeps have verified input hashes.

The aggregate credits the standalone Windows replay only when its
report contains the verified compiler, reference, eight input hashes
and complete sampling result. Ten report checks exercised missing
evidence, the original sweep, replay with and without a later stock
failure, and six altered reports. Separate checks rejected a changed
runner and an edited vector. The verifier also accepted the real
Windows evidence in the new full run. All 144 K tests passed on
the three arms and Wasm, as did 38 fixed fault checks. Stock,
segmented and adapted runs passed eight assigned tests with 372
records. The dependent passed 41 tests and other engine targets
passed 248 with six ignored. Stock and adapted contract builds
still fail on E0063. State reproduced the same blocker, and fields
again rejected the missing keyframe vectors.

Native passed the oracle, K, join and generated stages. That includes
33 specification tests, 147 native tests, 15 fields tests, eleven
fixed faults and a million generated inputs per entry for fourteen
entries. The adapter passed 82 library tests, 41 worker tests and
14 native view tests. The two stock-fixture builds failed on E0063.
The stock oracle had 12 passes and three failures. With the regenerated
fixture, the adapted diagnostic passed 279 tests, ignored two and
failed the same three. The new comparison in oracle/group_sweeps.py
was tested on the saved output and nine controls. It preserves the
failed result and checks the names even when the totals match.
These results cover the full command through native.

[The updated providers](shared/providers-evidence.json) matched all
36 pinned row-pair observations, 1,000,369 saved images and a million
value cases. The repository check passed all 22 policy checks and
verified 2,371 references in 337 LLP documents.

The previous joined Rust check used
the archive from this same build. All 551 trace rows matched through
16 adapters, including a drawing resource session. The dependent
passed 41 worker tests. The library passed 89 original cases and
four adapter probes. Four originals remained ignored. The stock and
adapted contract targets both exited 101 at
core-link/tests/fixtures/body.expr line 1 with E0063, missing
Links.clipboard. This blocks rung 3. Regenerating that external file
in scratch added only `clipboard: None,`. The diagnostic then passed
330 engine tests with six ignored. The two fixture hashes match both
independent contract configurations.

### First 255-input integration before the provider refresh

The snapshot owner, route entries, clocks and publication now use
the landed group installers. See [the integration notes](LEAD-NOTES.md).
All 70 frozen records are importable with their 335 fields. The new
K stores in shared/loans.lsrk and shared/covered_slots.lsrk bring
the production build to 255 inputs. The native64 archive and Wasm
module built with 14,646 approvals and 9,242 residual checks per
target. The source digest was
`8faa8d348b74a619ade9cb8b79a7d6e81e0632a1a729593649f4ab70c60b5999`.

The direct native probes passed the 640 conditional operations and
the publication and scroll comparison. The new mutation sweeps
refused 39 of 40 loan changes and all 40 header changes. The single
equivalent byte comparison is in mutation-survivors.tsv. Both
reports include compiler, script, dependency, test and result hashes.
The other 22 shared sweeps are historical.

The first full run on the 253-input snapshot passed the shared
stage, then stopped during state. The journal replay had passed
48 tests when a negative control reported “create test directory:
No space left on device (os error 28)”. The next group copy failed
with errno 28 and the root report was empty. The concurrent 255-input
shared check also stopped during a sibling build in Clang after
the production graph succeeded. These interrupted runs establish
no aggregate pass. The retry passed the shared stage and the state journal
checks. State passed 41 worker tests and 89 library tests with
four ignored. Its stock gate failed on E0063. The regenerated
contract diagnostic passed 78 tests. Windows passed its 144 K
replays. Its standalone command launched a duplicate sweep on unchanged
files. Six wake faults ran before the duplicate sweep was stopped in
registry. This caused a missing registry.tsv. The lead has now verified
the previous 286 Windows faults on the same compiler against 76 source
files and all eight published hashes. An altered script and vector
each failed verification. The aggregate selects the group's replay
option in scratch. Native uses the non-sampling check stages.

Fields stopped at oracle/check.py line 277 with eight missing keyframe
vectors. The additional scratch replay passed all 60 effects tests on
the three arms and Wasm. The earlier aggregate was retired after
fields to avoid another automatic sweep in native. The full group
command has not passed.

### Previous checks at 03cc742837

[The shared check](shared/evidence.json) passed all 70 layouts, 335
fields and the 70 arena and fixed-array edit probes. All 22 shared
modules passed 64 tests on the three arms and Wasm. Across the shared
modules, 857 of 874 mutations were rejected. The 17 equivalents are
recorded in mutation-survivors.tsv. The extra web misuse probes were
run separately on the staged consumer and in the final mutation sweep.
The export, ledger and mutation audit passed.

The joined 236-input graph built on both targets with 14,110 approved
and 8,810 residual sites on each. Its source digest is
`0d6f2af606b253363340048c7815e0238e001da7f72fd0af8fca6479ada170a8`.
[The fresh integration run](shared/integration-evidence.json) checked
the assembly against that source digest and used the same native archive.
The original public trace matched 551 rows through the sixteen adapters.
All 41 worker tests passed. The library passed 89 original tests
and two adapter probes with four ignored. The stock executable's
test list accounts for all 93 originals. The pinned engine contract build again
reported E0063 at engine/core-link/tests/fixtures/body.expr:1:1 for
the missing Links.clipboard field. In the separate diagnostic the
regenerated external fixture differed only by the missing field.
The joined engine then passed 328 tests with six ignored, including
the two passing adapter probes. The three mirror cases that fail under
native selection passed in this default build. The integrated gate
remains failed. The evidence records coverage both at launch and
after verifying the new contract ledger.

`npm run check` passed, including 22 policy checks and 2,305 document
references. Comparing the branch against origin with `git diff --check`
reports a trailing blank line in geometry's copies of
contract/lower/values/edits.lsrk and plan/generated/typed.lsrk. Both
copies match their upstream files byte for byte and remain unchanged.

The full group command on the earlier graph was interrupted during
fields. State and windows had both encountered the pinned E0063. The
root evidence.json belongs to an earlier run. The current separate
checks do not establish a pass of the full group command.

## Prior measurements at e8e8008207

[The shared check](shared/evidence.json) passed with 195 ordered inputs,
12,932 Lean approvals and 8,063 residual checks per target. The two
consumers passed all 70 layouts, 335 fields, 70 arena edits and 70
fixed-array edits. The 21 modules passed 60 tests on all three arms
and Wasm. Across those 21 modules the final mutation sweeps refused
817 of 834 seeds. The 17 equivalents have individual explanations
in mutation-survivors.tsv. The first bounded canvas test still let a
failed drawer insertion report success. A separate name-table memory
limit caught that change in the replacement sweep. The shared audit
passed. The full command started earlier on the 189-input snapshot.
It did not complete the individual group checks. The top-level
evidence.json describes a previous revision.

The previous integration result used the
195-input archive with all fourteen landed group adapters and the
facts update request protocol. The public
trace matched 551 rows. All 41 worker tests passed. The original engine
library roster had 89 passes and four ignored, plus two passing adapter
probes. Both stock and adapted contract builds failed with E0063 at
core-link/tests/fixtures/body.expr:1:1, missing Links.clipboard. With
only that fixture regenerated in scratch, the diagnostic reported
328 passes and six ignored. The rung 3 failure stands.

## Previous snapshots

Merge 95645d51d brought state, windows, fields, native and snapshot.
Merge d45a2a5d3 updated all five groups. Merge 49a000de2 added viewport.
The requests in NOTES.md need no changes to the shared declarations. Neither lead group is marked done.

## Shared work at 549c1a092f

[SEAMS.tsv](SEAMS.tsv) contains 80 entries. Of these, 42 are
published and three adopted in an adapter. The 35 open entries
belong to ten other crates. [NEEDS.md](NEEDS.md) lists the required
operations and their owners. [EXPORTS.md](EXPORTS.md) and
[LEAD-NOTES.md](LEAD-NOTES.md) describe imports and the next code
changes. The largest two rows share 1,928 lines. The seven distinct
rows hold 4,505 group-ledger lines or 4,507 under the lead census.
No row meets the complete threshold solely from these interfaces.

The shared check passed on native64 and wasm32. Its 145 production
inputs yielded 11,344 approved and 6,905 residual sites per target.
All 44 shared tests passed on three arms and Wasm. Across the 15
production files 582 of 594 mutations were rejected. The remaining
12 are equivalent and accounted for in mutation-survivors.tsv.
The build-script probe rejects three omitted calls and three
substituted answers. Its ordinary visitor matches all 7,683 bytes.
The new library roster check compares the actual test names with
the stock Cargo list. In earlier sections, a count of 90 library
passes on the hooks candidate includes a fields adapter probe.
The merged version has two such probes. Both ran all 93 original
library tests, with 89 passing and four explicitly ignored.

## Coverage by highest rung at 549c1a092f

| Rung | Files | Rust lines | Scope |
| --- | ---: | ---: | --- |
| 0 | 85 | 46,580 | No claim |
| 1 | 0 | 0 | No rows at this highest rung |
| 2 | 31 | 14,820 | Sixteen complete, seven partial and eight replayed |
| 3 | 0 | 0 | Stock fixture refuses compilation |
| 4 | 0 | 0 | Coordinator review |
| Total | 116 | 61,400 | Lead counting convention |

These totals report the individual ledgers. Every landed writer owns
one coverage row per path, including the lead's engine subdirectory.
The root coverage.csv contains the four paint paths. Partial counts
include lines still implemented in Rust. Twelve group directories
remain absent.

## Integration at 457d0cb715 on 335a4d45

The joined run with the repaired fields bridge, plan codecs and
K stacking workspace completed. The root evidence.json records
this frozen revision. Both production builds passed with 10,801
Lean approvals and 6,793 residual checks apiece. The seven
lead suites passed 262 tests per native arm and Wasm, rejecting 148
targeted changes. All eight landed groups participated in the adapter.
It matched 551 engine observations and passed 41 worker tests and
90 library tests with four ignored. The table-address regression passed.

Stock and adapted contract builds still exited 101 on E0063. The
separate scratch diagnostic with the regenerated external fixture
passed 327 tests with six ignored. The joined check exited 1.
The individual checks run separately under the full command.

## Earlier integrations

The joined run at 247617322 on 91ed8193 passed 259 tests per native
arm and Wasm, rejected 143 targeted changes and built with 10,701
approvals and 6,757 residual checks per target. The original contract
blocked rung 3. That run predates the plan codec change.

The merge at f871cbfb9 updated native without changing aggregate
coverage. The common schema now provides SC_SHORT without a native
exception. Nine older base files remain in group trees. No lead-owned
copy differs from 006. The native epoch decision is in LEAD-NOTES.md.

## Lead comparisons and integration before the 006 refresh

The 101-input check at 32be431bd exited zero in differential mode.
The combined builds had 8,828 approvals and 7,723 residuals per target.
The seven lead suites passed 205 tests on each arm and Wasm, with
108 targeted changes rejected. This run used the isolated stock Cargo
target and completed the generated catalogue, expression, URL and
byte-admission comparisons. See oracle/differential-32be431bd.json.

The 100-input adapter at 0ff3ea538 matched 403 observations and passed
41 worker tests plus 89 library tests with four ignored. The stock and
adapted contract builds both exited 101 on the missing clipboard field.
Regenerating that fixture in scratch allowed 326 passes with six ignored.
The retry exited 1. See oracle/integration-0ff3ea538.json.

The native group's adapter passed 81 unit, 41 worker and 14 native
view tests. Its regenerated-fixture run passed 279 with two ignored.
The same three mirror tests as in stock failed. The group exited 1.

## Lead comparisons after the 006 refresh

All 640 event-posting observations matched the pinned method in four
configurations. Each arm and Wasm passed 24 tests and rejected seven
targeted faults. The subsequent clock suffix comparison matched 338
traces, passed 25 tests per arm and Wasm and rejected four clock
changes. Each measurement used synthetic peers. The suites overlap.
See engine/oracle/post-comparison.json and clock-comparison.json.

## Group integration at aa1a78cb3

The only incoming change affected fields reporting and its mutation
results. No layout or ledger changed. The 98-input build before the new
launch continuation had 6,683 approved sites and 7,377 residual sites
per target. The older 123-input adapter reproduced 302 engine
observations, passed all 41 worker tests and 89 library tests with
four ignored, and failed at the same stock contract fixture. Its
separate diagnostic with the external fixture regenerated passed 326
tests with six ignored. The check exited 1. Its snapshot matches the
19bfa2eb6 archive. See oracle/joined-19bfa2eb6.json.

The windows check in the ongoing group run passed 117 tests on each
native arm and Wasm, refused 30 targeted faults and rejected 244 of
246 sampled faults with two reviewed equivalents. The adapter matched
372 records, passed 41 worker cases and 248 other engine tests with
six ignored. The stock and adapted contract builds both exited 101
on E0063. The fields group passed 217 tests on each arm and Wasm,
rejected 32 targeted changes and passed 41 worker tests, 89 library
tests with four ignored and 159 separate integration tests with two
ignored. Both contract builds returned 101 with the same E0063.
For native the stock oracle with exact_native and exact_typography
passed 12 tests and failed three before installing the group adapter.
The empty-vector insertion panics in mirror.rs:176:35 are recorded
in BLOCKERS.md. The new base audit found 36 published copies.
All 19 lead files match 006. Ten older exact copies remain across
five group directories. The refresh requests are in LEAD-NOTES.md.

The launch continuation at 31c804df5 passed 19 tests on each native
arm and Wasm. Its 307 observations matched Rust, with 78 targeted
faults refused. The next 96 cases count posted-event queries through
a custom engine. All 403 observations matched at 93ce14fae. Each
native arm and Wasm passed 21 tests and the five new ordering faults
were refused. These are isolated tests with different source hashes.
See engine/oracle/launch-comparison.json and reads-comparison.json.

The 100-input joined graph at 0ff3ea538 built on native64 and wasm32.
Each target had 8,798 approvals and 7,712 residuals. The native and
fields subsets passed laser check. The fixed route suite passed 25 tests
per arm and Wasm, including the location policy case and 24 comparisons
of canonical URLs and complete refusals. Three targeted changes failed.
The larger generated URL harness initially hit E0460 while reusing
a Rust artifact list. An independent capture failed at rust-lld when
two archives disappeared. The new stock target isolates those builds.
A retry after refreshing Cargo's list against the 100-input archive
matched 1,000,000 canonical resolutions including 53,659 accepted and
946,341 refused. The same run matched 1,000,000 byte admissions with
329,201 invalid UTF-8 inputs. See oracle/url-comparison.json for the
seed, counts and source identities.

The older 100-input joined check exited 1 in palette with the same
artifact conflict before reaching integration.

```text
error[E0460]: found possibly newer version of crate `exact_core` which `exact_core_engine` depends on
```

A direct integration retry verified the assembled K source hash against
that archive and reproduced all 403 recorded engine observations.

At 33edb4707 the native measurement fixture matched 634 observations
through the adapted method with synthetic displayed-target, scene and
layout peers. The joined 100-input archive also matched this fixture.
All 23 engine tests passed on three arms and Wasm with the committed
403 observations. The focused run rejected 20 targeted measurement and
session faults. See engine/oracle/measurement-comparison.json and
oracle/url-comparison.json for the separate comparisons.

The build script failure comparison matched the original for 26 pinned
rejections, four host faults, eight flag combinations and 25 synthetic
catalogues. The generated run matched 585,410 exact visitors and all
414,590 panic payloads. The 65 tests passed on three arms and Wasm,
with 25 targeted faults rejected. The separate Lean builds had 595
approvals and 369 residuals per target. See oracle/failure-comparison.json.

The seeded audit of the earlier session log found ten survivors. The
new tests cover empty cursors, invalid payloads, interrupted records and
u32 allocation boundaries. The catalogue had six survivors. Four are
unreachable returns. Two new checks cover scratch exhaustion and a
truncated array. Both updated audits need rerunning.

## Compiler 2f0700f0 and merge 9a723f226

All 68 layouts passed by value between modules with 323 field checks.
The three test arms and Wasm each passed all 68 tests. Both explicit
target builds passed. PLAN.md now recommends imports. The older joins
for record parameters and results are unnecessary. Private functions in
unchanged dependencies still require a scratch join.

State, fields and snapshot changed. The 93-input graph passed laser
check after restoring the fields provider selection. The new schema
lookup passed 67 stacking tests per arm including Wasm, with three
faults rejected. The session history replay covers 307 observations
including five suspended wake attempts. It passed 17 tests on all
three arms and Wasm, with 200 approvals and 167 residuals per target.
All 68 targeted faults failed value tests. The standalone evidence
has the earlier inventory because the run began before 9a723f226.
The 95-input graph built on both targets with 6,527 approvals and
7,278 residuals each. The first adapter compile failed with
E0277 in clock_floor. The lead made the clock read grants through
InputQueue::iter. The retry passed 94 development library cases
with four ignored, eight multi-window cases and nine regressions.
The subsequent 96-input build with cp_tabs passed on both targets
with 6,531 approved sites and 7,284 residuals each. Five tab faults
were rejected. The state differential passed 321 tests per arm. The
first worker run failed a shutdown timeout, 40 passed and one failed.
The same command passed all 41 on retry. Details are in research.md.
The 96-input run stopped at the second Windows check to avoid concurrent
writes in the group scratch directory. The lead now locks each directory.

## Current lead comparisons

The new scene visitor matched one million generated documents, including
414,590 refusals. It corrected the recursion threshold and the overflow
of a JSON exponent. The 37 tests passed on three arms and Wasm, with
18 faults refused. The stacking reader now reduces the declaration's
bindings. The paint archive matched one million assembler expressions
after correcting the generator's empty string pool. All 68 stacking tests
passed on three arms and Wasm. Four new binding faults were refused.
See oracle/catalogue-comparison.json and oracle/expression-comparison.json.
Both files describe isolated comparisons.

npm run check passed, including 22 budget tests. The differential run
at 0f769863c passed all 177 tests per native arm and Wasm, rejected
99 targeted faults and repeated both million-input comparisons. The
source changed during the run, so check.sh exited 1. Its recorded
snapshot hash matches git archive of 0f769863c. The snapshot results
are in oracle/differential-0f769863c.json. The older sampled audit is
being refreshed. The worker timeout
and the earlier stock contract failure remain in the history. No
full integrated pass or independent review is claimed.

## Earlier runs at 57ddbe47c

The long state check passed 307 K tests per arm, 41 worker tests,
89 library tests with four ignored and 159 original fixture tests
with two ignored. The stock and adapted contract builds both failed
E0063. The regenerated external fixture passed 78 cases in scratch.
That run, the 302-row product run with 62 faults rejected and the
122-input constructor build crossed the compiler change. The last
passed the missing-tabs case and eight multi-window tests. These are
historical diagnostics. The later 123-input build on 2f0700f0 passed
both targets with 6,366 approvals and 7,223 residuals per target.

At 57ddbe47c the five updated groups supplied 121 joined inputs with
the lead and common prerequisites. Both targets built with 6,314
approvals and 7,209 residuals each. The two native consumers read
68 declarations and the carrier wrap probe passed. The joined adapter
passed eight development multi-window cases and 94 development library
tests with four ignored. These counts precede the following changes.

Snapshot 005 K powf matched the pinned libm 0.2.16 reference on the
entire channel domain. The platform differed on 23 channels by one ULP
but the threshold decision matched for every RGB triple. The generated
table matched all 33,554,432 stock inset calls. The eight table tests
and eighteen inset tests passed on three arms and Wasm with twelve
targeted faults refused. The raw viewport slice added 48 observations
for 286 engine trace rows. All 17 tests passed on the three native arms
and the isolated builds reported 264 approvals and 183 residuals each.
The first mutation run had a nonunique anchor. See research.md for the
correction. npm run check passed with 22 budget tests.

The full group run started before the colour and viewport changes.
Do not attribute its results to subsequent edits. The stock contract target still fails E0063.

## Updated join at d45a2a5d3

The 75-input joined source passed laser check. Both native64 and wasm32
built with 6,026 Lean approvals and 6,996 residuals. Eight multi-window
cases passed with the expanded adapters and the prefixed route archive.
The carrier wrap probe passed all three execution modes. The earlier full run stopped in the state group. The previous results below apply only
to the groups as merged at 95645d51d.

## Joined work at 95645d51d

The 52-input K graph passed laser check and built a native archive with
2,280 sites approved and 1,577 residual. The expanded Rust adapter installs
code from each group against that single archive. The development library
passed 94 with four ignored. The revision controller brings the join to
53 inputs. Both targets built with the same Lean totals. The multi-window
suite passed eight cases through the new combined adapter. The expanded
adapter matched 238 engine observations and passed 41 worker tests.
The contract target failed on the same missing field as the stock build.
The unmodified library passed 89 tests with four ignored.
Regenerating the external fixture only in scratch passed 326 tests
with six ignored. This is diagnostic only and includes the library.

All five incoming groups passed their independent checks on this pin.
They ran 171 tests per arm and on Wasm, with 25 targeted faults refused.
The updated 13-file lead mutation audit rejected 413 of 422 samples.
The remaining nine are explained in mutation-survivors.tsv. npm run
check passed all four gates with 22 budget tests.

## Verification before 95645d51d

The joined library includes 21 source files in dependency order. Lean
approved 636 sites with 452 residual checks per target on native64 and
wasm32. Both independent native consumers read all 323 fields of all
68 shared record declarations. Record-valued imports and explicit target
builds still require joined source. The native packing test also passed.

| Suite | Oracle inputs | Tests per arm | Changes refused |
| --- | --- | ---: | ---: |
| Inset | 264 colours and modes | 18 | 9 |
| Border | 78 paint calls | 19 | 14 |
| Sides | 25 small catalogues, 8 configurations and 4 host failures | 30 | 11 |
| Stacking | 234 observations | 66 | 37 |
| Palette | 199 vector, tint and diagnostic cases | 27 | 14 |
| Engine | 235 trace rows including 119 lifecycle and 99 queue observations | 15 | 39 |
| Total | | 175 | 124 |

The suites include private and vendored checks. All ran on optimized
native, forced ASan/UBSan, Pilot and Wasm. The native inset comparison
covered 33,554,432 calls. The compiled palette probe matched all 199
inputs. The joined Rust adapter reproduced the entire engine trace.
The separate sampled audit rejected 373 of 382 mutations. The other
nine have explanations in mutation-survivors.tsv. See research.md for
earlier unsuccessful checks, boundary conditions and timing limitations.

Median times for nine paired runs of the colour workload were 37.85 ms
Rust and 23.66 ms K, with 2,304 KiB peak combined RSS. The event ring
benchmark was slower through the K ABI, 2.55 ms against 1.34 ms Rust.
Peak combined RSS was 1,536 KiB. Neither measures integrated throughput.

## Integration before 95645d51d

The joined native adapter passed all 41 exact-engine-worker tests,
89 engine library tests with four ignored and a separate development
library run of 94 with four ignored. These runs overlap. The untouched
and adapted contract builds both failed with Cargo exit 101.

```text
error[E0063]: missing field `clipboard` in initializer of `Links`
 --> engine/core-engine/tests/../../core-link/tests/fixtures/body.expr:1:1
  |
1 | exact_core_plan::Links {
  | ^^^^^^^^^^^^^^^^^^^^^^ missing `clipboard`
```

Regenerating only the external fixture in scratch let 326 engine tests
pass, with six ignored. This includes the library tests and the Lean
programs_match_ledger check. The stock failure still blocks rung 3. Shipping Rust and the
compiler have not changed. No external review was requested.

## Base 006 combined check in progress

The 103-input graph at 8e7a0926d built on native64 and wasm32. Each
had 8,915 approvals and 7,747 retained checks. Both record consumers
and the ring transfer probe passed. The full runner started with state.
An older runner reached snapshot, then failed in rustc at stock/helpers.rs:59:35.

```text
error: extern location for exact_core does not exist: $CARGO_TARGET_DIR/debug/build/exact-core/8c985149de9e9f49/out/libexact_core-8c985149de9e9f49.rlib
```

The same path subsequently existed. Cross-group builds now use a
common lock through the external rustc call. Two simulated overlapping
groups passed a mutually exclusive directory test. This change and
the isolated stock contract target apply to subsequent runs.

## Earlier runner and mutation audit

The engine group in the earlier run passed 26 tests per native arm
and Wasm and rejected all 106 targeted faults. The K source, vectors,
measurement, clock and post adapters matched the current engine suite.
Both target builds reported 233 approvals and 192 residual sites.
See engine/evidence.json. The root invocation began before input
snapshots were added. It exited 1 when the new Rust build adapter
reached the old in-memory K source.

```text
error[E0425]: cannot find function `ce_build_failure` in module `laser`
  --> oracle/adapter/build.rs:57:32
```

The coherent failure-payload build compiled both and matched all
one million generated inputs. The mixed root evidence was archived
in scratch. Only the matching independent engine group is retained.

The additional seeded audit on the older implementation exited 1.
Of 364 faults it rejected 323. Forty survived and one timed out.
See oracle/audit-93ce14fae.json for hashes and counts.

```text
AssertionError: {'file': 'paint/index.lsrk', 'line': '7', 'class': '1', 'was': '<', 'became': '<=', 'result': 'timeout', 'seconds': '600', 'source': 'while lo<hi:'}
```

This changes the loop exit at equality. The revised tests exercise
a count-only store before looking up any existing key.

The snapshot retry ran the original harvest function with the same
source, features and profile. With an isolated Cargo target the
stock binary compiled and matched all 126 committed rows.

## Joining 006 and native at f871cbfb9

At 8e7a0926d the 103-input build reported 8,915 approvals and 7,747
residuals on each target. Its differential checks passed. The adapter
failed while compiling the integrated capture.

```text
error[E0308]: `match` arms have incompatible types
    --> engine/core-engine/src/lib.rs:1028:22
1026 |                 1 => self.sync_auth_fence(),
     |                      ---------------------- this is found to be of type `bool`
1028 |                 2 => reply = self.refuses_raw_clock(&event),
     |                      ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ expected `bool`, found `()`
```

The stock post method discards the fence's Boolean result. I restored
that behavior in the scratch adapter and gave the fixture the same
return type as the real method. The posted capture state remains
observable to K after synchronization.

After native updated, the 105-input build at 354792f6a compiled on
both targets with 8,935 approvals and 7,751 residuals each. The native
subset passed 34 probes on each of the three arms. The parent-chain
probe at that revision matched the result or refusal and reader order
for 256 chains. Its 32 tests passed on all three arms and Wasm and it
rejected six targeted mutations. See oracle/ancestry-comparison.json.

The fields subset without state failed with nine occurrences of
`LSR0102 unknown K function base_m_integral`. The join had omitted the
math functions when the state group existed on disk. It now checks
the definitions included in this build. The full graph retained its
SHA-256 of 4ea40c09473b37be07129df0309c7984aa7ff56cf5a21750040c0b081532a24a.

All three reduced fields graphs now check with zero diagnostics.
The paint, engine and fields subset removed 2,154 of 7,125 checks.
Adding state removed 2,511 of 7,845. Adding native to the first
subset removed 2,613 of 8,756.

The follow-up index audit after adding the count-only probe recorded
38 refusals, one timeout and one survivor out of 40. I stopped the
remaining batch after the index finished because the queued lifecycle
and catalogue sources had changed. The previous loop condition still
timed out. The new survivor at line 35 changed `>=` to `>` at
1,073,741,821. The alternative calculation gives exactly the same
4,294,967,293 words there. The suite already exercises the tie and
both adjacent values.

## Corrected posting adapter at f46327070

All 640 post operations in the four configuration combinations
matched the stock method, K bridge and saved vectors. The 105-input
joined adapter matched the 403 public observations, passed all 41
worker tests and passed 89 engine library tests with four ignored.
Both contract compilations exited 101.

```text
error[E0063]: missing field `clipboard` in initializer of `Links`
 --> engine/core-engine/tests/../../core-link/tests/fixtures/body.expr:1:1
```

With only the external fixture regenerated in the scratch tree,
326 engine tests passed with six ignored. The integration command
exited 1 and no row advances to rung 3. See
oracle/integration-f46327070.json for the commands and source hash.

## Catalogue storage

The new K retry path and the existing single-call interface matched
585,410 generated visitors and 414,590 full rejection messages each.
Both targets verified with 641 approvals and 379 residual sites.
All 67 tests passed on three arms and Wasm, with all 30 targeted
changes rejected. The adapter matched four new storage cases as well
as all eight configurations of the actual catalogue, 25 synthetic
examples, 26 payloads and four host failures. See
oracle/loan-comparison.json. The build file stays partial.

## Differential check at 354792f6a and subsequent retries

The 105-input run frozen before the posting fix passed the seven
differential suites with 240 tests per arm and Wasm and 126 targeted
mutations refused. It then exited 1 with the same E0308 in the first
post arm. See oracle/join-354792f6a.json. Its combined K hash matches
the corrected adapter run recorded above.

The longer group run frozen at 8e7a0926d completed state and windows.
Their native and Wasm suites passed 321 and 117 tests respectively.
Both checks exited 1 on the missing clipboard field. Windows also
passed eight assigned cases, 41 worker cases and 248 other engine
tests with six ignored.

The new engine capture retained every previous row and added 116
count traces for a total of 519. The first replay failed three times
with `[LSR0102] unknown K function ce_lifecycle_advanced` in the
validation probe. The test now checks the same invalid state, empty
progress and changed prefix directly through ce_lifecycle_drain.
The corrected 27 tests passed all three native arms.

## Turn effects

The three pinned methods and the K adapter matched 256 synthetic
traces across eight build configurations. The focused K replay
passed three tests on all three native arms and Wasm, including one
imported Unicode test, and rejected all nine targeted changes. See
engine/oracle/turn-comparison.json. This is a partial lib.rs claim.

The sorted index now halves the interval for at most 31 comparisons.
A u32-length word store can hold at most 2^31 minus one keys. The
older equality-based loop is being audited separately.

When the two engine tests were first assembled together, the generator
failed with `AttributeError: 'int' object has no attribute 'tests'`.
The local wake turn number shadowed the new Python module. Renaming
the local to index restored the assembled suite, including 118 targeted
changes. The default sampled audit also includes turn.lsrk.

The focused wide-count test also passed all 27 tests on Wasm and
rejected all 109 targeted changes. Both target builds reported 236
approvals and 190 residuals. See engine/oracle/wide-comparison.json.
This source precedes the turn changes and bounded index.

The joined graph at a03da54d6 compiled from 106 inputs. Its SHA-256
is a3762fd787309efa7b357b4d9cd87b0705655abbbf70e22a27ae964e34c5816d.
Both targets verified with 8,966 approvals and 7,748 residual sites.
The repository check at 2fec2439f passed all four gates, including
271 LLP docs and 1,707 references across 32,163 files. The check ran
while I was developing the next stacking slice.

The same long group run reached fields. Its nine differential suites
passed 217 tests per arm and Wasm, followed by 41 worker tests, 89
library tests with four ignored and 159 other engine tests with two
ignored. Both contract compilations reported E0063. The group exited 1
and the root continued to native. Unexpected exceptions in the root
runner now retain the error text in evidence.json before rethrowing.

The earlier index with `while lo!=hi` also had 38 refusals, one
600-second timeout and one equivalent survivor out of 40. Changing
`!=` to `==` caused the timeout. The new bounded loop is being
checked separately.

The binding cursor matched all 85 declarations and list-view sentinels.
It performed the same 111 binding reads as stock, avoiding 156 lookups
previously used to prepare the descriptor array. The expanded stacking
suite passed 73 tests on the three native arms.

## Engine at 2fec2439f

The independent engine check exited zero with 237 approvals and
189 residuals on each target. All 29 tests passed on three arms and
Wasm. All 118 targeted mutations failed value tests. The oracle
matched 519 public observations, including 212 read traces, and
the four focused probes matched 256 journal, 338 clock, 640 post
and 634 measurement observations. The current engine/evidence.json
comes from this run. The K source, test driver, fixtures and probe
adapters matched the run copy byte for byte.

The colour cursor matched all 199 palette observations and 256
ancestor traces. All 33 tests passed on three arms and Wasm and
all 27 targeted mutations were rejected. The paint build reported
680 approvals and 401 residuals for both targets. See
oracle/colour-cursor-comparison.json.

The completed binding run passed 73 tests on every native arm and
Wasm. All 47 targeted faults were refused. The million expressions
again gave 400,268 dynamic bodies, 199,799 string literals and
399,933 other literals. See oracle/binding-cursor-comparison.json.

The 8e7a0926d native group run passed 33 specification and 123 native
tests on three arms and Wasm and 12 integration cases with fields.
The adapter passed 81 unit, 41 worker and 14 native view tests.
The contract compilation still failed E0063. The regenerated diagnostic
passed 279 tests and failed the three previously listed mirror cases.
The unmodified reference under the same flags also failed those
three cases, passing 12. The group exited 1. This run predates
the latest native group revision.

## Saved-image eligibility

The new resource probe matched 960 traces from the original open
methods. Both targets built with 241 approvals and 193 residuals.
Three focused tests passed on every arm and Wasm, including one
imported test. All eight targeted mutations were rejected. See
engine/oracle/resources-comparison.json. The dependency is an
unchanged copy of core-data/kept.lsrk. The aggregate and engine joins
select its eligibility predicate. The fresh full run includes this
change. The prior independent engine evidence precedes it.

## Bounded index audit

The bounded implementation completed all 40 sampled changes without a
timeout. kmutate exited 1 after rejecting 39. The sole survivor at line
38 is the same equivalent capacity comparison. Its tie and adjacent
values are tested. The equivalence audit exited zero and the result
is recorded in oracle/index-audit.json with the implementation hash.

## Compiler change during verification

The 108-input graph verified and built on 2f0700f0 with 8,983
approvals and 7,763 residuals on each target. The concurrent engine
run reported 31 passes per arm and Wasm and 126 rejected mutations.
The compiler changed during its mutations. The initial selection
probe also stopped at the compiler pin assertion. Runs spanning the
change are historical diagnostics and cannot certify one compiler.

The merge at 2cd2451f3 updated windows and fields with no change in
rung counts. Four older base files remain, in state, native and
snapshot. The 109-input graph includes windows/wide.lsrk. A full
check started with the new compiler.

On 9d7587d8 the engine built for both targets with 251 approvals and
195 residuals. The 13 product and error observations and 960 resource
traces matched. All 33 tests passed per native arm and Wasm. All seven
selection and refusal mutations were rejected. See
engine/oracle/selection-comparison.json.

The earlier run named all107 actually joined 108 inputs. The hash of
the reassembled source agrees with the built file. I stopped both
obsolete full checks between groups after the compiler changed.
The old state and snapshot commands both exited 1 on E0063. Snapshot
passed 7 dependent tests, 94 engine library tests with four ignored
and 160 other engine tests with two ignored. The new full check
started again from state with one compiler.

The joined run at a03da54d6 passed 242 tests on each arm and Wasm
and rejected 131 mutations. Its adapters matched 519 observations
and passed 41 worker tests plus 89 library tests with four ignored.
The unchanged external contract failed E0063 on both paths. The
regenerated diagnostic passed 326 with six ignored. The command exited
1 at the final pin assertion after the compiler changed. The archived
oracle/join-a03da54d6.json lacks this last exception because that
runner did not yet record exceptions. Its overall passed field is false.

The first 109-input build on 9d7587d8 verified and built on both
targets with 9,123 approved checks and 7,967 residuals per target.
Both consumers passed the 68-record import and return probe. The
lifecycle extension adds 32 request rows for 551 stock observations.
The probe initially failed E0433 on Reason. Using exact_location
from the pinned Cargo artifacts fixed the import. The three native
arms and Wasm passed all 35 engine tests. The joined adapter and
mutation checks are still running.

The updated check repeats the pin and binary checks between groups and
before accepting comparisons. The engine check records exceptions.
A synthetic pin change and a substituted checksum input both produced
the expected RuntimeError. The actual pin and binary passed. npm run
check passed 22 checks, issue formatting and 1,731 references in 271
LLP documents, with zero unchecked.

## Lifecycle and sync on the new pin

The joined 109-input build with lifecycle requests at 05df1bf53
passed the disposable ce_capture example. Its 551 rows match the
stock output byte for byte. The example uses all seven bridges.
The wider check continues separately.

The sync probe subsequently matched 2,560 observations. The isolated
engine verified and built with 252 approvals and 196 residual checks
per target. Both focused tests passed on three arms and Wasm and all
seven targeted lookup changes failed. This probe uses loan stand-ins.
See engine/oracle/query-comparison.json.

The full run at 5a4b97627 reached windows and failed before building
that group. The scratch tree lacked ../../../base/snapshot, causing
FileNotFoundError in windows/oracle/build.py:25. The lead runner now
stages each group with its sibling references. Windows verified every
base and route copy there. Native's text and gradient also match.
I supplied the reference paths to the older scratch tree before its
native step. The original windows failure remains in its result. A
separate windows rerun uses the corrected runner.

The independent engine at 05df1bf53 completed all 143 targeted
mutations with zero survivors and 35 passes per native arm and Wasm.
The saved engine/evidence.json for that run predates synchronous
lookups and the new target probes.

The queued turn probe matched 110,592 traces across eight isolated
configurations. The new target and fence read order passed 4,096
comparisons. The engine reported 253 approvals and 196 residuals per
target. Two focused tests passed on every arm and Wasm. All seven
targeted changes failed value tests. See
engine/oracle/dispatch-comparison.json.

## Constructor and data admission

The merge at 3b5476346 brought the compiler sources and additional
windows audit probes. Group interfaces, manifests, K and ledgers are
unchanged. The joined graph including synchronous and event lookup
decisions verified and built on 9d7587d8 with 9,125 approvals and
7,968 residuals per target. The sync engine run passed 36 tests on
all arms and Wasm and rejected all 150 changes.

The route comparison with eight table cases passed 33 tests on each
native arm and Wasm and rejected three changes. It compared one
million URLs and one million byte admissions again. The K-backed
constructor validator matched every new table case including four
refusals. See oracle/admission-comparison.json.

The usage fixture initially failed LSR1002 and LSR1013 on rebinding
a returned view. The scalar result rewrite is in BLOCKERS.md.
Three focused tests passed on three arms and Wasm, and all seven
usage mutations failed value tests. Both builds reported 257 approvals
and 200 residuals. See engine/oracle/usage-comparison.json.

Seven refreshed vendor files match the upstream bytes at 3b5476346.
The combined graph still has 109 inputs. All lead-owned vendor files
outside base match their upstream paths. The new reference snapshot
and the private group copy had the same fingerprint. The windows
reference check passed there. The engine run before this dependency
refresh passed 39 tests on each native arm and Wasm. Its mutation
run is in progress.

## Joined check at 05df1bf53

The first 109-input join with lifecycle requests exited 1 on E0063.
The root evidence.json now holds this joined run on 9d7587d8. It
predates sync, event, usage, route and stacking extensions. The build
reported 9,124 approvals and 7,968 residuals per target. The seven
paint and URL suites passed 244 tests on each native arm and Wasm,
rejecting 136 changes. The example matched 551 engine rows and the
worker passed 41. The engine library passed 90 with four ignored.
Both contract compilations failed on the missing clipboard field.
Regenerating that external fixture alone gave 327 passes and six
ignored. This run omits the individual group commands.

The lead's 37 Python scripts parse under the Python 3.9 grammar.
The length check rejects a short fact vector and the streaming compiler
hash matches the prior implementation. The lane-free shell defaults
passed with the disposable Rust checkout as EXACT3_BASE. macOS was
not run. The snapshot zip issue is in LEAD-NOTES.md.

The stacking bridge matched 234 committed observations, including
112 real input reads. It also checked 1,536 request decisions against
the schema. All 75 tests passed on three arms and Wasm. All three
new targeted mutations failed. See oracle/stack-loans-comparison.json.

## Full check with staged references

The 5a4b97627 run on 9d7587d8 completed the state and fields checks
with 321 and 260 K tests respectively on each arm and Wasm. Each
group exited 1 on the known stock E0063. The windows group failed
before testing because the lead runner had omitted base/snapshot
from its temporary tree. A new copy with the corrected reference
layout reached the windows mutation checks. I interrupted the older
run at the lock between groups (exit 254) once the new full run at
a1c13045c built both targets with 9,146 approvals and 7,973 residuals.
The full run continues.

Engine evidence at 8578b610c records 39 passes on each native arm and
Wasm with 164 refused changes, 1,600 data usage traces and 110,592
dispatches. This precedes the refresh of the shared schema.

The Linux release inset benchmark passed with LTO disabled. All nine
pairs returned checksum 985408221561424. The bare enqueue comparison
matched 1,536 calls, passed three tests per native arm and Wasm and
rejected all six changes. The two builds reported 265 approvals and
200 residuals. See engine/oracle/enqueue-comparison.json.

## Joined check at e6a260708

The joined run with sync lookups and event selection matched 551 engine
observations and passed 244 tests on every native arm and Wasm. All 136
changes were refused. The worker passed 41 and the library passed 90 with
four ignored. Both stock and integrated contract compilation failed on
the missing clipboard field. Exit 1 remains in evidence.json. Regenerating
only the external fixture in scratch gave 327 passes and six ignored.
This joined run predates the new admission and stacking reader changes.
It omits individual group scripts. The latest npm run check passed
22 tests and checked 1,840 references with zero errors.

## Isolated windows retry

The windows rerun passed 144 tests per arm and Wasm and generated
two million cases. Of 286 sampled mutations 282 were rejected. The
four survivors match windows/mutation-survivors.tsv. The worker passed
41 and the library plus noncontract integration tests passed 248 with
six ignored. The check exited 1 on the fixture E0063. The base path
failure from the earlier isolated run is resolved.

The new engine audit on 3094322dc refused 40 of 40 changes to run and
39 of 40 to resources. The surviving success argument at entry is
unobservable because ce_open_kept returns from its previous==0 branch
before reading success. The reason is in mutation-survivors.tsv.

## Scene row pairs

The engine check at a1c13045c passed 40 tests per native arm and
Wasm with 164 refused changes. Its evidence predates bare queue and
row replacement. The row-pair extension matches 36 calls and 70
lookup requests including four missing numbers. Both targets built
with 403 approvals and 360 residuals. Ten tests passed on each native
arm and Wasm and all ten mutations failed value tests. See
engine/oracle/pairs-comparison.json. The 111-input graph contains
a single copy of SceneWindow. Combined verification is pending.

## Diagnostic lengths

Two of the 40 sampled product faults survived at 3094322dc. Both
changed >= to > in the same expression on line 55. Equality on the
first length was already caught by the second check. Equality on the
second length could expose SC_SHORT as a valid required size. The
new ce_detail_size uses schema sc_fits and tests the combined limit
directly without a four-gigabyte allocation. All 50 engine tests
passed per arm and Wasm. Both targeted mutations were rejected. See
engine/oracle/capacity-comparison.json. A new random sample is pending.

The new compiler sample at 3094322dc also refused all 40 lib changes
and all 40 lifecycle changes. Of the 160 sampled changes to lib, run,
resources and lifecycle, 159 were refused and one is equivalent.
The direct audit initially lacked RUST_TREE. With oracle/env.sh loaded
the check of these four files passed. The previous three lifecycle
equivalences moved to research.md because they were absent from this
sample. The larger frozen audit still uses its initial survivor table.

## Joined check at cef9e5226

The 109-input join with the new route, admission, stacking and bare
queue changes matched all 551 engine observations. The graph built
with 9,146 approvals and 7,973 residuals on both targets. The seven
suites passed 258 tests per native arm and Wasm and rejected 139
changes. The worker passed 41 and the library passed 90 with four
ignored. Both stock and integrated contract builds failed with E0063
and the joined check exited 1. The regenerated external fixture yielded
327 diagnostic passes and six ignored. The root evidence.json records
this joined run without group scripts. The new 111-input row-pair
join has now built both targets with 9,284 approvals and 8,134 residuals.

The full check at a1c13045c finished state and windows, each blocked
by E0063, and began fields. The 3094322dc audit rejected 40 of 40
changes each in queue and launch. Session rejected 39 of 40. Changing
the header check from >= to > allowed an impossible full-length payload
to appear exhausted. A new equality test uses the same invalid cursor
and verifies the output loan is untouched.

## Direct calls and layout teardown

The [direct comparison](engine/oracle/direct-comparison.json) matched
100 method calls across standard and bare builds and 128 layout
retirement scenarios with 400 polls. The joined engine slice built
with 404 approvals and 361 residuals on both targets. All 52 tests
passed on each native arm and Wasm. All 12 targeted changes failed,
including the session header equality fault. The older 3094322dc
revision sample also rejected all 40 sampled changes. Full integration
of the direct-call bridge is pending.

## Viewport at 49a000de2

The six landed groups and both lead groups assemble with 121 inputs.
Viewport needs no shared type changes. Its staged adapter installs in
the private tree. All lead vendor files outside base still match.
Base 006 is current. The aggregate ledger adds one partial source
and four replayed tests from viewport. The new combined check is
pending. The full run beginning at a1c13045c predates viewport.

## Joined check at e92266aa2

The 111-input row pair run passed the 258 tests per native arm and
Wasm and refused 139 changes. Joined execution matched the 551 rows
and passed the worker (41) and library (90 with four ignored). Stock
and integrated contract tests stopped at E0063. This joined run exited
1, with the stock error. Regenerating the external fixture
in the scratch overlay yielded 327 passes and six ignored. The live
indexed and unindexed comparison in the scroll and full-list swap
case passed there. The row-pair benchmark was ignored. The later
121-input build including viewport at 4c72576e7 returned 9,671
approvals and 8,242 residuals per target. The integration results for
that build follow below.

## Viewport sample provider

The engine now borrows the viewport group's sample conversion and
uses its result in the constructor bridge. The 189 viewport fixtures
and one million generated inputs matched, including refusal storage.
The 634 native measurement traces still matched. Both engine targets
built with 466 approvals and 378 residuals. All 54 tests passed per
native arm and Wasm and all five targeted mutations were rejected.
See engine/oracle/constructor-comparison.json.

The 3094322dc sample changed the lower bound loop condition from
< to <= and hit the 600-second timeout. A second change from mid+1
to mid-1 also stalled. The new implementation has a 32-step bound
for u32 indices. The old audit is still in progress. Fresh sampled
evidence for the revised search is pending.

## Initial defaults

The engine check now also replays four combinations from the first two
initial_tests cases with the schema's text and control implementation.
The first comparison stopped at LSR0105 when comparing the u8 numeric
and ligature flags to the vector's u32 words. Explicit widening fixed
both. Four tests passed on all native arms and Wasm and all four
changes were refused. Both targets had 145 approvals and 51 residuals.
See engine/oracle/initial-comparison.json. The file remains unclaimed.
The complete list, projection and command path is still missing.

The 121-input combined graph at 1d6071480 built with 9,669 approvals
and 8,243 residuals per target. The full check is queued at the group
lock. The prior check passed the fields comparison, then failed on
the known E0063. Native is running. The 3094322dc measurement sample
reported 38 refused, two timed out after 600 seconds each and zero
survivors. Neither timeout counts as a rejection.

## Native at a1c13045c

The native group run passed 139 K tests per native arm, 81 library
tests, 41 worker tests and 14 native-view tests. The default contract
fixture hit E0063. The native stock oracle passed 12 tests and failed
three in mirror.rs:176:35. Regenerating the external fixture gave
279 passes, two ignored and the same three failures. See BLOCKERS.md
and the native section in LEAD-NOTES.md. No Rust pin change was made.
The full run beginning at 1d6071480 has started its state check.

## Sampled audit at 3094322dc

The full 12-file sample of 480 changes refused 474. Four survived
and two timed out. Clock and turn each refused 40. The audit exited
1 at the first timed-out measurement. Replaying all reports with
the new diagnostic still exited 1 and reported both 600-second
timeouts and every survivor signature. The two product mutations
shared a signature because they changed different comparisons on
the same line. The four survivors were those two, the session header
equality, and the equivalent resources argument. Targeted coverage
and the revisions are above. The d1a55a319 sample is underway.

The repository npm run check passed 22 tests and checked 1,889
references across 39,662 files without errors at 49a000de2 plus
lead changes through d81bce923.

## Joined check at 4c72576e7

The 121-input graph with viewport passed the same 258 tests per
arm and Wasm and rejected 139 mutations. All 551 observations matched
and 41 worker tests plus 90 library tests passed with four ignored.
Both contract builds stopped at E0063. The regenerated fixture gave
327 passes with six ignored. The joined check exited 1. The root
evidence.json records this run, before ce_product used ce_sample.
Individual group checks are separate. At 1d6071480 the state check
also reached E0063. The new measurement and session samples at
d1a55a319 each rejected 40 of 40 with zero timeouts.

## Stacking workspace

K now sizes flags and masks from the widest sibling set and checks
all cumulative ends before editing the candidate map. After LSR0010
on two unparenthesized shifts in the tests, the corrected build
passed 76 tests per arm and Wasm and rejected four focused changes.
The oracle reproduced 234 stock observations and checked 500,000
valid and 500,000 malformed offset tables. Coverage remains partial.

## Snapshot check and viewport update

The a1c13045c snapshot check passed 169 K cases on each native arm,
seven dependent tests, 94 engine library tests with four ignored
and 160 other engine tests with two ignored. The stock and adapted
contract builds failed with E0063. The group exited 1.

Only viewport changed in this crate at 74a884c05. Its ledger adds
more partial implementation of the same path. No totals change.
The updated adapter stages with the common archive. The lead
constructor fixture selects the sample loop including the 189
previous inputs, leaving the new drivers to the full group check.
The updated aggregate is awaiting a build slot. At d1a55a319 the
revised product sample also rejected 40 of 40 with zero timeouts.

## Engine at 9678f7049

The engine check exited zero with 54 lifecycle and four initial-value
tests on each native arm and Wasm. All 196 lifecycle changes and four
initial-value changes were refused. The harness matched the 551 public
observations and 189 constructor samples plus one million generated
constructor inputs. See engine/evidence.json for the full breakdown.
This is before the new schema column and settings bridge. The d1a55a319
sampling of row pairs and lib.rs rejected 40 of 40 each with no timeouts.

## Settings at 31f941fd6 and sampled changes at d1a55a319

All 56 tests passed on three native arms and Wasm. All 18 targeted
mutations failed. Both targets had 473 approvals and 383 residuals.
The 1,280 configuration cases and 173 column and refusal cases
matched. The viewport constructor matched the updated sample loop
and one million generated inputs. See engine/oracle/settings-comparison.json.
The full check with 128 inputs is running. In the 1d6071480 run
windows passed 41 worker tests plus 248 selected engine tests with
six ignored. The contract still failed at E0063.

The sampled audit at d1a55a319 finished with 240 of 240 refused and
no timeouts for measure, session, product, pairs, lib and turn. See
oracle/audit-d1a55a319.json. This predates the new settings code.

## Joined check at d92cef3ed

The stacking workspace run built with 9,670 approvals and 8,247
residuals on each target. All 259 tests passed per arm and Wasm,
and all 143 changes were rejected. All 551 engine observations
matched. The worker passed 41 tests and the library passed 90 with
four ignored. Both contract builds stopped at E0063. Regenerating
the external fixture gave 327 passes with six ignored. The check
exited 1. The root evidence.json records that run, before the
updated viewport and settings changes.

## Current assembly and sample

At 31f941fd6 the updated graph with 128 inputs had 9,893 approvals
and 8,268 residuals per target. At 8f437cf65 npm run check passed
22 tests and checked 1,978 references in 43,424 files. Sampling product
and stacking rejected 80 of 80, zero timeouts. The audit exited 1
with `obsolete [('paint/stacking.lsrk', '27', '>=', '>')]`. This
older site was absent from the sample. Removing its allowance and
auditing the same two reports exited zero. See oracle/audit-8f437cf65.json.

## Updated groups at 0b618a2e6

Fields now records carried.rs as partial. Viewport now records
viewport.rs as complete. Both stay on rung 2. See LEAD-NOTES.md
for the markdown scratch change, the downstream native copies and
the viewport exchange. The lead refreshed the evaluator wire and
the paired route declaration and Rust wire projection. All 42
lead-owned non-base vendor files match their providers. The 128
inputs assemble. Full and joined checks at 31f941fd6 and e2dd0c5af
precede these three group updates.

## Compiler change during integration

The shared pin changed during the checks from
9d7587d8ff26367b49c573e7b913cfbdd79e2d64 to
91ed8193ec878057442a32463ff2c33e4a7b57be. The full run at a1c13045c
exited 1 on `RuntimeError: compiler pin changed during check` during
the stacking replay. Neither that mixed run nor the other checks
overlapping the pin change supply current compiler evidence.

On the new compiler K decoded saved images and checked their resource
types. The stock and adapted decoder agreed on all 1,000,369 inputs
and the scheduler comparison matched 960 traces. A full rerun is
needed. The root and engine evidence still describe the earlier pin.

The 1d6071480, 31f941fd6 and 14e99a963 full checks each exited
1 with the same compiler pin change. At 1d6071480 fields also
reported `RuntimeError: compiler changed during check`. The latter
two full runs reached the state lock without starting that group.

At 083fae14e with compiler 91ed8193 the engine builds had 905
approvals and 599 residuals per target. The 58 tests passed per
native arm and Wasm and all nine focused saved-image changes were
refused. See engine/oracle/saved-comparison.json. The 130-input
aggregate and group checks have started on the same pin.

The joined e2dd0c5af check exited 1 on the compiler pin change after
the diagnostic run. It is also excluded from current evidence. The
new 083fae14e aggregate has 10,669 approvals and 6,749 residuals on
both targets. The latest output bridge compared 101,981 encodings
with the stock Rust method. All 59 tests passed per native arm.

At a44147f83 the 59 cases also passed on Wasm and the 16 targeted
image changes were all rejected. Native64 and wasm32 each had
939 approvals and 618 residuals on the engine graph. See
engine/oracle/encoding-comparison.json. The 083fae14e full run
predates writing saved images through the K bridge.

The f77a32a63 sample of engine/image.lsrk exited 1. It rejected 38
of 40, with zero timeouts. The surviving changes on line 29 were
`>` to `>=` and `or` to `and`. The latter duplicates an already
covered comparison. The former needs a full index. Empty and single
legacy images exercise both equality boundaries in the new replay.

The revised image check passed all 60 tests per native arm and Wasm,
including both exact fits. All four targeted changes were rejected.
See engine/oracle/loan-comparison.json. Rechecking all 1,000,369
inputs and 101,981 encodings found no disagreement.

## Fields at 513a16a27

The 91ed8193 compiler is now in the branch history. The fields
group restored its complete claim for carried.rs. The lead copy
of core-eval/types.lsrk now matches upstream. Its new checked_wire
field is outside the writer record selected by the lead.

The state run on 083fae14e passed 321 tests per arm and Wasm,
41 worker tests, 89 library tests with four ignored and 159 other
engine tests with two ignored. The contract still hit E0063. The
separate regenerated contract passed 78 cases. The group exited 1.

The f77a32a63 joined check exited 1 after the known contract
failure and a second failure at publication/structure.rs:151:5.
The library passed 89 with one failure and four ignored. In
structural_rows_move_whole_tables_into_empty_destinations the
assertion reported `rebuilt the text table`. The bridge used the
prior fields revision. The correction at 513a16a27 is in review
against that same aggregate archive. See LEAD-NOTES.md.

The image sample at 605467e0d refused 39 of 40 with no timeouts.
The audit exited 1 on line 72 changing > to >=. Added a comparison
that fills the 524,288-byte image exactly before another entry.

The updated fields bridge passed the exact table-address regression
using the former joined archive and changing only the staged carried.rs.
The subsequent engine library run passed 90 with four ignored. The
older 91ed9354b and 083fae14e runs still use the superseded bridge.

The 40d7075f5 settings passed 60 engine tests per native arm and Wasm,
and rejected all six targeted image changes. All 101,982 image encodings
and 1,000,369 decode comparisons matched. See
engine/oracle/full-prefix-comparison.json. The new full check includes
the current fields bridge.

## Driver correction after 247617322

The joined run at 91ed9354b with the old fields installer exited
1 with the same structural_rows_move_whole_tables_into_empty_destinations
failure, 89 passed, one failed, four ignored and E0063. At 40d7075f5
the current whole graph built with 10,701 approvals and 6,757 residuals
on each target.

The full standalone engine run at 247617322 failed in engine/oracle/run.py
line 310 on `AttributeError: 'str' object has no attribute 'compare'`.
The local saved string hid the saved module. The focused driver had
called that module directly. Renamed the resource observations to
resource_rows. Frozen full checks at 083fae14e and 40d7075f5 predate
the correction and cannot validate the new engine group.

The 247617322 image sample refused 40 of 40 with no timeouts. The
audit of the same reports after the driver correction also exited
zero. See oracle/audit-247617322.json. I stopped the obsolete
40d7075f5 check at the state lock before its first group (exit 241).
The full runner at that snapshot still had the shadowed module.

The windows check at 083fae14e passed 144 K tests on each native
arm and Wasm, 41 worker tests and 248 selected engine tests with
six ignored. The contract still failed with E0063. After state and
windows finished, I stopped this superseded run during fields
generation (exit 241). It held the group lock and contained both
the old fields bridge and the driver error. No fields result from
that run counts. The replacement full check started at bc72548b7.

At bc72548b7 npm run check exited zero with 22 of 22 tests,
issue format checks and 2,089 references across 310 LLP documents
and 47,011 files. There were no reference errors or unchecked links.

## Saved-value transport after 7838fc7e9

A scratch probe first exited 101 at saved.rs:38 on
`assertion failed: Items::ptr_eq(a, b)`. I had assumed the decoder
would share the first two equal records. Both the Rust and K decoders
start caching on the 64th eligible object. The revised probe compares
object and string identities against stock Rust for adjacent rows and
includes 70 repeated records at 14, 15, 24 and 25 text bytes.

The first K test used out for a local buffer name and failed with
`[LSR0002] expected binding name; found out`. Renamed it dst.
The revised native comparison matched 1,000,000 typed values,
1,000,369 image inputs and 101,982 encoded images. Plan K now owns
both value codecs. The Rust session still holds typed objects and
the sorted map.

At 01ef04130 the focused engine build passed on both targets
with 1,039 Lean approvals and 629 residual checks each. The eight
image tests passed on each native arm and Wasm. All three new
targeted changes were rejected. See engine/oracle/value-comparison.json.
The full engine check for this revision has 228 lifecycle changes
in addition to four initial-value changes. The bc72548b7 combined
run predates these value codec changes.


The full bc72548b7 run repeated state on 91ed8193. It passed
321 K tests per native arm and Wasm, rejecting 28 targeted changes.
Worker passed 41. The engine library passed 89 with four ignored,
other unmodified suites passed 159 with two ignored, and the
regenerated contract passed 78. The group exited 1 after the
stock and adapted contract both failed with E0063.

## Integration at 7ed7c602af

The fields, native and viewport updates leave the aggregate at
31 files on rung 2. The 130-input joined production source matches
the running 6cb195ec9 snapshot byte for byte. That build with the
plan codecs passed both targets with 10,797 Lean approvals and
6,772 residual checks each. The viewport oracle changed. Its new
checks require a separate run. See LEAD-NOTES.md for the two
group decisions and outstanding downstream vendor refreshes.

Windows at bc72548b7 passed 144 tests per native arm and Wasm,
38 targeted changes and 282 of 286 sampled changes with four
documented equivalents. The worker passed 41 and the selected
engine suites passed 248 with six ignored. The stock and adapted
contracts failed with E0063. The group exited 1.

## Staging correction and compiler 335a4d4504

The bc72548b7 full check exposed a missing scratch reference in
native/oracle/audit.py. It exited 1 on
`FileNotFoundError: [Errno 2] No such file or directory: '../../../location/store.lsrk'`.
The lead now stages location alongside base, route and kernel/schema
at both levels. Running native's inventory again through both copies
passed five paths, four base files, thirteen dependencies and four
Unicode tables. No native group edit was needed.

The compiler changed at 19:45 UTC while the earlier checks were
still running. I stopped the 01ef04130 standalone engine check
during lifecycle mutations (exit 143). The three-arm 61-test result
preceded the change. There is no full mutation count from this run.
The lead now checks the pin and binary before each mutation so a
compiler change stops stale runs earlier.

The fields run under bc72548b7 reported 310 tests per arm and
Wasm with 39 targeted changes rejected. Worker passed 41, library
passed 89 with four ignored, and other engine suites passed 159 with
two ignored. The group exited 1 after the stock and adapted contract
failed with E0063. These group counts describe the earlier build.

The 43c1538ec engine check exited 1 at the final mutation guard on
`RuntimeError: compiler pin changed during check from 91ed8193ec878057442a32463ff2c33e4a7b57be to 335a4d4504eec71fe52b2eec6c4cfcbad0c7b039`.
It supplies no complete mutation count. The new whole check started
at 55533a27d6 and the engine check at c391f1fedd. The merge at
b6a8643bd7 changed no core-engine sources. Two older base files
remain in group directories. See LEAD-NOTES.md.

The joined run at 6cb195ec9 exited 1 at the final pin check
with the same 91ed8193 to 335a4d45 change. Its results cannot be
used as single-compiler evidence.

## Stacking workspace after 46dfc41a66

The first approach failed with LSR0107 on Arena[u32].as_mut_slice.
See BLOCKERS.md. The new path uses the mutable child loan instead.
The first combined tree test passed 77 native cases but the Wasm
build failed with `Lean cutpoint check failed` in ce_test_tree
(1,175 of 1,541 sites certified). I split the replay comparisons
into ce_test_slots and ce_test_ranks, keeping all assertions.

The revised probe passed all 77 tests on each native arm and Wasm,
rejecting all five new targeted changes. The paint archive and
Wasm build each have 693 approvals and 428 residual checks at
335a4d45. See oracle/stack-owned.json. The earlier full run is
testing the group checks. A separate join covers ce_stack_export.

## Disk exhaustion on the earlier join at 46dfc41a66

The 335a4d45 run before the stacking change exited 1 at the
ce_absent_read mutation (46 of 54). The compiler reported
`fatal error: error in backend: IO failure on output stream: No space left on device`.
This is a failed check. The mutation does not count as rejected.
I compressed binaries from completed scratch runs and queued a
Cargo cleanup restricted to this lane's exact-core-engine development
artifacts after the current group releases its lock. The new
de92c86e5a join includes ce_absent_read and the five new mutations.

Cargo removed 7.2 GiB of development outputs while holding the group
lock. Rerunning the exact mutation failed four value tests on all
three arms, leaving 72 of 76 passing. The original run remains failed.
The older bc72548b7 full check exited 1 before viewport after the pin
guard reported the same change to 335a4d45. It supplies no aggregate
pass. The new de92c86e5a graph built on both targets with 10,801
approvals and 6,793 residual checks each.

## Record loans at 335a4d45

All 68 imported rows and 323 fields passed on each native arm and
Wasm. The provider appends the value into the caller's typed K arena
through a sibling edit parameter. Both targets approved all 74 sites.
The result is in oracle/record-loans.json. This expands the import
probe after de92c86e5a and leaves the production graph unchanged.

## Saved-value audit on 335a4d45

The 40-change sample on engine/image.lsrk rejected 39 with no
timeouts. It exited 1 on line 89 for
`plan_value_tag(v)==255` changed to `false`. This is an equivalent
change, now recorded in mutation-survivors.tsv. The plan importer
returns tag 255 on refusal. The writer treats this as a scalar
and rejects it before any byte write. Both paths return CD_NONE.
Keep the early return so that refused imports never enter the writer.
The direct audit first needed oracle/env.sh for RUST_TREE.
Rechecking the unchanged sample with the documented equivalence
exited zero. See oracle/audit-image-335a4d45.json.

## Stacking audit on 335a4d45

The first sample at 9722bc5bac exited 1 with 37 of 40 changes
rejected and no timeouts. At line 81 widening the comparison
merely assigns width to itself. At line 159 skipping the missing
parent refusal can install a bogus input when the candidate has
space. At line 174 treating every other op as a copy incorrectly
charges unchanged operations. The two new tests exercise the
missing parent with room for an insertion, and all four operation
codes from zero to three. The equality case is in the equivalence
table.

At ec7fb632ae npm run check exited zero with 22 of 22 tests,
issue format checks and 2,169 references in 328 LLP documents
across 49,093 files. There were no unchecked references or errors.

The repeat at 9bf2fec0da rejected both missing behaviors. It
exited zero with 39 of 40 sampled changes rejected, one documented
tie assignment and no timeouts. See oracle/audit-stacking-335a4d45.json.

The 335a4d45 full run at 55533a27d6 repeated state and windows.
State passed 321 tests per arm and Wasm and rejected 28 targeted
changes. Windows passed 144 per arm and Wasm, rejected 38 targeted
changes and 282 of 286 sampled changes with four equivalents.
Each passed 41 worker tests and 248 selected engine tests with
six ignored. The stock and adapted contract failed with E0063
in both groups. The separate state diagnostic passed 78 cases.

The separate replay of the expanded stacking suite passed 79 on
each native arm and Wasm and rejected all 59 targeted changes.
The focused probes read committed oracle/stack.jsonl. Their shared
replay helper had unconditionally included the Cargo harvest in the
command list. I moved that entry to the full test path that actually
runs the harvest and corrected oracle/stack-owned.json to identify
the input. The integrated checks regenerate and compare the vectors.

## Engine result at c391f1fedd on 335a4d45

The complete engine check exited zero. All four initial-value and
61 lifecycle tests passed per native arm and Wasm, rejecting four
and 228 targeted changes respectively. The initial-value builds each
had 145 approvals and 51 residual checks. Lifecycle had 1,039 and
629. The image comparison matched 101,961 accepted and 898,408
refused inputs with 101,982 encodings and one million additional
typed values. The engine sources are unchanged. See engine/evidence.json.

Fields passed 310 per arm and Wasm, rejecting 39 targeted changes,
plus 41 worker, 89 library with four ignored, and 159 other engine
tests with two ignored. The stock and adapted contract failed with
E0063. The group exited 1. The native inventory now passes in the
full check and the suite proceeded to its sample.

## Joined result at 457d0cb715

The joined run with the two extra stacking tests and 68 imported
arena checks completed on 335a4d45. It passed 262 tests on each
native arm and Wasm, rejected 148 targeted changes, and matched
551 engine observations. The joined production K still matches
the assembled source byte for byte. Worker passed 41. The engine
library passed 90 with four ignored. E0063 blocked the stock and
adapted contract. The diagnostic passed 327 with six ignored.
The join exited 1. See evidence.json.

The individual native check now completes after the staging fix.
It passed 33 spec and 147 native tests per arm and Wasm, 44 combined
and 13 effects tests on the three native arms, and 58 of 60 sampled
changes with two documented equivalents. Worker passed 41, library
passed 82 and native views passed 14. The stock native oracle
passed 12 and failed three at mirror.rs:176:35. The adapted
diagnostic passed 279, failed three and ignored two. The contract
also hit E0063. The group exited 1. See BLOCKERS.md.

## Snapshot and viewport on 335a4d45

Snapshot passed 169 tests per native arm and Wasm, rejected 38
targeted changes, and passed seven exact-style tests, 94 engine
library tests with four ignored and 160 other tests with two ignored.
The integrated check exited 1 after the stock and adapted contract
failed with E0063.

Viewport passed 144 tests per arm and Wasm and rejected 16 changes.
It passed 79 layout tests, 41 worker tests and 248 other engine
tests with six ignored. The stock and adapted contract failed
with E0063. The viewport script exits zero for its verified rung 2
and reports passed=false for the entire check.

The aggregate at 55533a27d6 recorded viewport as passed based
only on the exit status. The corrected group_result now requires
fresh readable evidence with rung results and honors an explicit
failure from the group or a rung. Rechecking the six captured
reports retained the original JSON and exit codes, changed only
the viewport verdict and yielded six blocked groups. Eight synthetic
controls covered missing and invalid evidence, process errors, true
success and explicit failure. This reporting change does not alter
the production build or the overall failure.

## Shared interfaces, Update 6

SEAMS.tsv lists 80 Rust-held interfaces across seven partial rows. It
counts a waiting file once per interface using the owning ledger. The
group counts for the two snapshot files omit their final newlines.
The two largest engine rows hold 1,928 lines together. Do not add row
counts across interfaces. The owning crates and their outstanding K
operations are in NEEDS.md.

The joined engine now posts and releases CeQueuedInput records through
shared/posted.lsrk. The Rust payload slots retain only Event, Arrival and
the armed deadline with its reading. Storage loans remain live between
FFI calls. Inside K the arena implementation uses the same slot order.
The K cursor controls all requests. The standalone state worker keeps
its two-word grant interface for its own comparison. No row promotion
follows from replacing the queue alone.

The first sweep caught 34 of 40 mutations. Six weakened cursor contracts
survived. I isolated slot calculations from the public checks and added
malformed cursor calls in Rust and Wasm. The next sweep rejected 40 of
40, with no timeouts. Five Rust adapter omissions also failed in a
1,088-transfer control with real Event, Arrival and stamp objects. The
first joined Wasm build rejected public arena parameters after flattening.
The assembler now keeps borrowed-arena functions internal to the combined
module. The sibling modules retain their published signatures.

The native integration run with the typed queue matched 551 engine
observations and passed 41 worker tests and 90 library tests, with four
ignored. The stock and adapted contract targets still fail with E0063
in core-link/tests/fixtures/body.expr because Links.clipboard is missing.

`./check.sh seams` passed on 335a4d4504 for 131 joined inputs. Both
targets had 10,820 Lean-approved and 6,805 residual sites. All 68 layout
checks, the state carrier test and three sibling queue tests passed.
Both joined targets replayed 99 queue cases. The narrower check writes
shared/evidence.json without replacing the full check's evidence.

### CoreEngine

Published CeEngine construction, lifecycle lookup, session publication and
detachment in shared/shell.lsrk. The adapter uses a one-entry table per
external singleton. Retiring changes the K shell before scheduling the
release callback. Three new tests passed on native, ASan/UBSan, Pilot
and Wasm. A first Wasm probe failed because memory growth detached the
Node view. Refreshing the view after each call fixed the runner.
The first shell sweep left the arena allocation failure result and a
handle boundary untested. ce_shell_add now returns the arena result
directly and the tests detach handle one. All 34 final mutations failed.

The 132-input joined check passed on both targets with 10,820 approved
and 6,810 residual sites each. The 128 retirement traces matched and
four skipped K transitions were rejected. The independent regenerated
fixture diagnostic from the queue run passed 327 tests with six ignored.
It does not change the stock contract failure. Neither partial engine row
has full K ownership of its dependent session and publisher.

### TurnLog.turns

Published CeTurnStore and its handle arena in shared/journal_store.lsrk.
The API still owes a borrow of retained Turn payloads. The 133-input
combined check passed on an isolated copy with identical K inputs and
test drivers. Native64 and wasm32 each had 10,825 approved and 6,822
residual sites. Both new sibling tests passed on all arms. The joined
native suffix agreed with 4,752 Rust slice cases. The first mutation
sweep caught 35 of 40. Reusing the arena length after growth and testing
an exactly full prefix closed three gaps. Of the final 40, 38 were
refused and two equality cases return the same span on either path.
See mutation-survivors.tsv. No row promoted.

### ClockState.clock

Published the typed reader, request and completion path. An actual host
clock remains a host operation. The reader calls the state group's K
read policy directly. The joined adapter holds the request and its
serial in CeClockReader. All three native arms and Wasm passed the three
new tests. The clock driver checked 950 completions against the pinned
clamp. The initial mutation pass left six survivors, including a real
zero-epoch case. Adding a stale completion at epoch zero gave 35
refusals and five equivalent changes in the final 40. Explanations are
in mutation-survivors.tsv. The combined check passed with 134 inputs
and 10,840 approved and 6,824 residual sites on each target.

With the shell and reader installed, the real engine trace still matched
551 observations. The worker passed 41 tests and the library passed
90 with four ignored. E0063 still blocks the unmodified contract test.

### CoreLifecycle

The hooks in shared/hooks.lsrk borrow the selected engine and its
posted queue, wake reference and turn span. The drawing target receives
a commit only on an accepted resize. The joined adapter selects core
and drawing targets separately and uses ce_turn_suffix for the live
turn loan. Three additional tests passed on all arms and Wasm, with
10,843 approved and 6,826 residual sites on both targets in the
135-input check. The initial mutation pass caught 34 of 40. Probes for
a full ring, head 15, short storage and malformed cursors now reject
all 40. The actual engine API and publisher remain external.

### Snapshot lexical frames

Published one K arena for frame chains and another for slot, code and
argument-value bindings. These four interfaces overlap on builder.rs
and mod.rs (1,841 group-ledger lines). The registered snapshot lane
has exact import and migration instructions in LEAD-NOTES.md. No
snapshot group source or coverage has been changed. The evaluator,
theme conversion and tree operations still need their owners.

The isolated 136-input check with identical joined K and shared tests
passed with 11,043 approved and 6,680 residual sites on each target.
Four frame tests passed on all native arms and Wasm. They include
the existing snapshot scope reader over exported K tables. The first
sweep caught 39 of 40. A misplaced argument on a noncomponent frame
now tests the named predicate. The final sweep caught all 40.

### Snapshot view tables

The six view, token, tuple, collection, region and journal interfaces
in shared/views.lsrk serve the same two rows (1,841 group lines). The
first sweep rejected 38 changes. A test of an invalid root now detects
a dropped insertion refusal. The final sweep rejected 39 of 40. The
remaining ordering comparison is equivalent for distinct operands.
The combined native and Wasm builds on the pre-merge inputs had 11,079
approved and 6,691 residual sites each. The 549c1a092f merge changed
group sources during the run, so retain that evidence in scratch.
A new joined check includes the merged implementations. Every base
copy is byte-identical to a file in 007. The seven partial rows remain.
Three view tests passed on all arms and Wasm. The scratch evidence says
passed. The outer command exited 1 with “Source changed during check”
and correctly declined to replace the evidence for the current tree.

### Snapshot construction

The builder, slot links, operation journal and snapshot with its two
lookup directions are published in shared/projection_store.lsrk.
The pre-merge 138-input check passed with 11,084 approved and 6,692
residual sites on both targets and three new tests on all arms and
Wasm. The first sweep rejected 39 of 40. Reading the last slot now
catches the stricter upper bound and the rerun rejected all 40.
The shared operation table holds handles to the style owner's objects.
These two rows overlap the 1,841 lines above. No coverage promotion.

### Snapshot evaluation

After merging 549c1a092f the 139-input graph passed on both targets
with 11,252 approved and 6,848 residual sites each. The new evaluation
scope, resource table and speculative lookup dispatcher passed four
tests on all arms and Wasm and rejected all 40 mutations. This includes
tracked and foreign calls, isolation of nested reads, all three stages
of a failed find and propagation of ordinary errors. The evidence covers
the current view and builder implementations as well. These interfaces
free the K storage and call selection for the same two snapshot rows.
The evaluator still supplies steps, values, traps and actual execution.

PostedOrder in lib.rs uses the existing K ring. The renewed check
compared all four order variants across 1,088 transfers. It rejected
all five adapter omissions. This is the same 1,374-line engine row.

### Kept resource conditions

The new table in shared/conditional.lsrk retains a full u64 ticket,
resource index and all 32 key bytes through reissue or cancellation.
The original sweep rejected 38 of 40. An isolated invalid constructor
and a refused write to a detached store now reject all 40. A detached
image cannot publish a conditional request. The lane still needs the
kept-image and session owners to integrate the table. The affected
lib.rs row holds 1,374 lines.
The 140-input check passed with 11,264 approved and 6,860 residual
sites on each target. All 29 sibling tests passed on three arms and
Wasm, including reissue, full-width keys, removal and capacity reuse.

### Publication, submit and product selection

shared/services.lsrk keeps the publication and receiver descriptors
with the selected engine. It calls the state group's constructor,
remembers the first composition text, looks up refused revisions and
chooses row matching and DataPath operations. The 1,374-line engine
row still requires live scene, session and authority payloads.
The first sweep rejected 39 of 40. Restricting the Wasm instance to
four pages forced a real failed allocation. The added probe checks
the returned status, count and every retained entry. It caught the
missed false success. The second sweep rejected all 40.
The 141-input check passed with 11,279 approved and 6,877 residual
sites on each target. All 32 tests passed on three arms and Wasm.

### Snapshot derive caches and resource tails

The cache module uses the group's selectors unchanged on K arenas.
It separates plan constants, per-snapshot roots and per-call extra
steps, and preserves the five optional tail values by resource. These
are two overlapping entries for the 1,353-line snapshot row.
The initial sweep rejected 36 of 40. Unequal table sizes now catch
the two bounds errors. The last two edits are equivalent under the
selector's tail contract. See mutation-survivors.tsv.
The 142-input check passed on each target with 11,299 approved and
6,881 residual sites. All 35 tests passed on three arms and Wasm.

### Lifecycle dispatch

The default and registered publishers, dialogs, drive cursor, reply
selection and session-entry references are published in dispatch.lsrk.
The cursor reuses engine/clock.lsrk. The three tests exercise selected
and plain drives, both kinds of acknowledgement, refused replies and
an ordered journal beyond u32. All 40 mutations were rejected. The
554 lines in lifecycle.rs still depend on the borrowed API session
and turn types in NEEDS.md. This work does not remove Rust ownership
of the publisher implementation or session payloads.

The earlier joined run on the hooks candidate finished while these
changes were in progress. Both targets built with 10,844 approved and
6,827 residual sites. Seven lead suites passed 262 tests per target.
The native engine matched 551 observations, the worker passed 41
tests and the library passed 89 original cases and one adapter probe with four ignored. The
joined command exited 1. Both stock and adapted contract builds
exited 101 on E0063, missing clipboard in core-link/tests/fixtures/body.expr.
The separate scratch diagnostic passed 327 with six ignored after
regenerating only that external fixture. These are pre-merge results.
The new dispatch check passed with 143 inputs, 11,304 approved and
6,881 residual sites on each target and 38 tests on every arm and Wasm.

### Paint rows and counters

The typed maps, vector payloads and shared counters in paint_store.lsrk
serve border.rs (441 lines) and stacking.rs (240 lines). The packed
reader and scene APIs are still external. The first sweep rejected 36
of 40. An immediate lookup before a later replacement detects a lost
key. Exact-length source and counter tests cover clone and export.
A restricted Wasm instance forces a failed clone and checks that no
write is charged or published. The final sweep rejected all 40.
The 144-input check passed with 11,343 approved and 6,903 residual
sites on each target. All 41 tests passed on three arms and Wasm.

### Catalogue and file operations

The build adapter uses CeSourceJob and CeBuildBuffers to issue each
host operation, check its completion and choose the exact output length.
The host supplies environment and filesystem results and backing storage.
The shared K byte arena can hold a visitor within one call. The u32
reference stack and cross-call buffers still require loans. The row
holds 55 lines and remains partial.

A mutant deleting the allocation also deleted the original loop's only
progress. That run was terminated, with exit 143. The replacement uses
a counted range and a Wasm allocation-refusal probe. The next sweep
rejected 37 changes. An exact-size output loan catches the stricter
destination bound. The final sweep rejected 38 with two equivalent
empty ranges. No timed-out run is counted as a rejection.
The final 145-input production graph passed on both targets with
11,344 approved and 6,905 residual sites. All 44 tests passed on every
arm and Wasm. Each of three substitutions in the build adapter changed
the observable result. The ordinary adapter wrote the expected 7,683
bytes. The dedicated sides check passed 69 tests on the same targets,
all eight catalogue flag combinations, four host failures and 1,000,000
generated catalogues (585,410 accepted and 414,590 rejected). Its
standalone graph had 655 approved and 383 residual sites per target.
See shared/build-evidence.json and shared/evidence.json. The latter is
from ./check.sh seams and covers all fifteen published modules.
### Final joined library at 549c1a092f

[The native integration result](shared/integration-evidence.json) and
[the two-target build](shared/evidence.json) have the same production
source hash. The fresh library matched 551 engine observations and
passed all 41 worker tests. The original library roster had 89 passes
and four ignored. Two additional adapter probes passed. Both contract
builds failed at core-link/tests/fixtures/body.expr with E0063 for
the missing clipboard field. After regenerating that external fixture
in scratch only, Cargo reported 328 passes and six ignored, including
the probes. The regenerated run is diagnostic only. The original
rung 3 check remains failed.

The individual group suites were not rerun by the shared command.
The earlier joined run, the current 69-test build-script comparison
and the current integration results have separate scopes. The
committed top-level evidence.json still describes its earlier run.
Use ./check.sh for the full group rerun, ./check.sh joined for the
integrated suite and ./check.sh seams for the production graph and
shared tests. The standalone audit and repository checks passed.

## Coordinator merge e8e8008207

The merge brought data, routes, input, projection, publish and drawing.
The first full run stopped on the newly nested drawing vendor path.
After fixing snapshot recognition and retaining the census kind for
input's nested test, the 189-input joined build passed for 3214567e.
Lean reported 12,880 approved and 8,027 residual checks per target.
All 70 layouts, 335 fields and borrowed arenas passed. The full command
continues in the joined2330 snapshot. Its group logs belong to that
snapshot, before the four new publisher, command, drawing and host
modules and the projection and visit modules.

A separate run of the joined native archive using all fourteen landed
group bridges passed 551 engine trace comparisons and 41 worker tests.
The first adapter build failed because the scene drop reader needed
base text helpers. After adding them, the next compile reported seven
errors in symbol replacement, bucket and queue access, conditional
compilation and the retained stacking read. The lead bridge now builds
the private reader with its base provider, remaps whole module names,
zips bucket keys with their values, moves messages into the data owner
and takes a borrowed stacking read. Native-only layout reads stay behind
their cfg. LEAD-NOTES.md records the group-facing changes.

The merged ledgers claim 19 complete, 22 partial and 20 replayed at
rung 2, two partial at rung 1 and 53 untouched. Rung 0 covers 26,007
census lines, rung 1 covers 1,325 and rung 2 covers 34,068. Rungs 3
and 4 have zero. The 24 partial rows account for 18,121 group-ledger
lines. See SEAMS.tsv and NEEDS.md. Published means available for use.
No partial row advanced on a declaration or scratch compile alone.

## Geometry in progress after e8e8008207

An unchanged coordinator tip at 00:05 UTC still had the same production
inputs. The repeated shared check including the additional drawer refusal
test passed. On that 195-input graph the newer facts update bridge also
matched the 551-row trace and all 41 worker tests. It passed 89 original
library tests and both probes, with four ignored. E0063 remains the
sole compiler error in the original contract build.

The geometry observer initially hit E0277 because the fully qualified
EnvViewport call requires its explicit receiver to implement Engine.
The added inherent forwarder reaches the same resize operation. The
first successful 68-case portable capture then stopped at its roster
assertion. Six tests use only dependencies. They are listed by name
and dependency in geometry/oracle/collect.py. The independent stock
target passed 79 portable tests and 83 with the native flags. Eleven
in each run belong to viewport. The assigned tests produced 430 and
445 observations respectively. The 1,750 sample comparisons cover
20 distinct input and result tuples. Repetition checks the operation
history against a fresh adapted capture. None of these counts by
themselves establish coverage of the six dependency-only cases.

Both adapted configurations ran every test from their original target.
All 430 portable and 445 native observations matched byte for byte.
The 28 sample tests passed on every arm and Wasm. Changing the width
to the height failed all 28. Only captions and local_regions have
all cases represented in that run. Their 481 census lines now have
rung 2 evidence in geometry/evidence.json.

The joined 195-input integration evidence now has the same production
hash as shared/evidence.json. Its separate regenerated-fixture run
finished with 328 passes and six ignored. The stock failure is unchanged.
