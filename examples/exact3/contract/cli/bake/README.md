# Contract CLI bake group

Interface at the Exact3 pin in [the group plan](../PLAN.md). This is
the target interface. [Coverage](coverage.csv) distinguishes implemented
operations from proposed ones. Join the shared schema once, followed by
this group's helpers in source order, then tests. Host calls use scalars
and synchronous loans. An absent row is 0xffffffff.

| Rust item | K counterpart | State owner |
|---|---|---|
| activities::shape | cli_activities_shape | Bake borrows plan tables and writes the first diagnostic |
| midi::shape | cli_midi_shape | Bake borrows plan tables and writes the first diagnostic |
| bake::ViewId | u32 | Tree builder issues IDs starting at one |
| bake::BakeRunError | CliBakeRunError (all nine tags) | Boot publishes one error, driver releases it |
| BootOptions and Default | CliBootOptions, cli_boot_options_default | Caller owns the viewport, URL, time and font inputs |
| BakedSession, boot | CliBakedSession, cli_boot | Bake owns slot and resource settlement, requests, evaluation and projection |
| set_viewport, set_time, set_root_font_size | cli_bake_set_viewport, cli_bake_set_time, cli_bake_set_root_font_size | Session refreshes facts and replaces projection |
| plan, tree, roots, site_of, journal | cli_bake_plan, cli_bake_tree, cli_bake_roots, cli_bake_site_of, cli_bake_journal | Session lends published rows |
| compute_layout, frame, preorder_ids | cli_bake_compute_layout, cli_bake_frame, cli_bake_preorder_ids | Session owns frames, traversal owns work stack |
| resource_sources, pending, resource, resource_args | cli_bake_resource_sources, cli_bake_pending, cli_bake_resource, cli_bake_resource_args | Session owns ordered source, answer and argument rows |
| resource_is_placeholder, resource_reads_store, resource_draws_entropy, bake_warnings | cli_bake_resource_is_placeholder, cli_bake_resource_reads_store, cli_bake_resource_draws_entropy, cli_bake_warnings | Session owns flags and unique warnings |
| BakeFrame, slots, slots_mut | CliBakeFrame, cli_bake_slots, cli_bake_slots_mut | Projection owns each row, bound, when and component scope |
| BakeEval, eval_in | CliBakeEval, cli_bake_eval_in | Evaluation borrows active frames, owns derive cache and route state |
| facts::page_answer, host_fact_answer | cli_page_answer, cli_host_fact_answer | Bake builds ordered values or reports failure |
| facts and session resources_reading_clock | cli_resources_reading_clock | Analysis owns fixed point and action scratch |
| TreeBuilder, new, build_roots | CliTreeBuilder, cli_tree_builder_new, cli_tree_builder_build_roots | Builder owns ops, roots, sites, journal and indexes until publication |
| layout::Frame | CliLayoutFrame | Layout writes raw x, y, width and height bits |
| layout::compute_layout, compute_layout_with_text, fit_content_height | cli_compute_layout, cli_compute_layout_with_text, cli_fit_content_height | Layout owns the job, measurement and fragment walk, releasing scratch after copying frames |
| bake_lint::lint_at, hidden, has_zero_dimension, in_placeholder | cli_lint_at, cli_bake_hidden, cli_bake_has_zero_dimension, cli_bake_in_placeholder | Lint borrows the session and owns traversal and first diagnostic |

Use `./check.sh` with the environment in PORTING.md. The caller owns
initialized backing and releases it after copying the published result.
Pure diagnostic writers return a length or -1 short storage, -2 malformed
input, -3 overflow. Discard edits on failure. A trap leaves charge unknown.
The named baseline for `./check.sh bench` is MIDI shape validation on the
same compiled message declaration, with alternating timed batches and
allocation counts. Keep individual samples. No production parity claim.
