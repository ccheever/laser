# Profiles audit response

The independent review confirmed the four source rows and three replayed
test rows at rung 2. It found a checkout failure and two missing test
inputs. The production functions returned the Rust answers on the audited
inputs. No implementation change was needed for those findings.

## F1. The snapshot check stopped before the build

The previous assertion rejected the matching bytes in snapshot 007 because
the recorded snapshot was 006. I reproduced that failure on fields.lsrk
and copied fields, text and number from 007. All three were identical.
The check now prints the matches for every file. It requires byte equality
with both the recorded source and the newest published snapshot. The
evidence reports the newest matching version. A scratch check accepted
identical files in a simulated later snapshot and rejected a changed text
file in that snapshot.

I compared the other vendored K files with the integration checkout.
The projection writer used by the wakelock replay had changed. I copied
its current layouts, quote and tests_json modules, the debug modules and
Unicode table they need, and the corresponding Rust store packer.
The first compile exposed missing debug number helpers. The join now
selects their declarations from the four matching core_eval files. The
writer test compares the complete JSON and changes the operation name to
check that the comparison fails.

The launcher takes its trees and tools from the environment. The K join
reads only committed K. The harness checks the compiler's version 2 test
report for the requested file, completion, individual test statuses and
exit code. A rejected or invalidated entry cannot serve as a targeted
fault witness.

## F2. Mutation m4 removed underscore from media subtypes

The new file input cases use an empty manifest, so no declared handler
can mask a missing media character. Rust accepts `image/x_y`, `video/a_b`,
a single underscore, a punctuation sequence and a two-token list. The
neighboring bytes 94 and 96 are rejected. A mixed list reports just the
bad token. The eight cases are rows 2 through 9 of oracle/vectors2.tsv.
The `picker_media_underscore` fault drops the byte 95 alternative.

## F3. Mutation m5 disabled watch diagnostic deduplication

The mutation is distinguishable at the typed file boundary. The harvester
parses two equal remote images and then two equal invalid class uses.
For each pair the pinned Rust check emits two errors at distinct spans.
Cloning the first node into the second slot preserves its span. Rust now
emits only one error. The four cases are rows 20 through 23 of
oracle/vectors4.tsv. They compare the ordered spans, IDs and full messages.
The `watch_simple_duplicates` fault disables uniqueness only inside
`cli_watch_simple`.

## Other audit checks

For m8, the share action cases now cover a root path with and without a
query or fragment, against a root route, a nonmatching route and no
routes. Retrying the empty prefix after a root miss yields the same miss.
The reasoning is in mutation-survivors.tsv.

The probe build also checks the reviewer's observation that returning the
correct Rust answer could conceal an adapter bypass. It records a separate
visit for each corresponding K binding. The control must match the expected
observation and enter that binding. An early return must change the
observation. Substituting the original Rust entry must reproduce the
observation and fail the visit check. This instrumentation is confined to
the probe build.

## Verification on 3214567e

Both release builds approved 992 of 1,494 sites under Lean. Building
from a directory containing only the committed K inputs, join script
and join order, with Rust tree variables unset, produced an identical
static archive. The three execution modes passed all 431 profile tests.
Wasm matched 399 Rust vectors and 582 schema rows. The separate fixture
checks passed 28 control apps, 13 wake cases and the JSON comparison.

All 47 targeted mutations changed an observation. The m4 mutation
failed six comparisons, including `test_cli_picker_media_underscore_2_1`.
The m5 mutation failed both shared-span cases, including
`test_cli_watch_simple_duplicates_4_20`. Replaying the isolated share
suite with and without m8 passed all 50 tests in each version. All
eleven adapter controls passed and both sets of eleven bypasses were
refused. The probe link initially needed a crate-qualified counter
inside the binding module. The complete comparison passed after that
correction.

The picker and compile_watch sweeps each refused 40 of 40 edits. The
watch and share sweeps each refused 39 of 40. The two survivors were
the previously documented empty state suffix and latched capacity
error. The other four files retained their sweeps from 335a4d45 after
comparing exact staged inputs. Together the sweeps refused 290 of 297
mutations. The seven equivalent edits and the separately sampled m8
are documented in mutation-survivors.tsv.

## Integration boundary

Both stock and adapter Cargo suites exited 101 with 2,275 passed,
116 failed and four ignored in contract. The same 27 assigned tests
and 19 exact-agent-mcp tests passed in both runs. The test-name hashes
agree. Of the failures, 115 were common, including format-7 refusals.
Only stock exceeded the megabyte refusal deadline. Only the adapter
failed the 4.6 growth ratio limit, measuring 7.3. Three isolated
repeats on each build passed twice and failed once. The original
adapter failure remains in the comparison. The report exits 1 for
stock, adapter and contract_comparison. No rung 3 claim.

See research.md for the timing samples and repeat method. The full
check ran in stages to overlap stock testing with the K checks.
Evidence retains the original failure output for each suite.
