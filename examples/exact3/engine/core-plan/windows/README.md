# List windows in exact-core-plan

[Coverage](coverage.csv) records two complete files and five partial
files. The table maps the Rust surface to the intended K interfaces.
The implemented subset and the remaining loans are described below. The group borrows the parent schema, index, list options,
kept rows and mounted-region resolver in [PLAN](../PLAN.md).

## Interfaces and lifetimes

All operation names in the K column have the prefix `cp_`. A slot loan
has generation in the high 32 bits. Forest iteration orders by slot then
generation. An absent index is 0xffffffff. Session owns final publication.
A candidate owns its edits until acceptance and restores every armed
index and zero set on rejection. Reader loans end at that call.

| Rust item | K target | State and release |
|---|---|---|
| list.rs List, node_path, panel_facts | CpList, list_path, list_panels | The list retains its site, subject, keyed rows, CpSizeIndex, measured read counts, zero keys, port and mounts. Release with its window. |
| Realized, panel_facts, count_superseded | windows_realize, windows_panels, windows_superseded | Temporary children borrow stable mounts or own replacements. Charge discarded work once. |
| select, FNS, whole, placed, turn, install, reads_any, reads_index, rendered, describe | windows_select, list_new, list_prime, list_prepare, list_install, list_reads, rows_reads_index and test observations | Bind selected program once. The patch holds staged instances until core accepts it. |
| Session::windows, shown_target | session_windows, session_shown_target | Borrow mounted member 1 and reject obsolete generations before forwarding a target. |
| generations.rs Mounts, live, keep_or_take, exchange | CpWindowsMounts, windows_generation, windows_keep, exchange | Per-list live slot map and retired generation stack. Issue descendants before their row, spacers last, then retire in input order. |
| Walk, subtree | windows_walk | A walker reuses its pending stack and borrows ordered children from the turn. |
| invalidation.rs EnclosingChange, refreshes_rows, List::enclosing_reads, enclosing_change, invalidate_for_changes | windows_refreshes, list_enclosing_reads, list_enclosing_change, list_invalidate | Return Same, Context, Rows, Membership in order. Only staged reads, zero keys and armed index may change. |
| nodes.rs view | windows_view | Build wrapper, ordered fields and accessibility data. The new node takes the child loan. |
| render.rs Mounted::changed, List::render, WindowReads as Sole | windows_changed, list_render, windows_input | One render owns the read union, exclusive style input, enclosing flag, panel facts and remaining byte allowance. |
| forest.rs Payload, program, windows, Window, list, live | CpMountedRegion, CpWindows, mounted_member, mounted_instances | Session holds nested renderer and registry. Loans for list and instances are paired. |
| Sites, Sole callbacks, scroll, into_landing, resume, Landing | forest_sites, forest_scroll, forest_suspend, forest_resume | Stage found, placed, released, retired and scheduled windows once per outer turn. Preserve pending work across a yield. |
| Sites::prepare_turn, preserve, place, stage, ready, stage_ready, Ready, openings, selection_cells | forest_prepare_turn, forest_preserve, forest_place, forest_stage, forest_ready, forest_stage_ready | Order affected ports by document path. Transfer pending roots and selection reads through ready to changes. |
| Windows::new, sites, waits, get, get_mut, slots, mounted_slots, row_panel_facts, generation, instances | forest_new, forest_sites, forest_waits, forest_get, forest_slots, forest_panels, windows_generation, mounted_instances | Own registry, path index and readers. Lend windows exclusively on edits and retire old roots after commit. |
| Budget, remaining, remove, charge, Windows::budget, panels, select | windows_budget, forest_panels | Landing copies both charges and stages selection against its own panel facts. |
| Subscriptions::change, install, Changes::edited_list, is_empty, install | forest_subscribe, forest_edited, forest_empty, forest_install | Publish changed reader roots with registry, updated sites, budget, selection and patches. |
| Windows::index_entries, describe, scan_ports, copy_port_indexes, rescan_schedule, preview_panels, previewed, forget_cells, scan_measured, seeds::registry, subscribers, Session::preview_window_panels, forget_selection_cells, window_previews | test observations and fault controls | Test harness retains injected faults and allocation observations. |
| feedback.rs WindowFeedback, JumpBuffer, List::row_window | CpWindowFeedback, windows_lead, windows_row_window | Return offset, maximum, measured and both edges. Hold jump mode and directional multipliers with port. |
| WindowReader Single and Forest, total_count, generation, Session::window_reader, list | session_window_reader, session_list, windows_generation | Read published single or nested instance synchronously. |
| Session::list_reorder_has_key, list_reorder_next_key, list_remember_reorder_drop | session_list_reorder, session_list_drop | Lookup through index. Consume pending drop when restoring anchor. |
| Session::virtualized_list_slots, list_total_count, list_placement | forest_slots, session_list_count, session_list_placement | Snapshot ordered slots and CpListPlacement. |
| Session::seek_window_by_id, reveal_row | seek, windows_seek_target | Resolve typed key, optional enclosing identity and block. Session issues report and rereads the mount. |
| Session::unmeasured_window_offset, first_visible_row, window_position, observe_native_offset, observed_window_position | session_window_offset, session_first_visible, session_window_position, session_observe | Host reading is independent of staged logical offset and leading padding. |
| Session::window_remeasures, window_quiet_interval, rearm_window_start, rearm_window_end | session_window_quiet, session_window_rearm | Borrow frame heights, current measurements, handlers and armed edges. |
| Session::report_window, measure_window, compare_unchanged_window_items | window_feedback, session_measure_window and test control | Arm before measurement. Stage subscriptions, layout and journal before committing edge flags. |

