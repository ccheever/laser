# Transaction experiment

[observed] The paragraph-limit fixture from incremental/rollback.rs keeps
the parent epoch unchanged. Varying the number of writes exposes a charge
boundary at 31 distinct field edits plus one dirty key. Completion needs a
separate drain operation. The first slice compares remaining budget, spent,
visible value and result on every poll including zero credit. It uses a
prior-limit stack fixture. It does not exercise tree snapshots yet.

[observed] The local Apple SDK's TAPI stubs reject the installed LLD.
The check selects the system linker for native tests. Direct rustc consumers
of Cargo's LLVM 23 bitcode failed on the system linker, so the oracle builds
release dependencies with LTO off. Neither change removes sanitizer checks.

[observed] The landed tree implementation supplies immutable-payload
holds, slot reuse, split reparent and bounded ancestor walks. The K
journal stores these in 16-word tagged rows. A live tree test reuses a
removed generation, rejects its stale key, changes both fresh and recycled
children without saving fields twice and then restores the original.
The flat loans cost 128 bytes per log record plus 8 bytes per dirty key.
The linear duplicate scan can become quadratic. This is a regression
against NodeMarks and is unsuitable for deciding replacement.

## Revalidation queue baseline

The named workload is 32 rounds of 2,048 pushes and complete drains in
descending (depth, index, generation) order. Compare the median of nine
paired wall times after warmup, alternating first arm. Hash every popped
field and reject unequal hashes. Count backing array bytes at reserved
capacity, excluding input, stack and runtime. Both sides reuse the same
loans throughout. K pays the generated binding cost per heap operation.
This isolates the queue. It cannot predict integrated layout time.

[observed] The median for the first nine pairs was 1,017,708 ns in Rust
and 3,062,333 ns in K. Both backing arrays reserved 32,768 bytes.
The checksums match. No claim of parity. See oracle/bench.csv.

[observed] The adapted grid tests include incremental patching, cancellation
and rollback. An initial run of the stock link test with LTO disabled failed
with `no_leaf links lines::LineRecord` (1 instead of 0). The pinned release
profile gave 0, 9 and 56 leaf symbols in the three products and passed.
Only direct rustc oracle consumers now use Cargo's non-LTO profile.

[observed] A Rust harness using the examples' Fixed frame records both
initial and unchanged revalidations for ten root counts. Replaying the
root projections checks ordered keys, deduplication, receipt flags and
counts. Job service cost is supplied by the fixture. The complete poll
charge is recorded in roots.txt but not inferred from this projection.

[observed] The seven original style_forms tests yielded 208 service calls,
130 distinct, through the lengths group's capture adapter plus tree
admission projections. The same tests pass with both services routed
through K. The solver registry, writes, steps and Rust Send + Sync check
remain in the host. The style projection alone cannot establish jobs parity.

[observed] The paired products agree on stdout for five invocations,
including argc 8 and 9. Native dead stripping left 0, 2 and 2 symbols
matching the leaf family in no_leaf, seeded and with_leaf. The product
uses a one-frame K driver while waiting on jobs. Its fixed-size loans
cover exactly this workload. A second join changed the leaf service to
require an undo loan. The old call gave `la_leaf_table_edit mutates
result. Use edit result: at the call`. Passing undo and the new links
argument fixed the service boundary.

[observed] The first 79 transaction cases passed in three arms and
Wasm. That run picked up a newer adapter after compiling its library
and failed with `error[E0425]: cannot find function la_txn_wide_credit
in crate txn_k` for both suites. Rebuild the library before retesting.
The credit decision now follows child restoration, matching Rust's
order even when the current record cannot start a wide reorder.

[observed] A clean rebuild of the two sides passed 83 transaction tests
in optimized, sanitizer, Pilot and Wasm builds, 130 in the separate style
replay, 115 upstream exact-layout tests and 65 dependent grid tests.
Including ignored cases matters for the release symbol check. These runs
substitute only the operations named in the adapter.

## Full tree and queue replay

[observed] The prior-limit fixture has been removed. The current replay
builds three real K slots and journals every paragraph-limit write in the
44 Rust turns. It checks the no-op duplicate, parent epoch, current
value after each poll, budget and final replay count. This exercises the
landed tree's snapshot and restoration code. No transcription of the
Rust source runs during the K build.

[observed] The 20 root lists now use a K tree, dirty buffer, Patricia
marks, depth cursor and heap. The fixture supplies the Fixed solver's
one charge, an initial diff charge and a consumed-root batch charge.
The full charged total, including duplicate keys, is now compared with
Rust. The fixture does not demonstrate a general scene diff or solver.
Cancellation and growth tests cover short marks, escalation, retained
fragment zero, partial restoration of 65 ancestors and retirement at
4, 5, 32 and 33 children. The graph root pins the child lists while
the retirement cursor walks one fragment or one chunk at a time.

[observed] A first audit missed the short end cursor, parent dirties,
failed field writes, snapshot discard, wide move, refusal before the
first answer, malformed retirement continuations, marks growth and
frame completion. Tests now exercise these paths. An early fault that
skipped ancestor advancement looped in the optimized arm and sanitizer.
The two hung test children were stopped. The audit now fails if a run
exceeds its local timeout. It compares six deterministic edits per file,
a sample of possible faults. Two equivalent changes are documented in
mutation-survivors.tsv. The probes retain only declarations reachable
from the relevant K tests and committed turn and root cases. The full
suite always runs on the unmodified join.

[observed] K needs explicit handoffs for retained observation clones,
bookmark updates and solver callbacks. The job and observation groups
are absent. Private K state includes saved handles, fragment and space
retention, staged boundary replies and chain restore. The external
owner must complete transfers and service the graph release queue.
The tree-only poller refuses non-tree tags. The Rust adapter still owns
these job effects and Rust undo payloads. The leaf symbol test uses
the corresponding K families and checks that the K driver survives
dead stripping. It cannot establish the full generic job link surface.

[observed] The group uses core, including vendored layout/unit and
base table snapshot 002, lengths, text (UTF-8 validator), lists, tree,
graph, scene, views and leaf from the lead's join. No additional external
library or copied Rust algorithm is needed. The local compatibility
code consists of the ordered pair heap, journal loans and single-frame
product driver. Native imports cannot express nested optional state
or share the record arguments of these functions with Wasm. The joined
translation unit remains necessary. See the lane BLOCKERS.md for the
Lean cutpoint and mutable-prefix reproducers and the original failures.

