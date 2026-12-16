# Mutation evidence

Run kmutate on each top-level K file in this group with
`--root . --run '/bin/bash check.sh k'`. The default seed samples
40 edits per file. The initial samples found one surviving publish
edit and seven surviving publisher edits. The second publisher sample
refused all 40. The second publish sample after adding covered-header
diffing accepted bypass of the capacity check. The new probes vary
each output capacity independently. The batch generator also seeds
this exact edit. These samples do not establish exhaustive coverage.

publisher-fast.tsv sampled the reordered source after optimization
and the checked payload copy. Three faults survived. The probes now
admit an exact maximum child offset and count, shorten each comparison
destination and move a child with the generation word set. The last
two samples in publisher-final.tsv and publish-final.tsv refused all
40 edits each with zero timeouts. There were no survivors in those two samples. Only the group implementations are sampled. The
vendor sources are unchanged dependency snapshots.

## Update 6 follow-up

The earlier publisher-final.tsv and publish-final.tsv belong to the
pre-migration source at 335a4d45. The new owner.tsv is the sweep of
publisher.lsrk, 40 refused and no timeout. It began on 335a4d45
and ended during the rollout of 3214567e. Individual subprocesses
did not print their pin. The declarations in rows.lsrk contain no
executable statements.

controller.tsv records 39 refusals, one survivor and no timeout on
3214567e. At publish.lsrk line 189 changing lo<n to lo<=n let a
stale output slot suppress an insertion. The headers test now places
the first key in unused space and requires a live prefix of one
before running the original sort and duplicate cases. Replaying the
exact edit with check.sh k on 3214567e produced

    FAIL test_ce_publish_headers: pilot=Ok(0) arm1=`test_ce_publish_headers 0 0` arm2=`test_ce_publish_headers 0 0`
    220/221 passed (Native -O3 == ASan/UBSan == Pilot)

The positive run passed all 221. The 55 direct negative checks now
include this exact fault. This was a targeted replay of the survivor.
No previously passing case was removed.

On 3214567e kmutate also checked the declaration-only file. Its
unchanged run passed in 16 seconds and it found zero possible
edits. The output rows.tsv contains only the column names.

## Shared publication providers on 3214567e

Only publisher.lsrk and publish.lsrk changed. All samples below used
the same command and seed as above. The rows.tsv declarations and
the external providers were unchanged by this group. For each survivor
we reran the exact edit from the TSV with the additional probes.

* shown.tsv recorded 37 refusals, three survivors and zero timeouts.
  The edits at lines 187 and 305 accepted failure to append an event
  or a removal. The test generator now injects the failed allocation
  into a private copy of each actual function, keeping the failure
  branch intact. Injecting the failure into the header loop alone
  missed the second site. The probe now targets the removal loop.
  Both edits failed test_ce_publish_allocations. The weaker length
  guard on line 489 failed test_ce_publish_parts. Each run reported
  228/229 passing on all three native arms.
* view.tsv recorded 36 refusals, four survivors and zero timeouts.
  The added test_ce_publish_internals rejected all four on replay,
  including the changed comparison for generations of one slot,
  forced navigation on a projection, acceptance of an unlinked
  receiver and allocating a new queue on every append. Lines 108,
  310, 340 and 383 each failed with 230/231 passing. inspect.lsrk
  supplies private methods only in the test build. Replays used
  the later command displacement fix, below those four lines.
* view-final.tsv sampled the controller after the displacement fix.
  There were 38 refusals, two survivors and no timeouts. The private
  probe now observes stacking alongside navigation and queries an
  unopened view. Setting stacking unconditionally on line 311 returned
  the wrong options. Removing the empty-view guard on line 334 caused
  an arena bounds trap. Each replay failed test_ce_publish_internals
  with 230/231 passing on all three arms. The strengthened positive
  suite passed 231/231 including Wasm. These are targeted replays of
  the original edits. The TSV files preserve the first outcomes.

## Independent audit response on 3214567e

All audit samples used seed 1, at most 40 mutations per file,
`--root . --run './check.sh k'`, with CE_ENGINE_ROOT pointing at
the original sibling providers. The sample command builds the
changed K in the copy. Each replay has its own temporary directory.
The recorded hashes include the compiler version, implementation
files, every vendor file, test K, vectors and the full generated
program including sibling dependencies. Run `python3 -B oracle/sweep.py`
from the group to reproduce the current input stamp.

* audit-initial-inputs.json describes audit-publish.tsv (40 refused),
  audit-publisher.tsv (36 refused, four survivors) and audit-rows.tsv
  (zero executable edits). All unchanged copies passed. The original
  scan check was inlined in the test driver.
