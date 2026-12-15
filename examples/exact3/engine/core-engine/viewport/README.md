# Core engine viewport

This group owns the viewport boundary in `src/viewport.rs`. The table
specifies the interface before implementation. See coverage.csv for what
has evidence. Frozen types come from ../types.lsrk and the join follows
../PLAN.md. Run `bash check.sh` with the port environment and RUST_TREE
set to the pinned checkout. Use `bash check.sh bench` for paired samples.

| Rust interface | K counterpart | State and responsibility |
|---|---|---|
| KeyboardPolicy::{ResizeContent,ResizeVisual,Overlay} | CeKeyboardPolicy tags 0,1,2 | Immutable literal chosen from the first interactive widget property |
| keyboard_policy | ce_keyboard_policy | Plan lends its binding and literal |
| set_text_scale | ce_set_text_scale | Host lends scale. Restore it if session remeasurement fails |
| update_owner, update_owner_with_keyboard | ce_update_owner, ce_update_owner_with_keyboard | Stage or withdraw the owner block, then resolve the shown generation |
| update_controller, update_controller_regions | ce_update_controller, ce_update_controller_regions | One candidate with margins, regions and keyboard. Session commits to slot |
| scroll_padding, scroll_clearance | ce_scroll_padding, ce_scroll_clearance | Borrow one published revision and matching style and driver edges |
| scroll_terms, local_safe_area | ce_scroll_terms, ce_local_safe_area | Borrow session observations for the shown target |
| resize_with_sample, EnvViewport::resize_with_sample, resize_placed | ce_resize_with_sample, ce_resize_placed | Viewport owns the staged window. Session owns layout. Engine drains, routes reproject and state stores successful changes |
| InsetViewport::resize_with_insets | ce_resize_with_insets | Preserve extended state on a geometry update |
| keyboard_settled | ce_keyboard_settled | Window records the announcement only after delivery succeeds |
| viewport_sample, viewport_fold | ce_viewport_sample, ce_viewport_fold | Copy the committed environment and preference bits |
| navigation_scroll_clearances, viewport_cover | ce_navigation_scroll_clearances, ce_viewport_cover | Scene lends native bars and fit rows in publication order |
| viewport_layout_pass | ce_viewport_layout_pass | Session owns the reader epoch |
| set_tier2_layout_factory, set_tier2_shaper_attach, tier2_host_handle | ce_set_tier2_layout_factory, ce_set_tier2_shaper_attach, ce_tier2_host_handle | Session-local host owns the opaque callback and object |
| set_layout_env_revision | ce_set_layout_env_revision | Session stores revision. View invalidates projection in Tier 2 |
| table_work, work | ce_table_work, ce_work | Core lends work counters while open |
| sample, resize_viewport, resize_recorded_viewport, resize_viewport_posted | ce_sample, ce_resize_viewport, ce_resize_recorded_viewport, ce_resize_viewport_posted | Validate constraints and body before publication, preserve clock and refusal order |
| to_core_env, from_core_env, from_core_fold | ce_viewport_to_core_env, ce_viewport_from_core_env, ce_viewport_fold | Copy raw point payloads including inactive rows |
| measure_style, measure_paragraph, paragraph_hyphens, field_white_space, measure_points | ce_measure_style, ce_measure_paragraph, ce_paragraph_hyphens, ce_field_white_space, ce_measure_points | Stage run and paragraph requests. Platform owns metrics |
| Tier2DriverHook::{Override,Attach}, apply | CeHostConfig.tier2_driver, ce_viewport_apply | Host provides the driver or attachment |
| release_room, layout_refusal, after | ce_release_room, ce_layout_refusal, ce_viewport_after | Owner shrinks turn storage, reports refusal, polls queues in order |
| publish_overflow | ce_publish_overflow | Project clip and extent in order into caller's sides |

The sample benchmark times batches of identical binary32 viewport triples,
including refusal, with an output checksum. Alternate the order and retain
raw nanoseconds and peak memory. This is a baseline only.
The initial sample harness has 73 Rust lines. No integrated adapter yet.