## Joining jobs and observe

[observed] Integration merge 95645d51d supplied the jobs and observe
manifests after the initial fixture runs. The earlier manifest gap is
resolved. Products now open a real release owner and job, dispatch the
registry, step the fixed or full measured frame, obtain an insert from
the scene diff, retain an observation, publish the graph root and retire
both holds. The paired root replay also uses the isolated frame protocol,
actual frame charge, actual scene diff and consumed-root checkpoint.
This replaces the three-charge fixture. Both the single frame and
the root worksets still assume a childless default solver input.

[observed] The standalone K observation journal stores a retained row
with exact graph requests. It distinguishes an absent prior row, ID
zero and header-only undo. Its four commit and rollback combinations
check ordered retain and release requests, saved header fields and
pending-run cleanup. The integrated Rust suites use the jobs scheduler
and observe wire adapters in the same scratch workspace as txn, with
the pinned test sources unchanged. The original owner still supplies
arbitrary solver frames, cache storage and generic tree undo effects.
The debug state dump belongs to observe and is unrelated to the blocker.

[observed] A Wasm test build after joining scene work reported
`error: wasm32 Lean certify gate failed (6998/13057 sites Lean-certified)`.
The diagnostic started at la_txn_fixed_roots and propagated to its
callers. Moving the single-frame solve into its own K function passed
the same verification. The production join of all landed groups via
`../check.sh build` resolved 2,180 declarations and approved 5,825
of 10,368 sites, leaving 4,543 residual on each target. The separate
group command also includes the test-only ABI probes.

## Release check after the handoff

[observed] All five product calls still agree with Rust after replacing
the local registry with the jobs registry and adding the full leaf frame.
The no_leaf, seeded_leaf_storage and with_leaf binaries contain 0, 2 and
11 leaf-family symbols respectively. Each retains the product driver.
None matched the optional comparison, paragraph refusal or line symbols.
The driver is restricted to the assigned examples. It does not implement
third-party solver factories or a general multi-node job.

[observed] The final group join passed release verification on both targets
with 6,042 of 10,818 sites Lean-approved per width and 4,776 residual.
The Rust oracle records 138 end-poll observations and 20 validation
lists. The 91 transaction and product cases and 130 distinct style cases
passed on native optimized, forced-check sanitizer and Pilot. All 221 also
passed via the Wasm dispatcher. The Rust test overlay passed 115 layout
and 65 grid tests with no ignored cases. The separate style overlay ran
the original seven tests with 208 recorded service calls. Do not add
those seven to the layout total. The repository check passed its four
parts, including 22 cap tests and the reference scan.

[observed] The final 66-fault sample refused 64 mutations and timed out
on none. The two survivors are the comparison on unequal heap depths
and a defensive arena-full guard in a private one-slot product. The
three additional edits were rejected. Reducing record credit from 32
to 31 broke 20 cases, making the seeded example install at argc 8 broke
one case, and dropping the text-property refusal broke 26. No claim
of exhaustive fault coverage follows from the sample.

## Update 2 and the December 15 integration

[observed] Reread the silent-result list and scanned the authored
implementations and K fixtures. No entry names layout/api. The group
has no dynamic eq_at needle, f32 arithmetic, signed i64 slice or arena
budget. The compiler checks calls in the actual join. The lead's name
scanner also checks the replay, including generated tests. The largest
explicit local arrays occupy 55,296 bytes together in the private root
fixture. The Wasm replay specifies a 1 MiB stack with two linker arguments.
Production arrays stay below the conservative per-function size guard.
The scanner counts declared arrays, not total nested call stack use.

[observed] The first integrated build after d45a2a5d3 failed with
E0425 for la_jobs_enter and two merge_revision calls. The scheduler
had grown past the selected exports. The join now takes all job ABI
exports and uses its write, frame, cold, shape and retirement bridges.
A second merge at 57ddbe47c supplied the K frame directory and both
session projections. The typed adapter uses the same directory for
ordinary and isolated work. The generic ActiveFrame values still live
beside it in the producer. The minimal live_session replay shows why
the slot alone cannot name a solver. The remaining service request is
in NOTES.md. This supersedes the earlier gap descriptions.

[observed] The original paid-by-use test now builds the K-directed
Cargo examples in a disposable workspace. The fixed fragment sends
its node, space and epoch through the K projection. The K job driver
handles yielded and terminal polls and repeats the drain. The seed
uses separate K storage, with the same 8/9 argument boundary as the
standalone binary. Cargo JSON identifies the actual executables.
Linux integration previously retained four leaf and three unrelated
symbols in every product. The lead traced that result to one ELF
text section. The Linux product object now compiles the unchanged
generated C with individual code and data sections. The ordinary
archive remains the integrated library. This lane ran on macOS.

[observed] Rollback dispatches eleven tagged undo cases. The action
stream makes the old parent epoch and removal holds optional. A
detached move retains its record. Patches restore the previous chain
at 64 ancestors per record. The Rust tests embedded after cfg(test)
were compared before installing the effect bridge. The adapter calls
the same producers for key lookups and ownership transfers.

[observed] The validation cursor charges the roots in input order,
pops dirty entries before the checkpoint, and releases scratch after
the first refused answer. Box answers use the K parent-visible summary.
Mismatch releases the failed answer first and then the accepted prefix
in increasing order. The Rust suspension points keep the typed values
alive. Cancellation runs the K-directed drop protocol on those values.

[observed] In the first expanded rollback audit the change from pending
to true at rollback.lsrk line 40 made a native arm take 120 seconds.
The outer mutation tool counted the subprocess failure as a refusal.
The group's independent timeout check rejected that run. The tree
cursor now rejects an advance with no pending path, and a direct
regression demands drain at zero work. The first publication sample
also kept two changed guard conjunctions and a write on refusal.
Independent invalid-state, short-loan and sentinel tests cover these
points. The other changed constructor argument is overwritten before
the answer call. The 64-item chain comparison has equal endpoints
at equality. See mutation-survivors.tsv for the per-site arguments.

