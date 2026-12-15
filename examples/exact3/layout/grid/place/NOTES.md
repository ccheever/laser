## For the lead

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

### G1 correction for the grid lead

At the audited parent revision 49a000de2, change the parent placement
entry from complete to partial at rung 3. Use exactly this row if
rendering the parent view with crate-relative paths.

```csv
layout/grid/src/placement.rs,576,src,partial,3,shared.lsrk place/lines.lsrk place/cells.lsrk place/order.lsrk place/cursors.lsrk place/phases.lsrk place/owner.lsrk,"Native placement session owns child intake, stable order, occupancy, dense and locked cursors, coverage and publication. API supplies BoxChildren replies. Cancelled drafts skip queued release work in Placement::retire."
```

The canonical rows belong only in place/coverage.csv under R6. Remove
both placement.rs and repeat.rs from the parent CSV and consume the
group rows for the joined view. Repeat stays complete at rung 3 with
120 lines. The parent comparison currently fails on the placement status.

### Placement retirement requires a lead change

The integrated Placement::retire destroys unfinished storage and retires
only the transferred coverage maps. Rust also queues remaining ordered
items, wide occupancy, sparse locks or dense resumes, and unpublished
coverage. After ten steps, Rust requires ten drain operations and the
adapter requires none. The original two 36-child cases disagree at 370
of 440 stops. The expanded set disagrees at 2,412 of 2,924 stops, including
cancellation after a track-limit refusal. The ordinary solver tests pass.

The [proposed change](oracle/stock/retirement.patch) adds retire and
release to GdPlacementCells, takes the session once in the adapter and
lends it to the frame's release iterators. The owner counts new coverage
keys while it advances. Its existing cursor count covers sparse locks or
dense resumes. Published coverage stays with the frame. The proposal
matches all 2,924 stops in scratch. Reproduce in a disposable copy with
`python3 oracle/stock/retire.py --patch --integrate`. The affected files
are owner.lsrk and oracle/adapter/{occupancy,placement}.rs. The change
requires no schema edit.

### Audit handoff

The repeat adapter now calls gd_repeat_host_count for counts outside
the u32 sum and gd_repeat_oversize for lengths outside GdRepeatAxis.
Both exports are in repeat.lsrk. No join order changes are needed.

The read-only group check
prints its evidence path and writes to CARGO_TARGET_DIR/grid-place-*/evidence.json.
The parent currently reads the previously committed group evidence.

[grid-manifest.patch](oracle/stock/grid-manifest.patch) is a proposed
parent change for the current unpatched owner. From a disposable grid
copy run `git apply --no-index --unidiff-zero place/oracle/stock/grid-manifest.patch`.
It removes the two duplicate rows, checks group paths and line counts,
lists the implemented placement methods in the partial manifest and
collects the fresh report in a separate target. Refresh joined evidence
and consumers of repeat.lsrk after integration. If adopting the retirement
fix, recheck cancellation, restore the complete row and omit the partial
manifest entry.

Before the latest merge, the staged proposal validated all 22 Rust
files and collected the fresh report and all four ABI artifacts.
At 49a000de2 the patch still applies in scratch. The two place rows
are unique there and pass the path and line checks. The full parent
inventory now stops at `('layout/grid/src/geometry.rs', 'status')`
before reaching place. The parent and geometry manifests also disagree
on the geometry rung and style notes. The parent sample lacks
geometry/live.lsrk and simple/scan.lsrk. These are separate lead issues.
