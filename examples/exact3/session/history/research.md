# History port study

[observed] The between-turn reader can share SesBetween and SesResult
from the defining module on both targets. The enum's Rust payloads
remain with the resident. The adapter projects a one-entry loan.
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

[observed] The control reader generated 189 JSON lines. There are 12
between-turn rows, 26 layout measurements and a failed Find, 22
delivered verdicts, six reply attempts, 22 commits, 20 input/handler
pairs, 20 checkpoint ranges, 26 subjects, 12 request histories and
22 write histories. Eight private tests check malformed text, short
loans, absent state, refusal actions, precision and boundary precedence.
They use only the fixed-width readers. The Rust overlay is absent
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

## Performance scope

[observed] A second bench run after adding the write reader is in
bench.json. The median of nine samples was 980750 ns for Rust and
1716250 ns for K. Both peak RSS medians were 2097152 bytes. All
checksums were 750000. Variation on the shared machine was large.
The descriptor footprint is unchanged. Neither run includes payload
storage, actor dispatch, the complete state read or the CLI.

## Joining the providers

The eight-group check in joined.json includes checks, archive, sources,
waits, carriers, jobs, editing and history. The 197 portable cases plus
an archive hit/miss and mounted caller check passed on all four arms.
Lean approved 3,449 sites with 2,310 residual checks per joined target.
The history-only entry has 56 approved sites and 36 residual checks.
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

[observed] The strict command exited 1. Both unfiltered exact-session
targets gave 432 passes, 11 failures and 76 ignored cases. The nested
filtered children (one pass and one failure) are counted separately.
The dependent exact-session-host-engine passed all 14 tests in both
runs, reaching 12 distinct bindings. The unmodified session binary
and CLI together hit all 25 bindings. Seventeen bypass checks use
passing libtest cases and eight use the private probe. All 25 failed
when their selected call was suppressed. This demonstrates that a call
matters to a test. It does not establish full ownership of the body.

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

All 39 directed faults failed the suite. Final kmutate samples had
34 refusals in between, 40 each in layout, replies, record and why,
and 39 refusals and one timeout in writes. There were no survivors.
The first npm run check exceeded 60 seconds. Its individual checks
passed and the standard command passed on retry.