[observed] A later sample changed cursor.done on completion and removed
the non-tree guard in restore.lsrk. Both survived. The new tree test
places an observation in the journal and demands refusal with the
entry intact, then checks the empty cursor after the owner takes the
entry. Both changes failed on replay. The separate restore and control
runs refused all six changes each. Publication refused 39 of 40, with
only the overwritten constructor input surviving.

[observed] While switching the audit to use a second target directory,
the earlier run stopped with `Unchanged replay failed for validate.lsrk`.
The worker loaded the updated script without its parent's new directory
setting. The new launcher passes that directory explicitly so sourcing
the lane environment in the worker preserves the chosen audit inputs.

[observed] The first style overlay exercised the seven style_forms
tests in isolation. To check the composed paths, the second integration
uses its eight adapted modules in a fresh transaction workspace with
the same K library. It preserves every test file and the Send and Sync
assertion. Both workspaces passed the 115 exact-layout and 65 grid tests
with zero ignored, including the release link test. Each matched all five
product outputs. This is the basis for moving the style test row to rung 3.
It adds no production lines to this group.

[observed] A clean git archive at 8f9170d02 generated the same joined
production and replay sources as the working checkout. An empty local
cache ran all 117 transaction and product cases on the three arms. On
the pinned 378c10b8 and rustc 1.100.1 builds, nine alternating heap
pairs after warmup gave medians of 983,042 ns for Rust and 2,983,917 ns for
K. Every ordered pop hash matched. Both heaps reserved 32,768 bytes.
The measurement includes the adapter crossing per push and pop and
ran on a shared host during the mutation audit. See oracle/bench-steer.csv.

[observed] The full ./check.sh rerun passed on 378c10b8 and rustc
1.100.1. Both targets approved 6,864 of 12,017 sites and left 5,153
residual. The three laser test arms and Wasm ran 117 transaction and
product cases plus 130 distinct style cases. The adapter reproduced
the 138 turn and 20 root rows. The three targeted changes to record
credit, seed selection and property refusal failed 20, 1 and 26 tests
respectively.

[observed] The seed-1 kmutate sample covered all fifteen production
files. It tried 40 changes each in products, common, rollback, undo
and publication and six each in the other ten. Of 260 changes, 249
were refused and none timed out. The 11 survivors match the file,
line and before and after text in mutation-survivors.tsv. Eight affect
private product paths. One each affects an unequal heap comparison,
an equal patch endpoint and an overwritten constructor argument.
The sample is bounded. See evidence.json for each mutation and outcome.

## Update 3 and independent replay

[observed] After integration 9a723f226, the first runtime trace missed
la_txn_changed_range, la_txn_find_calc and la_txn_patch_request. The
new private fixture drives them through the real adapter and the pinned
Rust bodies. It records signed zeros, indices 1,023 and 1,024, a move with
a bookmark and restoration of a 65-element chain. It also runs an empty
validation outside a turn. The original permits that call, so both
entry actions start validation. The prior bridge had asserted active.

[observed] The Rust bookmark's same-parent endpoint adds one. At the
maximum index the debug build reports `attempt to add with overflow`.
The K range helper had accepted it as an open end. It now refuses
before changing either word. The cross-parent open end remains valid.
The example driver keeps the start error and unexpected poll through
the K error request and restores the original diagnostic. The new
example pairs cover UnknownNode, an unlinked solver and a frame refusal.

[observed] The seven-word calculation table now crosses the ABI in
chunks of at most 1,024 expressions. Shared-style projection checks
its header and the full style and dependency payload before reading.
Testing found three survivors in fields.lsrk after this guard changed
the seeded sample. A changed text style, a saved parent and a positioned
child with a distinct placement owner reject all three. The focused
rerun refused six of six. The original field test expected a block
display after rollback. The Rust fixture records inline (0), the actual
default, which the K tree also restored.

[observed] Initial experiments failed with E0463 when the tracing rlib
had a different crate filename, E0502 when taking the bookmark borrow
and E0308 when passing a capturing closure as a solver factory. The
trace library now has its own directory, the arena handle is cloned
before borrowing and both factories are plain functions. A mutable K
prefix needed take_mut(0) to avoid LSR0105. Two preliminary archives
were stopped as the fixtures expanded. One reported a missing mutation
report after interruption. The runner now clears stale output and names
an incomplete audit explicitly. Neither interrupted run supplies evidence.

[observed] On the replay produced by the full archive check at b33899d7a,
oracle/reach.py compiled the exact Wasm test source for a native
diagnostic. Entry probes on a separate copy of the generated C observed
all 131 functions from SOURCES during the 251 passing cases. See
oracle/reach.tsv. A replay entry alone does not establish that a Rust
body has been replaced. In particular the typed session and cold cache
remain with jobs. The runtime bridge checks its own list independently.

[observed] The style tests reach the lengths group's FromStr parser.
The seed 0x923d7a11 produced 1,000,144 UTF-8 comparisons, including
294,518 accepted percentages, 312,764 exponent errors, 290,259 number
errors and 102,603 precision errors. The additional 128 non-UTF-8
single bytes were refused by K. Rust FromStr only takes valid text.
No transaction implementation decodes JSON or TOML or has a serde
derive. Formatting and typed I/O remain with the Rust examples.

[observed] The second clean target ran the full group build with
RUST_TREE, EXACT3_BASE and LANE_ROOT unset and an independent empty
cache. It produced the identical txn.lsrk. Both targets approved
6,936 of 12,112 sites with 5,176 residual. The twelve-group production
join on that checkout resolved 2,449 declarations, approved 6,675 of
11,644 sites with 4,969 residual on each target, and had zero Wasm
imports. The group suites are separate from that production-only run.

[observed] The paired heap run on 2f0700f0 produced median times of
969,750 ns for Rust and 3,021,750 ns for K. Each side reserved 32,768
bytes and agreed on every hash. See oracle/bench-update3.csv. The host
was running other builds. The regular Darwin archive and a separate
object compiled with function and data sections both gave 0, 2 and 11
leaf symbols, zero unrelated matches and five matching outputs. The
ELF link step was not executed on this Darwin arm64 host.

