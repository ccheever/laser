# Core engine viewport

This group owns the viewport boundary in `src/viewport.rs`. The table
maps the original interface to the production join. See coverage.csv for what
has evidence. Frozen types come from ../types.lsrk and the join follows
../PLAN.md. Run `bash check.sh` with the port environment and RUST_TREE
set to the pinned checkout. Use `bash check.sh bench` for paired samples.

| Rust interface | K counterpart | State and responsibility |
|---|---|---|
| KeyboardPolicy::{ResizeContent,ResizeVisual,Overlay} | ce_keyboard_policy tags 0,1,2 | Immutable literal chosen from the first interactive widget property |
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
| Tier2DriverHook::{Override,Attach}, apply | ce_viewport_install, ce_viewport_apply | Host provides the driver or attachment |
| release_room, layout_refusal, after | ce_release_room, ce_layout_refusal, ce_viewport_after | Owner shrinks turn storage, reports refusal, polls queues in order |
| publish_overflow | ce_publish_overflow | Project clip and extent in order into caller's sides |

## Building and interpreting results

Run `bash check.sh` here with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR,
CARGO_TARGET_DIR, K_PIN, EXACT3_PIN, the pinned Rust toolchain and
RUST_TREE set by the port environment. The build uses the ordered
sources in [join.list](join.list) and state helpers from the adjacent
group. The test driver verifies the current base snapshot. Rust is
needed for the oracle and integration stages. No test generator supplies
production K.

The check writes [evidence.json](evidence.json). It verifies Lean on
native64 and wasm32, rebuilds the Rust vectors in scratch, runs the
native comparisons, three-arm replay, Wasm replay and targeted negative
checks, then exercises the engine and worker through the adapter. A
nonzero exit signals an unexpected failure. The known stock E0063 must
match the adapted failure, including its source location. In that case
the report retains both failures, marks rung 3 false and credits only
rung 2. Compare the public Rust vectors and the runtime results before
using [coverage.csv](coverage.csv).

After the main check, run `bash oracle/configs.sh` to type-check the
scratch bridge under the native host flags and the no_std flag.
These extra checks do not run platform code.

The wider fault campaign is reproducible with
`bash oracle/mutate.sh sample resize owner scroll host measure`.
Results go in CARGO_TARGET_DIR/ce-viewport. Compare them with
[mutations.tsv](oracle/mutations.tsv) and the explanations in
[mutation-survivors.tsv](mutation-survivors.tsv). Timing is separate.
`bash check.sh bench` alternates nine batches over the same raw sample
triples. See [baseline.txt](oracle/baseline.txt) for timings and the
combined process high-water mark.

## Boundary and ownership

The K resize code receives a 64-word exclusive window loan. The prefix
uses the unchanged 55-word engine API transport. It prepares a separate
68-word draft with the gap, representation flags, rounded units and
change flags described in [resize.lsrk](resize.lsrk). A failed draft
cannot publish. On completion the low byte gives the verdict, bit 8
allows transfer, and bits 9 through 11 request invalidation, route
projection and work processing. K also computes controller bands and
modal selection, scroll and overflow outputs, text attributes and
callback order. It uses fixed local arrays, borrowed rows and explicit
short-buffer results. Comparisons keep the raw float words, including
signed zero. Invalid float inputs compare by the resulting refusal.

The source is partial. Rust lends the session, scene and plan, resolves
typed slots, walks reading order, runs the drain, solver, routing,
publication and platform calls, holds boxed state and closures and
allocates vectors of typed spans and scene entries. The shim reconstructs
the private BodyFont from K's accepted point value. The Tier 2 adapter
uses one installation slot and checks the requested tag. It has no
K registry for host objects or asynchronous completions. A standalone
K engine still needs the other owners.

Scaffolding at this checkpoint, counted by newline and excluded from
port coverage, comprises 211 Rust lines in the oracle, 323 Python lines
in its drivers, 14 lines in oracle/mutate.sh, 11 lines in oracle/configs.sh,
521 K test lines, and
478 Rust plus 130 Python lines in oracle/adapter. The shell entry point
is separate. Generated bindings and temporary Rust copies are build
output. [research.md](research.md) records limits and results.
