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

### Placement retirement requires a lead change

The published plan assigns place to the lead. The [retirement proposal](oracle/stock/README.md) leaves the lead's
owner and forwarding files unchanged. No shared type changes are needed.

The current Placement::retire destroys the session even if order keys,
wide words, locked or dense cursors or unpublished coverage remain. The
Rust frame queues a map with more than eight entries, then charges to
release it. On two 36-child trees the adapter missed 190 of 225 sparse
and 180 of 215 dense queue lengths. At the first difference after ten
steps Rust has ten queued releases and the adapter has none. Treat the
placement row as partial pending integration of a fix. Its rung 3 tests
pass and do not observe this difference.

The [proposed patch](oracle/stock/retirement.patch) adds retire and
release to GdPlacementCells, takes the session once in the adapter and
lends it to the frame's release iterators. Only two new counters are
needed. The owner counts newly appended coverage keys during advance.
Its existing cursor count covers either sparse locks or dense resumes.
After successful publication only the host's transferred maps retire.
The patch applies to owner.lsrk and oracle/adapter/{occupancy,placement}.rs
in a scratch copy. Reproduce from place with
`python3 oracle/stock/retire.py --patch --integrate`. All 440 stopping
points, 243 owner sequences, 65 grid tests and 181 enabled block tests
passed there. The proposed change needs fresh parent evidence and a
coverage note when adopted.

Compiler 9d7587d8 also supports internal arenas on Wasm. The full replay
passed 472 targeted, 78 harvested, 11 limit and nine private cases there. The
existing portable check exercises a subset of 227. See
[the Linux results](oracle/stock/research.md).

### Audit handoff

The repeat adapter now calls gd_repeat_host_count for counts outside
the u32 sum and gd_repeat_oversize for lengths outside GdRepeatAxis.
Both exports are in repeat.lsrk. No join order changes are needed.

The local placement row is partial at rung 3. The parent still lists
it as complete. Its comparison fails at
`('layout/grid/src/placement.rs', 'status')`. The two assigned paths must
appear only in place/coverage.csv under R6. The read-only group check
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

In scratch the proposal validated all 22 Rust files and reran the group.
The fresh report matched the expected summary and all four library and
binding files reached the parent staging directory. The separate parent
mutation audit still lacks a sample for simple/scan.lsrk. That file and
the parent evidence are outside this group.