* audit-controller-inputs.json describes audit-controller.tsv. With
  the scan check split for Lean, the same 40 controller edits were
  refused. The production digest stayed unchanged.
* audit-queue-inputs.json describes the 235-case driver after the
  following three additional tests. The final sample of rows.lsrk
  found no possible edits. The declaration file has no functions.

The four exact surviving edits were applied one at a time in copies
of the group. All four changed runs stopped with 234/235 passing.
The production sources did not change between the two samples.

| Line in publisher.lsrk | Change | Failing test | What distinguishes the edit |
| ---: | --- | --- | --- |
| 228 | Force the positional match to false | test_ce_publish_positional | A repeated slot with different generations distinguishes the position from the first match. Validated tables usually have unique ids. |
| 372 | Remove the negation | test_ce_publish_removal_index | A successful removal must produce a tombstone in the fold index. |
| 372 | Force the failure branch to false | test_ce_publish_removal_index | A failed event append must propagate. The probe substitutes a failing append in a private copy. |
| 471 | Change >= to > | test_ce_publish_retain_limit | After 64 appends the next attempt must stop before packing. The independent handle limit otherwise hides extra work. A test-only counter observes the actual method. |

The earlier sample and final sample share seeded locations. They
do not count twice toward fault coverage.

The 235-case samples before the sorting change are final-publish.tsv
and final-publisher.tsv. Both rejected all 40 edits with no timeout.
Their program hash is in audit-queue-inputs.json. The sample for
final-rows.tsv used the same inputs.

## Covered-header ordering pass

ordered-inputs.json identifies the production join with base order
007, the new 236-case driver and the inputs of ordered-controller.tsv
and ordered-rows.tsv. The declaration-only file still had no edits.
The controller initially rejected 34/40 edits. None timed out.
After the test additions the driver still has 236 cases. Its hash is
in ordered-replays.json. The production hash and the two Lean totals
are unchanged. Each original edit was reapplied alone to that driver.

| Controller line | Edit | Outcome on replay |
| ---: | --- | --- |
| 196 | Always compute the permutation | header_order rejected a write to unused index storage on monotone keys. The mixed control requires a permutation. |
| 252 | Require both packet defects | routes rejected an extra URL for an empty list. It also checks a short packet and a valid occupied list. |
| 269 | Accept a failed visit read | routes rejected success when the test provider read past the occupied prefix. The positive case reads all three rows. |
| 321 | Always assign the native handle | internals required a zero native and dialog handle on the hostless path and the actual handle on the native path. |
| 328 | Skip CeBuilt construction | All cases passed. The constructor preserves staged.rows. |
| 418 | Always attempt command displacement | All cases passed. Refusing an empty flight leaves every field intact. |

The final two equivalences are recorded in
[mutation-survivors.tsv](../../mutation-survivors.tsv). The four
other variants each failed exactly one case on all three arms.

## Provider refresh at aa4e82d684

The ordered-publisher.tsv sample refused all 40 mutations without
a timeout. Its execution spanned the merge of the route providers.
The compiler and all group inputs were unchanged. The complete
program hashes before and after are in ordered-replays.json and
merged-inputs.json. Treat this as a mixed-provider sample. The
earlier final-publisher.tsv is the single-join queue sample.

With the merged providers we replayed the six controller edits and
four queue edits from the two tables above. All eight non-equivalent
edits again failed their designated tests. The two equivalent edits
passed the 236-case driver. The unchanged driver passed from an
archive with no Rust tree configured.

## Persistent header store on 3214567e

Only publish.lsrk changed in the shared header pass. The sample in
[slots.tsv](slots.tsv) used seed 1, 40 faults and two jobs. The
unchanged copy passed the 51 controller cases and the 238-case
K replay. The controller stage rejected 38 edits. The full replay
initially accepted two. None timed out. [slots-seeded.json](slots-seeded.json)
records the original program and script hashes.

* Line 257 changed the packet length check from less than six to
  less than or equal to six. The routes test now passes a valid
  six-word empty packet and observes the cleared count, in addition
  to the five-word refusal. Replaying the edit failed that test.
* Line 398 removed the active loan check. The internals test now
  checks the active number, retires the backing loan in the test
  owner and requires zero while the view still names the old number.
  Replaying the edit failed that test.

Each replay used the original line and substitution from slots.tsv,
one at a time, through `./check.sh k`. The additional probes change
only the test program. [slots-inputs.json](slots-inputs.json) records
the strengthened driver, still 238 cases. The default check verifies
this stamp, including the full joined K, vectors and generator hashes.
The two older equivalent changes from the ordering sample are now at
lines 378 and 468. Neither is a survivor of the header sample.