## What runs today

* **Mounts** live in CpWindowsMounts. K owns the generation stack,
  subtree traversal and exchange. The adapter copies opaque child ids
  from a borrowed Turn and uses the K read and restore protocol to clone
  a staged owner. Child arrays stay in document order.
* **Wrapper nodes** use cp_windows_view and cp_windows_key. K writes
  the declaration, kind, child count, ordered fields, text and identity
  references, exact numeric bits and synthetic key. A Rust converter
  builds the provider's Node and Value representations, attaches the
  loaned children unchanged and leaves both optional labels absent.
* **List state** uses CpWindowsZeroes, cp_windows_row, cp_windows_run,
  cp_windows_charge, cp_list_prepare, cp_session_windows and
  cp_session_shown_target. CpWindowsZeroes keeps at most two roots over
  the rows group's ordered trie. Arm holds one reference. Rollback
  drops the candidate and restores the held root. Disarm releases the
  old root. A take enumerates ordered keys by rank before clearing.
* **Geometry** uses cp_windows_scroll for AppKit burst and reverse
  motion. Its caller supplies only requested endpoint prefixes.
  cp_windows_row_window and cp_windows_evaluate use the joined index
  and lists margin implementation. The current Cargo adapter uses the
  Rust index and calls K for lead, trim, cut, physical bounds, width,
  seek and feedback. The direct K index path runs in the bands suite.
* **Forest, render and invalidation** use the budget, subscriber, dirty
  row, enclosing change and style merge operations in their namesake
  files. Rust still holds live windows, sorted paths, measured read
  maps, typed payloads, occurrence callbacks and tab facts. It applies
  the edit plan to the session. See [NOTES](NOTES.md) for missing loans.

The production manifest lists 778 lines across 13 K files. Separate
scaffolding counts exclude generated bindings, data and logs. The
oracle has 594 lines of Rust, 476 of Python, 483 of K and 14 of
JavaScript. The adapter directory has 358 lines of Rust and 355 of
Python including its controls. The shell entry point has 13 lines.

## Checks

Set RUST_TREE to the Exact3 checkout and use the pinned tool environment.
Run `./check.sh` for evidence and `./check.sh bench` for paired samples.
The baseline workload is generation reuse including the wrap at u32::MAX.
Compare optimized calls on identical words, retaining raw times and memory
observations. This is a diagnostic with no parity claim.

Run from this directory in the pinned environment. Build products
and the disposable adapted tree live under CARGO_TARGET_DIR/cp_windows.
Leave LASER, LASER_LEAN_CHECK and LASER_CACHE_DIR set by the toolchain.

| Command | Result |
|---|---|
| `./check.sh` | Reharvest in scratch, compare all committed vectors, build and run native and wasm32 tests, inject faults, check skipped calls, run Cargo twice and write evidence.json. |
| `./check.sh replay` | Same through the replay and mutation tests. Writes replay/replay.json under the build directory. |
| `./check.sh sweep` | Run independent kmutate samples for every file in join.txt. Optional arguments are file stems. Check each survivor against mutation-survivors.tsv. |
| `./check.sh bench` | Regenerate the seven pairs in baseline.json. |

The comparison checks every test outcome by package, suite and test
name and compares census files byte for byte. It accepts the pinned
census failure only when both runs have that same sole failure. The
two Cargo exit statuses and error messages remain in evidence.json.
A passing comparison alone gives no rung 3 credit. No test path is
assigned to this group.
