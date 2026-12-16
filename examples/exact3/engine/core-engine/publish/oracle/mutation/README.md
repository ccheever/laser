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
40 edits each with zero timeouts. There are no known survivors on
the final files. Only the group implementations are sampled. The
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
