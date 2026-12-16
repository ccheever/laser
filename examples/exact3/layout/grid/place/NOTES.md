## For the lead

### Round 2 at 03cc742837

The production joins and both ledger statuses are unchanged. The
Linux group report now includes 488 targeted cases, 106 supplemental
cases, 594 on Wasm, 258 owner sequences, 40 targeted mutations and
26 binding operations with 26 bypasses rejected. The extra 15 phase
traces add 4,306 steps. The test for an invalid group transition
adds one private case. Regenerate the parent reports and macOS
comparison with these inputs. The earlier integration steps below
still apply at this revision.

### Placement.coverage after 3dfd1fda9d

The published API covers every placement requirement. The standalone
owner imports the four public declarations from shared/coverage.lsrk,
joins shared/lookup.lsrk to the private cursor store and keeps the
two key counts through publication. Placement now exposes repeat_flags
and covered_line directly. Keep the combined Walk alias and the
frame and sizing changes in the lead assembly.

The current lead scripts still search for the removed ready-path
reset and Rust map import. To consume this group in the parent build,
apply these changes in the grid root.

1. In oracle/seams.py use the existing body helper in covered_cells.
   The owner already selects the mask and implements coverage.
   Remove the owner rewrites and keep the existing return expression.

   ```python
   def covered_cells():
       owner = body(Path('place/owner.lsrk'))
       return placement_core() + '\n' + local_helpers(coverage_source()) + '\n' + owner
   ```

2. Have placement(text) check for covered_line and return text unchanged.
   Do not append oracle/adapter/coverage.rs again. In cancellation,
   keep both include substitutions and the skipped and zero-answer
   checks. Remove the two substitutions for k.coverage and map equality.
   The probe already uses repeat_flags and checks every line.
3. In oracle/groups.py include Path('shared') alongside Path('names')
   when staging checks. The group needs both coverage.lsrk and lookup.lsrk.
4. In oracle/audit.py, for the standalone cells digest, append the exact
   text of shared/coverage.lsrk followed by shared/lookup.lsrk to
   machine before groups.local_helpers. Append the owner after removing
   its first import line with split('\n', 1)[1]. Require coverage in
   skipped_calls_refused and zero_delta_refused in the adapter evidence.
5. Refresh the place/owner.lsrk entries in oracle/mutation-sample.tsv
   from place/oracle/stock/linux/kmutate.tsv. Regenerate the macOS
   placement, retirement and stress evidence and the combined results.
   The earlier lines.lsrk correction is already present.
6. Run `python3 oracle/sizing_followup.py` before the grid sample
   audit. At this merge oracle/sizing-followup.json still records
   owner_test starting with 4c63ee0f, while sizing/oracle/owner.rs
   hashes to f2638bd0. The refresh in scratch rejected both sizing
   substitutions. With the new place owner rows the sample validator
   then accepted 77 files, 1,404 rejected edits and 40 documented
   survivors. No sizing sources changed.

I tested steps 1 and 2 in a disposable copy with `./check.sh seams`.
The combined frame used the Walk alias. The shared coverage checks
passed five tests on each native arm, Pilot and Wasm, and verified two
precondition refusals. The cancellation comparison rejected both the
skipped lookup and the zero answer. The combined run passed all 65 grid
and 181 enabled block tests with four ignored. These results used
scratch edits only. The lead owns the parent scripts and evidence.

### Repeat plan

No schema changes needed. Join in SOURCES order after the frozen API, unit,
and grid declarations. Exclude oracle and owner from ordinary joins.
The repeat axis input projects one GdBoxGeometry and the counts in style.
Call gd_repeat_request with the current plan. Status 5 asks for gap with
the given optional limit and source 0 (nothing else), 1 (fixed breadth)
or 2 (repeat breadth) at index. Pass the answer to gd_repeat_plan_step.
Status 0 requests another charged step. Status 1 finishes and 2, 3, 4
mean UnsupportedSpace, GridTrackLimit and InvalidLength. For the public
count check gd_repeat_needs_geometry before constructing geometry and
read gd_auto_repeat_count on completion. No style reference survives a call.

### G1 resolved in the integration branch

The parent now consumes both group rows exactly once. Its inventory
checks all 22 files. The lead applied the cancellation fix in f33ada5af,
so the former partial status and the two historical patches in oracle/stock
no longer apply. The adapter now holds the session through queued frame
releases. The original 440 stopping points and 2,484 additional ones all
match the Rust queue. The original two summaries remain in retirement.prefixes.
The other 16 schedules are in additional_prefixes and total_prefixes counts
every stop. All five batch omissions fail the comparison.