[observed] The full ./check.sh run in git archive b33899d7a passed
on 2f0700f0 and rustc 1.100.1. All 623 files under layout/api kept
their digests and modification times. Both adapter configurations
passed 115 exact-layout and 65 exact-layout-grid tests with zero
ignored. All 54 skip trials failed after their normal invocations
passed. The 20 private observations and three example panic messages
agreed. The 260-mutation sample refused 249, timed out on none and
matched all eleven entries in mutation-survivors.tsv. Three additional
faults failed 20, 1 and 26 tests respectively. The committed evidence
is a copy of the completed run's output in the scratch target.

## Response to the independent Linux audit

[observed] The initial three-arm regression run reported 122 passed
and 2 failed. The new cases used the audited 10 px and negative
infinity twice, then positive infinity twice, and a stream of 257
questions. Inserting through the tree operation and streaming answers
removed both failures. The Rust observation producer itself prevents
a seventh distinct question at observe.rs lines 451–455. The review
interface now accepts larger streams independently of this policy.

[observed] A wrong answer kind on the first isolated reply failed the
new counter test on all three arms. The focused replay reported 9/10.
Counting the node before escalating produced 10/10. The replay also
checks the corresponding second reply and a cursor beyond 2^32.
The first archive of 5f607e082 was stopped to include this change and
the subsequent integration. It is excluded from the final counts.

[observed] The preliminary mutation run over the six changed sources
exposed three additional missing tests. The new tree cases require a
refusal before reparenting with a short dirty loan and restoration of
a removed measured leaf. The holds case saves an absent root even
when its unused fragment ID is invalid. The first version checked
the packed word for zero and failed one case. An absent optional ID
retains the unused low bits, so the test now inspects presence. The
other survivor wrote an unobservable children cursor into scratch
and is explained in mutation-survivors.tsv. An early index build
reported LSR0010 for unparenthesized shifts. The new shifts use
explicit parentheses.

[observed] At 30344ab68, the private fixture with the original Rust
bodies yielded 25 rows. I separately seeded both forms of the live
discard on a scratch overlay. The literal discard triggered
"discarded K result" for la_txn_skip_new. With a named unused local,
the Rust fallback still produced all 25 rows after the successful
K return was inverted. This is the condition the new substitution
probe rejects. The intact adapter must instead disagree with those
rows or fail the test in each substituted run.

[observed] The separate lead joined replay initially failed to link
under the Darwin SDK with "ld64.lld: error: undefined symbol: printf"
and unresolved stack checks. The group launcher already applies
CCC_OVERRIDE_OPTIONS=x-fuse-ld=lld on Darwin. I used that same setting
for the independent lead replay without changing the lead's files.

[observed] With the SDK linker, the lead replay reported 67/70.
Commit, rollback and multiple-root tests all returned 12. The session
publishes only the journal cursor, including for root and legacy holds.
The first cursor-holds regression returned 0/1 on all three arms.
Deferring linkage of each hold until the following push produced 1/1
and 70/70 in the same peer join. A scratch filename fixed-peers.lsrk
first failed with "expected ';' after top level declarator" because
the ROM identifiers contained a hyphen. I used fixed_peers.lsrk.

[observed] A wider CalcTable comparison found px 0x7ff0000000000001
and fraction zero returning 0x7ff8000000000000. This authored payload
is part of the lookup key. The new authored-NaN case returned 0/1,
then 1/1 after keeping authored keys in integer form. The packed
insertion still creates a NaN for an infinite fraction. Only this
generated NaN is compared by class.

[observed] The archive of 30344ab68 completed all 260 mutation trials
and failed "assert status==0". An inversion of q.layout=state[3]!=0
at publication.lsrk line 78 survived. The six-answer test had two
intervening non-layout answers, so the two inversions cancelled.
The new two-answer test requires the measure reply to carry the
preceding layout IDs and serial through to the diff action.

[observed] After the packed insertion and cursor changes, a fresh
six-fault incremental sample refused only three. The others admitted
a popped insert at the cursor, began a turn on a refused style
allocation, and truncated the calculation table on a non-last hit.
The new tests check the popped row against a retained one, a heap
with exactly the two header words, and reuse of row zero with two
distinct authored NaN payloads already stored.

[observed] The six incremental and forty publication mutations all
failed on the new fixtures. On the clean archive of 77407f2cd, I also
applied the ten substitutions listed in the Linux audit to separate
scratch copies. Each focused selection ran unchanged and then with
only the specified line changed. All three execution arms agreed.
The unchanged selections for M1 through M10 passed 23, 22, 3, 1, 1,
1, 1, 1, 4 and 1 cases. The changed selections failed 1, 9, 1, 1, 1,
1, 1, 1, 1 and 1 cases respectively. These are focused checks,
separate from the default mutation sample. M3 also runs in the full
transaction replay as seed_serial.

[observed] The new lead join returned 1,024 host cases, 480 forward
cases in 24 batches, 33 private session tests and 205 projection
pairs in 13 batches. Both targets approved 7,315 of 12,718 sites
with 5,403 residual. The production module resolved 2,558 symbols
and imported nothing on Wasm. The txn-specific join with Rust
variables unset matched the one supplied to the adapter. An
independent native replay entered 140 of 140 transaction functions
over the 269 cases.

[observed] The nine heap samples used 32,768 bytes on either side.
The hash matched on every pair. This is storage for the heap, not
whole-process memory. Shared-machine timings include the ABI calls
and have outliers on both sides. See oracle/bench-audit.csv.

[observed] The final clean archive of 77407f2cd ran from 05:27:37 to
05:38:52 Pacific on 2026-12-15 on macOS arm64. The check exited zero.
The 693 file stamps under layout/api were identical before and after.
Independent validation matched the compiler and checker hashes, pins,
source digest, both Rust suite counts, private outputs, reach table
and mutation signatures. The two configurations each passed 115
layout and 65 grid tests with zero ignored. The original 138 turn and
20 root rows matched. The 25 private observations and three panic
messages matched. All 57 early returns and nine changed successful
answers were detected. All 250 refused and ten equivalent mutation
results are recorded in evidence.json, with no timeouts. The older
revalidate.lsrk line 4 equivalent remains in the ledger but was not
drawn this time. The release products retained 0, 2 and 11 leaf symbols,
respectively, with one driver, one entry and no unrelated symbols.

## Second independent audit and compiler update 4

