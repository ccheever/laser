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

The published plan assigns place to the lead. The supplemental work in
[oracle/stock](oracle/stock/README.md) leaves the production join,
adapter and coverage rows unchanged. No shared type changes are needed.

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

Compiler 9d7587d8 also supports internal arenas on Wasm. The supplemental
check ran all 472 targeted and 78 harvested cases on that target. The
existing portable check exercises a subset of 227. See
[the Linux results](oracle/stock/research.md).
