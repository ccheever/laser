## For the lead

Use SOURCES after grid shared.lsrk and the layout snapshot. The bridge
in lengths.lsrk borrows the seven-word calculation rows and comparisons
flag for one call. No shared schema changes requested.

gd_track_new takes index, explicit count, explicit GdTrackIndex, implicit
LaSpan, basis LaOptionalUnit, calc Slice[u32], comparisons bool and sizes
Arena[LaGridTrackSize]. Resolve the repeated slot to its absolute table
index before calling. gd_counting_breadth takes a LaGridTrackSize then
the same final four arguments. The results carry a unit diagnostic (zero
on success), track and cyclic flag, or raw i64. Use GD_STAGE_MINIMUM to
GD_STAGE_MAX_LIMIT, ending at GD_STAGE_END. Weight operations accept GdWide.

For spread and planning the axis owns an empty Arena[GdPlanCell] and a
GdPlannedTracks from gd_planned_tracks_default(slot). Call
gd_planned_tracks_ensure_len before proposals. Reuse across drains.
Initialize gd_spread_new(range, stage, target, gap, flexible, group, slot)
with an empty Arena[GdSpreadEntry] per span. GdSpreadDraft holds GdSpread
and all resumable scalar state. Pass the edited draft, track arena, edited
plan, edited cells and edited entries to gd_spread_step. On status 0 the
step was refused before consuming the row, 1 means continue and 2 means
done. Add visits to grid_limit_tracks for debug accounting. The proposals
are already recorded. Drop entries when done or cancelled and drain
gd_planned_tracks_pop only after the group. Retire a cancelled job's
unpublished drafts with the enclosing axis. owner.lsrk is only for
the native adapter and stays out of the ordinary join.

The standalone build includes unit types before lib, plus lengths core_power,
percentage, calculation and resolve. gd_track_calc_op forwards the combined
NaN probe to la_calc_scalar. The grid length bridge checks missing slots and
records basis use alongside la_resolve_length. The harvest uses ThinLTO
and collects K_PIN and rustc --version. The lead can omit both staging fixes.

GdTrackSession.requested() is retained for your track_session.rs probe.
The Rust adapter calls requested_in(count) to detect a short tracks
loan before indexing. Both use gd_track_request. The return values are
the row index, 4294967295 if no row is needed, or 4294967294 for a short
loan. For signed operands outside the grid sizing invariants, check
gd_share_refusal before gd_share. Code 1 is checked multiplication overflow,
2 is wide division by zero and 3 is signed division overflow.

The pin has 679 newline-terminated lines in layout/grid/src/tracks.rs.
The original assignment and the grid inventory say 680. This group's row
uses the count from the file. Please reconcile the duplicate row when
assembling coverage.

The combined production archive builds. The subsequent separate sizing
owner in oracle/groups.py fails with unresolved tracks calls. In
provider_libraries change the second sizing assignment to

```python
sizing += [schema, Path('tracks/math.lsrk'), Path('tracks/stages.lsrk'),
           *sources([Path('sizing')]), Path('sizing/owner.lsrk')]
```

This matches sizing/oracle/check.py and passed the declaration scan
and GdSizing release build in scratch (376 of 525 sites approved).
Keep the ordinary production join unchanged. Both provider_check.py
tracks modes passed, with 232 replay tests and 124 owner traces.

In scratch the corrected sizing archive also linked with the lead's
names, tracks, session, geometry and place libraries. The lead's
integration function passed 65 grid and 192 block tests, with 21 block
tests ignored. The root checkout still needs the above join edit.
