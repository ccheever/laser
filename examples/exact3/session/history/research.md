# History port study

[observed] The between-turn reader can share SesBetween and SesResult
from the defining module on both targets. The enum's Rust payloads
remain with the resident. The accessor lends a single row. Record reads lend a full table.
A resize may carry an arrival without being an edit. A presentation
reset never contributes an op to checkpoint hashing.

## Workload chosen before measurement

Use one million Between::call presence queries over four prebuilt rows,
three positive and one negative. Alternate optimized Rust and optimized
K with generated Rust bindings, discard the first pair, retain nine.
Compare checksums before reporting elapsed nanoseconds, array footprints
and process high-water RSS. No allocation during the inner query.
This excludes converting the Rust enum, constructing payloads and
digesting the returned op. These numbers cannot establish replacement
parity. Rerun with `./check.sh bench`.

[observed] The first nine measured pairs (commit 1df56a2e4f) had median
763375 ns in Rust and 988375 ns through K. Both medians for peak
RSS were 2097152 bytes. The four Rust enum rows occupied 1056 bytes
plus backing storage and the four K descriptors 128 bytes excluding
the loan. The K interface costs a call per row and the measurement
does not price projecting or keeping the operations alive.

## Engine, scene and record boundary

The layout reader imports base_validate from snapshot 007. Scene owns
window coordinates, coverage and text baselines. K promotes each f32
before addition. A failed read keeps the prior scratch prefix private.
The delivery reader imports model_delivered unchanged from model.
Its refusal filter excludes AppRefused even though record treats it
as a refused commit. The borrowed engine and capability stay in Rust.

For subject parsing K imports base_integer and base_find. Reader cursors
use u32 and tickets use u64, including zero and both width maxima.
An empty between-turn loan has an explicit count because a row slice
does not support take. A reset can preserve a checkpoint while advancing
the resident cursor. The oracle distinguishes the earliest matching
writer position from the position a later lookup sees.

## Differential surface and limitations

[observed] The control reader generated 265 JSON lines. There are 12
between-turn rows, 26 layout measurements and a failed Find, 22
delivered verdicts, six reply attempts, 22 commits, 20 input/handler
pairs, 20 checkpoint ranges, 26 subjects, 12 request histories and
22 write histories, plus 76 exact text observations. Eighteen private
tests check malformed text, short
loans, absent state, refusal actions, precision and boundary precedence.
They also check callback state, short diagnostic loans, restore
positions, layout commands and page transitions. The Rust overlay is absent
from these K builds.

The harness appends a private test module to a scratch copy for access
to the real private methods and restores it before the stock suite.
It uses inputs from the scroll and reader fixtures, constructs journal
histories, and records the reference answers. The between-turn generator
starts at 7123 and the write generator at 37. A declared slot with no
writes differs from an unknown slot. Within a record, the earliest
matching write wins even if a later write has an old value. Group by
record rank, since several records can share a turn. The adapter builds
a UTF-8 byte pool and projects the selected ranks back into Cited and
Written. The result order and launch value come from K.

The frozen set samples private decisions. The full CLI walks, worker
threads, dialog effects and nested engine answers are not all reducible
to these rows. Rust controls the end-to-end runs. In particular the
record_cli walk stops at its first mismatch. The isolated case reruns
give each test a fresh directory inherited by its workers and CLI.
Only successful generated calls create a binding directory. Aggregate
hits alone cannot establish which test actually called K. The probes
disable a generated call before entering K, require a marker from that
branch and require a formerly passing test to fail. A separate module
in a subsequent build reaches calls with no usable libtest thread name.
Those probes do not add to the unmodified test totals.

## Generated comparisons

The seeded generator uses seed 13755541532827519489. Its one million
iterations exercise fourteen checks per iteration. These are shared
inputs, including 70,300 invalid UTF-8 samples. Invalid strings enter
byte readers directly. A legal fallback string drives APIs requiring
Rust str. The generator includes all single-byte tags, long numeric
subjects, arbitrary ticket and generation values, control characters
and quote escapes. It checks both errors and values. The report prints
counts and stores the seed under rung2.generated.

* The unchanged private parsing expressions, request walk, state and
  shown-node methods are extracted from the Rust pin. Additional
  comparisons cover individual writes, restored ticket origins and
  quoted text. The formatter compares a million f64 bit patterns with
  Rust Display, including signed zero, subnormals, infinities and NaNs.