[observed] The second audit used 3b5476346, transaction 59a539a16
and compiler 2f0700f0. The new checkout joined 49a000de2 and compiler
9d7587d8. The committed snapshot check first failed with
`AssertionError: compiler pin changed`. Compared with the previous
clean archive, owned functions have 308 residual sites on each
target, down from 309. Comparing multisets of function name,
expression bytes and site kind showed no added residual. The removed
site was arithmetic overflow on state[1]=next+1 in la_txn_review_answer.
Increment is guarded by next being strictly below the question count.

[observed] A focused copy of test_la_txn_detached_order passed
1/1, then failed 0/1 after deleting the insert exception. Pilot,
optimized native and checked native agreed. The original Rust
reparent fixture reported Some(1) and restored both epochs. The
first wider fixture borrowed the job immutably during a mutable
push and failed E0502. Reading the epoch before the push fixed it.

[observed] The first instrumentation pass failed preprocessing with
`('restore_observation', 4)`. The overlay generator puts the method
closing brace at column zero. Scoping calls to the next method
resolved that problem. The first runtime probe then found no witness
for leaf_effect, touch_effect, walk_charge, wide or wide_credit.
The added leaf membership fixture observes dirty and undo lengths
and the parent epoch. Walking one edge observes depth and spend.
The 128th insertion behind an epoch edit leaves 128, then 127,
then 127 children across one-credit polls and finishes with Some(2).
Each result is independently captured from the original Rust job.

[observed] The scratch adapter with six named unused results passed
the 34-row stock comparison. The private substitution probe failed
with `discarded successful K answer` and listed la_txn_close_request,
la_txn_end_enter, la_txn_restore_epoch, la_txn_suspend, root_release
and root_select. The intact instrumented integration refused all
57 early returns and 62 successful-result changes.

[observed] The detached API catalog matched all nine inputs of the
shared vendor check. Adding a newline to the scratch text copy
raised ValueError. All nine assigned paths occurred exactly once in
549 coverage files under examples/exact3. The lead's joined launcher
failed with `AssertionError: update the recorded compiler pin`. Its
oracle/compiler-pin was still 2f0700f0. The group has no authority
to change it. The following diagnostic uses the installed 9d7587d8
compiler and the shared build and peer replay functions directly.

[observed] The separate 9d7587d8 peer diagnostic resolved 2,575 names
across all 12 groups. Both targets approved 7,393 of 12,871 sites and
retained 5,478 checks. The linked Wasm module had zero imports and
passed 66,112 product comparisons. The peer replay covered 1,024 host
cases, 480 forward cases in 24 batches, 35 private session tests and
205 projection pairs in 13 batches. The lead launcher remains blocked
by its recorded pin.

[observed] I applied each of the 12 mutations from the second audit
to a separate transaction replay from archive 1939b61f5. The focused
worker compared each selection before and after the change. All 12
mutants failed a test with no fuel exhaustion. For m1, the first small
case still passed. The complete set of 52 reachable cases returned
51 passed and 1 failed. For m11 the three direct cases returned 2
passed and 1 failed. The 270-case native entry diagnostic reached
all 140 functions and reproduced the committed reach.tsv exactly.

[observed] Nine alternating benchmark pairs used the same 32,768 bytes
of heap storage and computed the same hash on each side. The medians
were 4.760 ms for Rust and 8.758 ms through K under concurrent build
load. See oracle/bench-update4.csv for the variation. The measurements
cover heap storage and include the generated binding calls.

[observed] The clean git archive of 1939b61f5 completed ./check.sh
from 08:21:40 to 08:33:57 Pacific on 2026-12-15. All 707 hashes and
file timestamps under layout/api matched before and after. A separate
build without RUST_TREE, EXACT3_BASE or LANE_ROOT produced the same
K join. The snapshot check passed after copying the fresh evidence.
The compiler and Lean binary digests matched the files used. Both
targets approved 7,351 of 12,853 sites, leaving 5,502 residual.

[observed] Both configurations passed 115 layout and 65 grid tests
with zero ignored. Five example invocations matched per configuration,
plus 138 turn rows, 20 root rows, 34 private observations and three
panic messages. Each binding refused both an early return and a changed
successful result. The 62 substitutions failed 48 invocations, changed
13 sets of private observations and changed one example output.
The 15-file sample refused 250 mutations and recorded ten documented
equivalents with no timeouts. The five targeted changes failed 20, 1,
1, 1 and 26 cases respectively. The release checks kept 0, 2 and 11
leaf symbols and no unrelated symbols.

## Third independent audit and compiler update 5

[observed] At 513a16a27 the toolchain selected 91ed8193. The snapshot
from update 4 stopped at `AssertionError: compiler pin changed`. Both
new targets approve 7,378 of 12,912 sites, leaving 5,534 residual.
Comparing the function, expression and site kind of the residuals in
the 15 production files gives 307 on each target, down from 308. New
sites are the two calls into the chain helpers and the checked debit.
The old debit and loop subtraction disappeared. The other two removed
sites were widened additions for retirement capacity and receipt space.
The adapter calls the debit only for a present ancestor. Such an entry
counts the chain that is about to leave, so its count must be positive.

[observed] The reviewer's N2 accepted all 30 reachable tests before
the new vector. Repeating a layout ID in a warmed job gave one node,
one short circuit and an empty receipt list in Rust, both with and
without the patch. Only the former case recorded a new live patch.
Linking the mutated K and repeating the private comparison changed
exactly the last field of `TXN inside true 1 1 0 true` to false.
The first Rust fixture failed E0308 because the cache stores boxed
observations. Supplying the actual Box fixed that mismatch.

[observed] The first replacement of the driver's answer with 255
made the reviewer's range check panic at `(1..=8).contains(...)`.
The fallback still printed the original dimensions and exited zero
when PRINT became DROP. The new probe rejected the fallback because
the output did not change. The intact driver reached
the release loop and exited without printing. The remaining command
trials and successful slice edits are recorded by binding name in
the second overlay. Four initially had no witness. A direct release
poll, escalation of an unobserved child and the work and serial of
the warmup solve exposed those results. A single changed completion
allows the next drain to make progress.

