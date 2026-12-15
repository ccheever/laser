# Grid shared interfaces

Import the named declarations from one copy of each defining module.
The [original grid schema](shared.lsrk) is frozen. The files below add
interfaces beside it. Keep record names, field order, width and meaning
stable. A different representation requires a new type.

## Placement coverage

Import `GdCoverageLine`, `gd_coverage_line`, `gd_coverage_mask` and
`gd_coverage_reply` from [shared/coverage.lsrk](shared/coverage.lsrk).
The line is a pair of `axis: u32` and `line: i64`. Pass 0 for columns
or 1 for rows. The constructor requires a valid axis. The mask converts
the frame's repeat flags to the two placement coverage bits. The reply
writes one signed word and returns 1 for absence or 2 for presence.
The caller must lend at least one word. Zero is a possible stored delta.

The placement owner creates and updates endpoints with `gd_place_cover`
in [place/cursors.lsrk](place/cursors.lsrk). It links the
[lookup](shared/lookup.lsrk) with its private cursor types. Consumers
use the generated `GdPlacementCells.coverage(axis, line, edit dst)`
method in the combined build. Status 0 rejects a short loan, an invalid
axis or a query outside the completed placement's lifetime. The owner
retains the keys through cancellation and consumes each once at release.
No caller may retain a pointer into the table.

## Stored child traversal

[shared/walk.lsrk](shared/walk.lsrk) defines `GdChildWalk`, one
`mode: u32` field. Use `gd_child_walk(mode)` with 0 for principal
children including raw text and 1 for measured children. Store the
result across suspension. `gd_child_begin(plan, index, generation,
edit walk)` initializes a five-word cursor. An unknown tag or a short
loan returns false without editing the cursor.

Join the layout API's [schema](vendor/layout/api/shared.lsrk),
[child cursor](vendor/layout/api/tree/children.lsrk) and
[scan](vendor/layout/api/tree/scan.lsrk) once, before the selector.
Use `la_box_children_request`, `la_text_scan_step` and
`la_box_children_step` with the active tree. The API owns the format,
restart semantics and next request. The borrower keeps the same text
source alive over a suspended read.