* The original layout method and the actual linked adapter share a
  deterministic scene fixture. The test compares Find and absorb order,
  scene reads, empty and multi-rank batches, refusal text and values.
  Each coordinate and baseline offset receives the special f32 inputs.
  The direct measurement arm compared 2,086 NaNs by class and every
  other result by bits.
* The original replies.rs and the shipped reply adapter run with the
  same controllable engine, including multi-page turn loans. Tests
  compare offer, outstanding work, absorption, delivery verdict, first
  refusal and test-door results. The real between.rs and the adapter
  run against the same generated calls, edits, arrivals and resets.
* The two record readers run with the same synthetic checkpoint lookup
  and turn projector. They compare whole ordered records on truncated
  and extra engine turns, edit boundaries and logical journal offsets
  above 2^32. Another trace compares the state and request methods
  across compact and paged byte and row loans. The wrong-answer
  controls flip the returned report flag and zero the record count
  without skipping either call. Both comparisons failed at trace zero.
* Private Rust methods still need an actual resident to supply an
  engine and nested journal values. The generated checks cover the
  projected reader contracts. The unfiltered Cargo suites below are
  the independent live-engine comparison.

The binding list in oracle/bindings.tsv is an independent expectation
for each method. Deleting a call changes the manifest comparison.
The second control builds selectors for the 18 original methods with
direct calls. One selected body at a time returns the stock answer
instead. The same Rust test must pass on both invocations and must
lose a required binding on the stock arm. The two new adapter helpers
capture and message have no same-name stock methods. Their generated
bindings participate in the skipped-call checks.

## Mutation study

