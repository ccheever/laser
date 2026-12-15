# exact-layout-grid in Laser K

The [plan](PLAN.md) fixes the interface and ownership split. [Coverage](coverage.csv)
distinguishes implementation from planned names. The tracked Rust paths are
relative to the Exact3 workspace. Run `./check.sh` after sourcing the lane
environment. Use `./check.sh bench` for the paired comparison.

## Public interface

| Rust export or trait item | K counterpart | State and publication |
|---|---|---|
| register_grid | gd_register_grid | API registry installs ordinary child walk |
| register_measured_grid | gd_register_measured_grid | API registry selects measured child walk |
| GridFrame, GridFrame::new | GdFrame, gd_frame_new | Job creates and holds one resumable frame per question |
| GridFrame::drop | gd_frame_drop | Retire measured and laid-out holds and placement maps through the arena |
| SolverFrame::step | gd_frame_step | Active frame spends budget and returns a LaStepResult |
| SolverFrame::prepare_for_pool | gd_prepare_grid_frame_for_pool | Support clears frame holds before pooling |
| SolverFrame::recycle | gd_recycle_grid_frame | Support reinitializes one empty frame for a new question |
| SolverFrame::allows_cold_inline_dispatch | gd_frame_allows_cold_inline_dispatch | Constant capability |
| SolverFrame::try_answer_cold_inline | gd_try_answer_cold_grid | Cold path transfers the answer or rolls back observations |
| SolverFrame::finished_children | gd_frame_finished_children | Job keeps children when lanes permits bookmarking |
| MAX_GRID_TRACKS | GD_MAX_GRID_TRACKS | Place owns the 4096 track limit |
| auto_repeat_count | gd_auto_repeat_count | Local GdRepeatPlan uses resolved box and breadths |
| valid_name as is_grid_line_name | gd_valid_name | Borrows one byte string for the call |
| GridLineNames, Default | GdNames | Empty owner has no lines and zero explicit tracks |
| GridLineNames::clone, Debug | GdNames export and import | Clone takes an independent table. Debug formats the exported data at the host boundary |
| with_explicit_tracks, set_explicit_tracks | GdNames.set_tracks | Saturate the count in the receiving owner |
| split_template, split_repeated_template | GdNames.split | New owner builds the table and copies sizes to the caller on success |
| from_areas | GdNames.areas | Independent row and column owners validate rectangles and derive edges |
| area_tracks | gd_area_tracks | Return row and first-row column counts by value |
| merge | GdNames.merge | Draft receives both exports and replaces the target only on success |
| resolve_nth | gd_resolve_nth | Read sorted occurrences, implicit fallback is opt-in |
| resolve_span_from | gd_resolve_span_from | Borrow the named sequence for a directional search |
| resolve_edge | gd_resolve_edge | Prefer the area's suffixed name |
| resolve_pair | gd_resolve_pair | Parse two borrowed raw edges and return a GdPair |
| resolve | gd_resolve | Refuse ambiguous names and return the first explicit occurrence |

Names methods in the last five rows read the owner without acquiring holds.
A caller drops the generated owner handle to free its arenas. GridLine values
transfer by copy. The solver never holds a reference to a name table.
Until linked, shipping Rust still owns the solver, layout API and job lifetime.