[observed] Root lookup now gets an input-ordered projection, eight
bytes per root plus the Rust Vec header, allocated once per review.
The K scan compares both index and generation and returns the first
match. It remains linear per query. The chain protocol needs no copy
of the stored keys. K issues a batch and its completion bit, then
debits the counts lent by the live map. A 65-element test leaves one
entry at count one, then none. The following commit evicts the patch.
Rust still owns the live map and typed chain, root payloads and job
providers. The tree group's style and undo rows and the jobs group's
job and cold rows still report these host-owned operations.

[observed] The first batch expression mixed shift and comparison
without parentheses (LSR0010). The new root fixture omitted the labels
on adjacent u32 parameters (LSR0108). The unchanged focused replay
stopped before seeding. After both fixes the sample exposed a hold
phase mutation and an answer release mutation. The new tests vary each
guard independently. Repeating those samples refused 6 of 6 changes
in each of holds and revalidate. The eviction branch shifted the
equivalent append comparison from undo line 80 to 81.

[observed] The optional oracle/lookup.rs diagnostic compared 65,536
root searches with Rust iterator position, including 39,238 matches
and 26,298 misses, duplicate keys, maximal words and single-field
differences. It also checked 65,536 batch lengths and positive count
debits. All agreed. The full replay entry diagnostic reached all
143 group functions. Entry alone says nothing about unvisited branches.

[observed] On the named queue workload the nine alternating pairs in
oracle/bench-update5.csv had medians of 2.057 ms for Rust and 4.047 ms
through K. Both used 32,768 bytes of reserved heap backing and hashed
to 7451887681914881024 every time. The samples overlap under concurrent
build load. This is a storage and queue baseline only. The measurements
do not establish integrated parity.

[observed] The complete gate in a clean git archive of b906242d1 ran
from 10:21:19 to 10:29:41 Pacific on 2026-12-15. All 714 files under
layout/api kept their hashes and modification times. The compiler
and checker hashes matched the recorded binaries. A separate build
without a Rust tree supplied produced the same production bytes.
Both Rust overlays passed 115 layout tests, 65 grid tests and five
paired outputs. The second compared 44 private rows and three panic
messages, rejected all 60 skipped entries and detected 96 successful
result substitutions. Of these, 66 failed an invocation, 25 changed a
private observation and five changed example output. The lead's
joined replay now passes with the matching compiler pin. The two
shared text refreshes are still outstanding. This run used macOS
arm64. No Linux result is claimed.

## Shared K records and the 3214567e check

[observed] I merged e8e8008207 and used the new compiler from the lane
environment. The original 15 files still join through SOURCES. Four
more files in owners/SOURCES import eleven published sibling modules.
The group check stages them unmodified and records their hashes.
Both release targets approved 7,752 of 13,714 sites under Lean. The
remaining 5,962 retain their checks. The preceding join at 91ed8193
approved 7,378 of 12,912 sites. The two joins have different bodies.

[observed] The runtime uses the lead's accepted-root and counter tables.
A private 65-link case exposed an adapter error. Looking up a count
with operation 33 gave Some(1) after the first debit instead of
Some(64). Operation 24 returns the count. A second fault substituted
a fresh publication for a replacement. The typed chain still looked
correct, but its two ancestors were counted again. Posting the same
patch twice now requires one count and the original ordered chain.
A replacement must also release its displaced fragment.

[observed] Rollback passes one batch to K. A counter allocation reply
carries the completed prefix. The adapter grows the requested buffer
and resumes at the next parent. A 64-link transfer exercised both
directions. The additional cases reject a 65th link, a stale cache
version, a mismatched tree slot and a missing leaf result buffer.
Closing an inserted mark with a nonempty overlay reaches the job's
retirement queue. The typed vector and overlay remain Rust-owned.

[observed] The first child delivery filled the destination from the
already occupied frame. The direct proof case failed on all three
arms, and four grid_lanes tests reported a stale isolated answer.
Taking the blank destination before supply corrected the transfer.
The revalidation fixture also checks a declined inline operation,
a stale cold reply, the debit on completion and a scene checkpoint
with an independent base and root reference.

[observed] Three-arm compilation of the whole graph reported duplicate
symbol _laser_la_child_empty. Both the list and frame producers define
that name. The test linker exposes the list's private helper. We run
the two frame cases separately and the other 156 together. The release
link keeps the private scope. All 288 cases including 130 style cases
ran in a single Wasm image. The old stack argument was rejected for
cross-module arena loans. The default stack sufficed. At case 146 the
first JS view detached after memory growth, so the driver now takes
a fresh view at each read. The native diagnostic entered all 168
transaction functions in that same replay.

[observed] Each changed K file was sampled at seed 1 with six faults.
The capture sample refused five. At exactly 24 words there can be
a header but no live tree row. Changing the early guard to reject
that length yields the same false result with unchanged holds.
The exact site is in mutation-survivors.tsv. Earlier trials also
exposed an unchecked take, a redundant retirement branch, untested
cache and style boundaries, missing leaf failure cases and a missing
parent case. The take now checks vacancy, retirement drains to the
empty hold, and those boundary and retry cases are committed.
Unwind, review and answers each refused six. The 260 older cases
remain attributable to 91ed8193. Their 15 original sources and replay
inputs are hash checked before reuse. A second audit with v2 entry
validation returned the same mutation report.

[observed] The API launcher at e8e8008207 stopped at
`AssertionError: update the recorded compiler pin`. Its recorded
pin is still 335a4d45. Separately, groups.combined with group checks
off and peers.check ran on the actual 3214567e compiler. The combined
Wasm module imported nothing and passed 66,112 product comparisons.
The shared suite passed 51 tests and 822 stock page operations.
The peer replay covered 1,024 host cases, 480 forward cases, 41
private session tests and 205 projection pairs. This diagnostic
does not satisfy the parent's pin check.

[observed] The independent lookup driver agreed on 65,536 root
queries (39,238 present and 26,298 absent) and 65,536 patch batch and
debit inputs. The heap benchmark ran nine measured pairs after warmup.
All pairs produced hash 7451887681914881024 with 32,768 bytes reserved
on each side. Median elapsed times were 1,132,042 ns for BinaryHeap
and 3,276,459 ns for K. This measures the heap behind the validation
queue on the shared macOS arm64 host. It excludes provider payloads,
the rest of the transaction and the cost of a suspended solver.
The raw pairs are in oracle/bench-update7.csv.