The directed seeds live in oracle/seeds.tsv. Run kmutate on each K
implementation from the group directory, with SES_TYPES pointing to
the published types.lsrk. Use the same sourced lane environment in the
mutant shell. The first between-turn run used replay and the others
used sweep, with the default sample of 40 or the available sites when
fewer. See oracle/*.tsv for the individual changes. Generated bindings
and byte-identical providers are outside the sample.

[observed] Two initial why mutations survived. Unsigned parsing rejects
`node -0`, which a signed parser accepts. A replacement called `lis`
must not supersede `list`. The added reference inputs reject both.
The first write mutator run exposed a blind spot in the fixed group
size of three. A launch followed by a write in a two-entry first
group checks both the lower bound and decrement. Changing the
decrement to zero removes progress in a loop over equal ranks.
Keep that timeout separate from assertion failures.

The [sweep index](oracle/sweeps.tsv) retains the eleven earlier results
at their own revisions and the new pages sample. All used
3214567e. The snapshot digest starts with the full compiler revision.
For each K file, sources.order, renderer, Wasm runner and frozen vector
file present at that revision, append NUL, the relative name, NUL and
the binary SHA-256 digest in sorted path order. The imported types
file is named types.lsrk. This identifies the committed snapshots for
the samples. The full check reruns every directed fault.
I rebuilt the fingerprints in a full development clone. The replay
also verifies the committed input hashes from a source export without
a Git directory. A one-character change to pages.lsrk in that export
failed the input check and named the changed file.

[observed] The first page sample let a one-row output and zero-row
release page pass through weakened preconditions. The Wasm driver
checks both for status 4. K tests the valid minimums of two and one.
The second sample caught both weakened preconditions. To reproduce,
set SES_TYPES as above and run the following in the group directory.

```
kmutate pages.lsrk --root . --max 40 --jobs 2 --timeout 30 \
  --fast './check.sh sweep pages' --run './check.sh sweep' --out pages.tsv
```

The fast stage runs the window, release and settlement cases in Wasm.
The full replay runs for a change that gets past that stage. A stalled
binary search with equal lower and upper bounds timed out twice.


The first formatter sweep missed a short prefix write. The added
four-byte destination checks the untouched first byte. The first
admission sweep missed a changed initial verdict. Its initial state
is now checked before the callback. New samples had 193 refusals,
one timeout and two surviving changes out of 196. The timeout kept
a binary search running when its interval became empty. Both survivors
remove shortcuts from restore.lsrk. The general search handles empty
and singleton omitted sets. See oracle/mutation-survivors.tsv.

## Performance scope

[observed] A second bench run after adding the write reader is in
the earlier commit 66e9b6a749. The median of nine samples was 980750 ns for Rust and
1716250 ns for K. Both peak RSS medians were 2097152 bytes. All
checksums were 750000. Variation on the shared machine was large.
The descriptor footprint is unchanged. Neither run includes payload
storage, actor dispatch, the complete state read or the CLI.

[observed] The latest nine pairs on 3214567e are in bench.json.
The one-million-call median was 822,417 ns in Rust and
1,302,125 ns through K. Peak RSS medians in the same order were
2,080,768 and 2,080,768 bytes. Every sample
returned 750,000. The prebuilt inputs exclude row construction,
as in the first trial.

## Joining the providers

The earlier eight-group check at 24c438f076 includes checks, archive, sources,
waits, carriers, jobs, editing and history. The 279 portable cases plus
an archive hit/miss and mounted caller check passed on all four arms.
Lean approved 3,624 sites with 2,341 residual checks per joined target.
On the new history entry both targets have 241 approved sites and 77
residual checks. The direct archive, sources and history check passed
285 cases on each arm with 1,122 approvals and 688 residual sites per
target. The full parent group list at 31a620780c stops in checks
before compiling history. The syntax provider test_steps.lsrk fails
the sibling byte comparison in checks/oracle/stage.py.
The archive's RAM hit carries the row index, which can differ from the
payload. My first assertion expected payload 9, while the correct
result is row 1. The corrected probe checks the public RAM lookup.

The Wasm build rejected the lead's stack override when modules lent
arena storage. Without that override a 135,968-byte local frame exceeded
the 65,536-byte limit. The same K function now runs with a fixed array
in native and Pilot, and a Wasm linear-memory loan supplied by Node.
The Wasm slice argument is a pointer to a two-word descriptor. Passing
the two words as individual arguments produced a false predicate.
The runtime validates both return status and value.

## Scroll observations

The separate observer places unchanged libtest executables alongside
a forwarding CLI in a private scratch profile. Each action returns
the original output. The observer also asks the same running session
for its entire record after a successful scroll, press, type, answer,
clock step or reopen. The walk may use a seeded proxy. Its original
assertions still run. The two profile directories have different
process IDs. Since directories::id hashes the app's canonical path,
the comparison numbers the eight-hex-digit session IDs in order of
appearance in each walk. All command arguments, checkpoint strings,
record text and nested turns participate. A failed read or an absent
ses_record hit fails the observation. The default run also executes
both suites without these extra reads.

## Final checks

[observed] The full command exited zero with parity true and
rung3.ok false. The saved audit passed in an exported tree and exited
one after I changed one failure name in a scratch copy. Both exact-session
targets gave 432 passes, 11 failures and 76 ignored cases. The nested
filtered children (one pass and one failure) are counted separately.
The dependent exact-session-host-engine passed all 14 tests in both
runs. The linked dependent reached 16 distinct bindings. The unmodified
session binary and CLI together hit 26 bindings. Twenty bypass
checks use passing libtest cases and nine use the private probe. All 29
failed when their selected call was suppressed. All 18 stock body
substitutions lost the required call while their Rust tests passed. These controls establish which calls
the bodies make. Separate changed-answer controls exercise their results.

The stock and linked abort and reader cases passed. All six clock
and six geometry cases passed. Two clock and all six geometry
cases had no history call on an isolated run without observations.
The extra paired reads reached ses_record in all twelve cases.
The 37 clock reads (170 cumulative turns) and 78 geometry reads
(672 cumulative turns) matched. These observations ran separately
alongside the main check and are included in evidence.json under
walks. The default command now runs them after each unfiltered suite.

The record_cli target passed four of eight on both arms. The notes
record was identical across both failed walks (3,723 characters).
In session/tests/record/notes.txt the mounted sites at line 16 are
2 and 3. Both executables report 4 and 5. The mismatch prevents later
questions and causes three other seeded tests to fail too. Neither
test status nor fixture content was changed. The conditional dialog
target fails with E0433 at dialog_replay_tests.rs line 137 in both
builds. An extra compatibility constructor in the scratch parent
leaves the two test bodies intact and exposes missing journal and
field publications at lines 24 and 124. Both test files stay at zero.

All 51 directed faults failed the suite. The 12 sampled files had
465 refusals, three timeouts and two equivalent restore shortcuts
in 470 samples. The additional 40 page faults account for 39
refusals and one timeout. Generated Unicode data is compared to
the pinned Rust escape policy, including all 1,831 transitions.
No coverage row was raised. The four Rust projections remain partial
and the strict reference failures persist. See NOTES.md for the
interfaces that would remove the remaining Rust ownership.
