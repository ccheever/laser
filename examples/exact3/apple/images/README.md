# Apple images in Laser K

Experimental interface for exact-apple-images. The [coverage table](coverage.csv)
distinguishes implemented paths from targets. Keep shipping Rust in place.
Run `RUST_TREE=/path/to/exact3 ./check.sh` with LASER, LASER_LEAN_CHECK,
K_PIN, EXACT3_PIN, LASER_CACHE_DIR and CARGO_TARGET_DIR from the port environment.
Use `./check.sh bench` for paired export generation.

## Public interface and ownership

Names below omit the K prefix `aim_`. The entry family uses the Rust names
within `entries::selected` and the link prefix `exact_images_clock_shown_`.
Rows with several suffixes identify every member of that family.

| Rust | K target and owner |
|---|---|
| build.rs main, export::exports | build_step requests watch, read and write. exports owns normalization, duplicate detection, diagnostics and output. Cargo owns paths and files. |
| captured, inputs (entries), transport | apple/inputs reexports. Input owner lends the captured engine, callbacks and host records. |
| Target | scene target revision, node and generation borrowed for a call |
| resident_image_session | create, keep turns on success. Resident owns the session until free. |
| ImageScene (CoreImageScene), producer, ImageProducer::new and snapshot, CoreImageScene::new | flight state and producer handle. Producer owns its current snapshot and generation. |
| take, take_with_access, take_paired_with_access, project_live | take_step and project. Producer publishes at most one outstanding revision. Caller releases the returned revision. |
| acknowledge, acknowledge_dialogs, set_presented_dialogs, refuse | flight_step checks session, revision and generation before committing. Engine owns dialog commands until transfer. |
| sizes, applied_size | size_step and size_map. Scene owns accepted dimensions by node. |
| dispatch_shown, scroll_target | dispatch and scroll_row resolve inner revision, current target and subtree before engine delivery. |
| LifecyclePublisher::Publication, SCOPED_INPUT, run, take, acknowledge, refuse | borrowed engine, scene revision, unscoped input, same take and flight operations |
| exact_images_create, exact_images_create_inputs, exact_images_create_styled, exact_images_create_styled_inputs | create selects measurement and opening, consumes registry once |
| create_dialogs, create_inputs_dialogs, create_styled_dialogs, create_styled_inputs_dialogs | create with dialog selection |
| back_guards::{create, create_inputs, create_styled, create_styled_inputs} | create with back guard selection |
| exact_images_take, exact_images_take_accessible, exact_images_take_paired, exact_images_take_accessible_paired | take_step with accessibility and pairing switches |
| exact_images_free, exact_images_acknowledge, exact_images_refuse, acknowledge_dialogs, set_presented_dialogs | release and flight_step. Host owns raw pointer conversion and dialog callback. |
| exact_images_sizes, exact_images_snapshot_source | size_step validates UTF-8 spans, source lends a row until apply |
| exact_images_run, run_shown, drain_input, exact_images_wake, deliver_alert | run_step orders front, parked and later work. Drain before wake or live alert. |
| scroll (scrolled) | scroll_step validates before draining, preserves dropped observations |
| exact_images_shown_identity, exact_images_press, exact_images_text, exact_images_native | capture and post. Session owns the remembered identity and reserves credit before transferring earlier input. |
| exact_images_clock_shown_submit, exact_images_clock_shown_text_with_capture, exact_images_clock_shown_field_edit_queued | submit, secure and edit_queued preserve receiver checks, privacy and node generation |
| snapshot::{Held, ExactPixelRect}, revision, observation | shared Apple consumer instantiated by exports. Snapshot owns applied scene, revision owns borrowed arrays. |

Generated consumer functions have prefix `exact_` in Rust. The build step
selects `exact_images_` at link time for these unsafe exports. The safe
`exact_snapshot_admits_canvas` keeps its original declaration.

| Consumer items by suffix | Operation owner |
|---|---|
| snapshot_create, snapshot_free, snapshot_apply, snapshot_apply_measured, snapshot_seed_base, snapshot_whole, snapshot_error | Apple snapshot lifetime and status |
| snapshot_grid_update, snapshot_pixel_rect, snapshot_header, snapshot_node, snapshot_parent, snapshot_font, snapshot_text, snapshot_name, snapshot_role, snapshot_inert, snapshot_accepts_target | Apple snapshot grid, rows and target |
| snapshot_order, snapshot_has_modal, snapshot_scroll_extent, snapshot_entries, snapshot_all, snapshot_place, snapshot_children, snapshot_row, snapshot_node_table_mask, snapshot_side_text, snapshot_visit_reorders, snapshot_title | Apple snapshot traversal and row views |
| snapshot_observe | Apple observation validation |
| revision_wrong_base, revision_fixture, revision_header, revision_rows, revision_release | Apple revision fixtures, reads and release |

Expected refusals return status and progress. A trap discards unpublished
work with charge unknown. The host must supply live exclusive handles,
disjoint writable outputs and readable ranges. Portable indices use u32,
byte charges and revision identifiers use u64.

Rust oracle scaffolding is 515 lines and the adapter is 855 Rust lines at this checkpoint. Generated bindings are excluded.