[observed] At this integration the nine paths each occurred once in
696 coverage tables. The standalone and combined joins have different
scope. Of 2,813 source lines, 91 are complete examples and 428 are
replayed tests. The 1,846 partial rung-3 lines belong to incremental
and rollback. Revalidation remains partial at rung 2 for 448 lines.
The live adapter reproduced all 138 turn rows and 20 root rows.
The six targeted changes caused 20, 1, 1, 1, 1 and 26 test failures
respectively. The gate still requires a failed test for each change.
It rejects an invalid compiler entry as evidence of a test failure.

[observed] The transaction gate passed on 3214567e. Both native
overlays passed 115 exact-layout tests and 65 exact-layout-grid tests
with zero ignored. Each matched five paired example outputs.
The combined overlay matched 44 private rows and three panic messages.
All 71 skipped calls were detected. Of the 113 substitutions following
successful calls, 85 failed an invocation, 23 changed a private
observation and five changed example output. The group snapshot
matched in the worktree and in a detached API copy without a Rust
tree. The detached build also verified and linked both release targets.

## Field and removal tickets at 03cc742837

[observed] Compiler 3214567e emitted Rust bindings for mutable slices
of both nested records. The group joins tree/session.lsrk in place of
its portable slot implementation and links tree/provider.lsrk with the
same measured leaf source journal. The job uses one directory and heap.
Immutable views are preserved on write. The removal journal stores
the four words needed to restore each child's epoch and ordinal. The
first call binds the row and subsequent calls lend up to 64 child keys.
A stale child leaves the cursor at the first unprocessed entry. A wrong
parent reservation, generation or free head cannot consume the ticket.

[observed] An earlier scratch version copied text into a private heap
for every snapshot. The persistent producer removes that repeated copy.
A typed LayoutRefusal and the typed node remain on the Rust side of the
ABI. K stores the refusal token and adjusts the count. The job still
lends the parent vector for reattachment and owns the ancestor walks.
No general transaction stack or calculation tree is claimed here.

[observed] The release measurement in oracle/journal_bench.csv uses
one warmup and 32 recorded turns per process. Each turn edits the 2,048
children's limits, removes their parent, reuses the slot and rolls back
with two units per poll. The timed portion checks every restored parent,
child order and limit. All nine alternating pairs had 3,104 polls and
spent 4,160 units. The stock median was 28.38 ms and 5,275,648 bytes
peak RSS. The adapted median was 49.92 ms and 12,681,216 bytes. This
is whole-process RSS from macOS time -l. The timing covers the full
adapted job including typed conversions and assertions. It does not
isolate the cost of K. Runs shared the machine with other work.

[observed] The group sample changed capture, nodes and unwind only.
Of 18 mutations, 16 failed. Two boundary changes are equivalent and
have proofs in mutation-survivors.tsv. A stale-generation case, a
zero-length rewind on the wrong tree, a mismatched child, a header
without a slot, and an absent ticket at maximal depth rejected earlier
survivors. The other 17 files retain their prior samples with source,
fixture and compiler provenance. The native diagnostic entered all 175
group functions across 292 cases. The same cases passed on Wasm.

[observed] The full gate ran in 554.88 seconds. On each target Lean
approved 8,027 of 14,231 sites with 6,204 residual. The detached build
with no Rust checkout produced the same K source, Wasm bytes and native
archive. Only the command path differed in the generated Rust bindings.
Both snapshot checks passed. The parent joined check passed 66 shared
tests and 822 stock page operations with compiler 3214567e.

[observed] Each overlay passed 115 layout and 65 grid tests, with none
ignored, and matched five product outputs. The mixed fixture agreed on
100 rounds and 219 rollback polls. It checked whole-tree restoration
in each job. The private comparisons also matched 44 rows and three
panic messages. All 87 skips and 134 substitutions were detected.
The six source changes failed 20, 1, 1, 1, 1 and 26 cases respectively.
The percentage check compared 1,000,144 inputs and separately rejected
128 invalid byte strings in K. The calculation replay matched 1,048,576
insertions. The field and removal operations introduce no parser.
The exact limits of the single-slice representation remain in NOTES.md.

## Fourth audit at integration 03cc742837

[observed] The jobs export failure reproduced in a clean archive of
the audited integration. It listed twelve la_live names plus
la_nested_invoke and la_text_invoke. The group already consumed
jobs/CONSUMERS at d265b5a443. A separate copy of just the API with
no Rust environment or base tree built both targets. All nine base
inputs matched snapshot 007. Shared and peer checks passed with the
new u64 cursor and explicit changed-range mode.

[observed] With Rust any and position substituted after checking the
K answer, the old gate still reported 134 successful-result witnesses.
I collected the real failure sites for the 108 nonzero exits and
checked the operations against the generated overlay. A caught range
overflow sometimes precedes the failure. A first-panic rule would
mistake that expected panic for a fault. The new probe subtracts
intact panics and checks the consumer expression at the reported
location. It separately requires normal completion for the two root
call sites. The seeded fallback at both callers now fails for all
three root probes after 115 layout and 65 grid tests passed.

[observed] The first alternate-index trial reached an unlinked Flex
solver. Registering both factories made the outcome observable as a
normal answer with a different solver. The initial isolated publication
replacement also sent a non-root opcode to a root. The final in-domain
fault suppresses the root receipt and changes the isolated patch.
The probe compares invocation arguments across trace directories,
since each binding has a separate copy of the same private invocation.

[observed] With debug assertions on and overflow checks off, the old
bridge reported an addition overflow and kept (MAX, 0) and zero undo
entries. The original Rust job raised its child-index assertion and
kept (0, 0) and one undo entry. After the fix these results match Rust
in both crossed configurations. The MAX-1 control leaves (0, MAX)
and one undo entry in both. All cases retained the parent and turn.

[observed] The initial six control mutations exposed a legacy capture
guard. Expanding to forty also exposed an attachment condition. The
new negative cases refused both. Only the equal-index swap survived.
All forty publication changes failed. In six further focused replays,
forcing the overflow branch on or off, changing the wrapped end and
truncating each of the three poll counts to 32 bits all failed. The
same replay entered 175 of 175 functions in 294 cases. Matching direct
entries is weaker than a typed end-to-end replacement. In particular
the heap, holds and solver continuations still need shared storage.

