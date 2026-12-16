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
[scan](vendor/layout/api/tree/scan.lsrk) through `la_text_scan_step`
once, before the selector. The subsequent `la_tree_class_page` belongs
to layout admission and needs its separate text classifier.
Use `la_box_children_request`, `la_text_scan_step` and
`la_box_children_step` with the active tree. The API owns the format,
restart semantics and next request. The borrower keeps the same text
source alive over a suspended read.

## Shared baseline distances

Import GdBaselineCell, gd_baseline_empty, gd_baseline_find and
gd_baseline_store from [baseline.lsrk](shared/baseline.lsrk).
The record holds `distance: i64` and `present: bool` in that order.
The empty cell has no distance. The sign and magnitude of a value do
not indicate presence. Each arena owns the map for one axis and one
end of the track. Keys are ordinals from 0 through 4,095.

gd_baseline_store grows the borrowed arena with empty rows and keeps
the maximum signed distance at the key. False means that growth failed.
A partial growth can leave empty rows. All previously published entries
keep their values. gd_baseline_find requires at least one output word.
It writes the distance on success and zero on a miss.

For a persistent native map use [GdBaselineMap](shared/baseline_owner.lsrk)
in the owner build. The methods insert and lookup check the complete
64-bit key before narrowing. An invalid key or empty loan gives status
0 on lookup. A miss gives 1 and a hit gives 2. Each frame drops its
owners before reuse. No arena references escape a call.

## Optional layout API provider

The [frame-stack test](oracle/provider_turns.lsrk) shows the current
binding points for the layout API request. Use LA_SOLVER_GRID in
LaFramePayload. Its continuation indexes an arena of GdFrame owned
by the provider. The API owns the stack and the ticket. Match the
generation before reading the continuation.

* Call gd_register_grid or gd_register_measured_grid and pass its result
  to gd_frame_new with ten output words. Word 9 selects the stored child
  walk and word 0 is the initial phase.
* Open a step with la_frame_begin and la_solver_open. Project the phase,
  pending request and remaining credits into the first three of the
  twelve facts used by gd_frame_charge. Its two credit words are
  remaining and spent. Action 1 yields. An accepted Continue returns
  through la_solver_return and la_frame_end. Drop an unwound ticket.
* Use gd_frame_allows_cold_inline_dispatch for opt-in. The API decides
  caller permission. A completed turn cannot be dispatched.

The [test join](oracle/job_loans.py) exercises those operations, including
the first charged initialize action. It does not execute the resulting
tree calls. Full dispatch, inline answers and fragment retirement still
need the real job storage described in [NEEDS.md](NEEDS.md).