## Published journal and calculations

The first styled overlay passed 115 layout and 65 grid cases. Adding
a stock mixed comparison and 65 linear appends exposed a gap in the
previous reach test. The reference removes 32, 32 and 6 rows on three
one-unit polls and keeps the comparison evaluator installed. The final
gate compares the styled overlay with this stock reference.
The first integrated probe rejected 91 skips and 140 substitutions
with 93 bypass pairs. The old lengths witness had pointed at the
removed Rust installer. It now checks the consumer of K's evaluator
schedule. The limited bookmark arena and malformed provider and block
loans kill the initially surviving reserve and guard mutations.

## Rollback cursor

The shared ancestor cursor passed all six selected mutations. The
stock 130-parent case suspends twice before the root loses its
percentage dependency. Giving the caller a new box in place of its
suspended cursor now fails the final root proof comparison. The
styled overlay passed 115 and 65 cases plus 100 mixed rounds, 92 skip
faults, 141 substitutions and 94 pairs of controls.

## Revalidation and integration at aa4e82d684

The shared validation close consumes the two actual Patricia headers.
The backed buffers persist through the checkpoint and K determines the
retirement count. The continuation still belongs to the Rust future.
The normal and exhaustive windows spend the original Budget. The
extra cancellation input starts with 65 roots and 17 units. Dropping
the suspended task after one, two and three polls leaves 16, 15 and
14 units. The remaining dirty counts in stock Rust are 32, 0 and 0.
The answered box and space IDs now live in LaHeldAnswer between calls.
Intrinsic views supply sizes and the solver discriminant. The resumed
planes select graph releases or published answers. The lead's separate
shared test program passed 123 tests on three arms, 822 stock page
operations, 39 calculation cases, 532 entry cases, nine CLI frames,
23 tree cases and 39 rejected substitutions.

The unmodified parent joined command could not find la_tree_bind_removed
and la_tree_take_removed. Adding the missing journal in a scratch loader
also exposed the fields.lsrk name reservation and unused ordered-view
imports. See NOTES.md for the four join changes that passed laser check.
No parent replay result is claimed. The transaction entry stages all
required code locally. Its direct combined replay passed 186 cases,
two isolated frame cases and 130 style cases on all three native test
arms. Wasm passed the same 318 cases. The separate C instrumentation
entered all 188 transaction functions. Qualifying the two old tree
walker names in both the reach map and mutation selection preserves
exact matching with the generated entry.

At pin 3214567e both production targets approved 8,424 of 14,838
sites, up from 8,028 of 14,232. The transaction gate tested six
explicit replacements and observed 21, 1, 1, 1, 1 and 26 failing
cases. Of 54 newly drawn faults, 51 failed. The three surviving
faults have explicit justifications in mutation-survivors.tsv.
The full sample across 26 files has 346 refusals and 14 equivalent
changes. Thirteen unchanged flat files retain their earlier 91ed8193
measurement. The other four retained files and nine fresh samples use
3214567e. After recording the fresh samples a second audit reproduced
the same 360 cases without drawing again.

### Release benchmark

oracle/journal-shared.csv contains nine alternating pairs on this
shared Mac. The uninstrumented styled overlay and the stock crate both
ran oracle/journal_bench.rs with cargo build --offline --locked --release.
Each measured 32 turns of 2,048 field saves, removal and slot reuse,
with 3,104 polls and 4,160 units each. Median stock time was 17.82 ms
and median adapted time 143.30 ms. Median process peak RSS rose from
5,177,344 to 13,369,344 bytes. This measures the whole overlay.
The bridge rebuilds a bounded block on every transfer. Keeping the
block arena in the same K session across calls would avoid that work.

## Final shared-service gate

The clean transaction check at aa4e82d684 finished in 486.17 seconds
with peak RSS of 794,296,320 bytes. Both plain and styled builds passed
the original 115 layout and 65 grid tests each with zero ignored, plus
five paired example outputs each. The styled comparison matched all
63 private observations and 219 polls across 100 seeded mixed rounds.
The gate rejected all 97 skips and 147 answer substitutions and checked
99 bypass pairs. The snapshot matched the recorded production inputs.

The live calls satisfy the recorded R9 probes. They do not establish
full ownership or growth parity. Incremental writes and rollback remain
partial at rung 3. Revalidation remains partial at rung 2 because the
live future still runs the outer poll and release work in Rust.
NOTES.md lists the missing producer interfaces and parent join changes.

## Round-4 audit: portability of the evidence

[observed] The round-4 reviewer found no wrong answer and no
Rust-owned body. All four findings were about the check. What this
round taught:

- **A wasm32 fixture must not depend on frame layout.** The compiler
  fixes the wasm32 stack at 64 KiB and checks each frame separately.
  Clang decides inlining, so splitting a K function does not move
  storage out of a frame. Here clang 22 folded `la_txn_fixed_tree`
  back into a 47,984-byte frame. The method that works: give the
  large buffers to a body as `edit` slices. The test lends local
  arrays and the wasm32 driver lends linear memory. Peak stack fell
  from 54,720 to 35,872 bytes, the same within 16 bytes on clang 22,
  Homebrew clang 21 and Apple clang 21. To measure it, lower the
  module's initial `__stack_pointer` (a 3-byte LEB in the global
  section) until each case traps. `Arena[u64]` would be the direct
  form, but it cannot be lent as a slice (BLOCKERS.md, Friction).
- **A mutation cache must be keyed on the whole join.** The fresh
  sweep on 3214567e matched the recorded counts: 360 faults, 346
  refused, 14 equivalent. Only one survivor's line changed. The old
  key would still have let a peer or shared change go unnoticed.
- **Generated shared files are generated in the check.**
  `exchange.lsrk` is generated by design (the lead's seams), so the
  check generates it too. It does not wait for a commit that will
  never come.

[not run] Linux. The product link and the wasm32 headroom are fixed
to the reviewer's diagnosis, but I have only run them on macOS
arm64. Rows and ownership did not change: incremental.rs and
rollback.rs stay partial at rung 3, and revalidate.rs stays partial
at rung 2, for the reasons under "Final shared-service gate".
