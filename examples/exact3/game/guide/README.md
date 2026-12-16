# guide

Interface plan. See coverage.csv for verified subsets. The host owns the lifetime of borrowed storage and commits successful requests.

| Rust | K | State and publication |
|---|---|---|
| GuideGame, Game.registration, list | guide_registration | component declarations, rate and pause |
| GuideArgs (paused, dots, wasteful_query), Default | guide_defaults | immutable setup parameters |
| Actor, Dot, GuideClock | guide_setup, guide_tick | World stores K updates to velocity, voice start, positions and clock |
| Game.setup, tick, present, view | guide_setup, guide_tick, guide_present, guide_view | K issues ordered world and look requests |
| sounds | guide_samples | sound bank receives mono samples |
| two_pass_update, end_a_guard_before_another_read, follow_other_actors, remove_dot | guide_actor, guide_remove | World lends actor values and commits edits |
| bindings, pointer_in_points | guide_bindings, guide_pointer | caller owns raw input |
| sprites, guide_atlas, shape_examples, text_and_number_options, pixel_art | guide_art | renderer stores descriptors |
| steer_school | guide_school | caller lends movers and output |
| crossfade_marker_order, presentation_track | guide_fade, guide_track | clip library supplies marker events |
| exercise_state_boundaries, scenario | guide_steps | sim stores checkpoints and saves |
| IDENTITY, WebGame.identity, producers, window | guide_host | host owns renderer and window |
| assert_spatial_cost, check_candidate_cost_at_two_sizes, check_dense_cost_at_two_sizes | guide_cost | host supplies work counters |
| paged_values, tile_level, tile_registration, tile_picture, walk_on_tiles | guide_page, guide_tile | tiles own layer storage |
| drift_every_dot, nudge_the_actor | guide_shift | World lends transform runs |
| SECTIONS, check_examples | guide_section, guide_check | caller lends UTF-8, K finds first mismatch |
| physics.Shelf (paddle, boxes, paddle_x, touches, seen), list | guide_shelf | World stores committed shelf |
| physics.limits, at, block | guide_limits, guide_pose, guide_block | solver owns bodies |
| physics.ShelfGame, registration, setup, tick, shelf_tick | guide_body, guide_motion, guide_shelf | K chooses body parameters, movement, impulse and contact publication |
| physics.asleep, press, check_the_shelf | guide_asleep, guide_press, guide_trial | simulator owns fork and save |
| physics.spatial | documentation only | Rust doctests |

Run ./check.sh with the pinned environment and RUST_TREE pointing to the Exact3 checkout. Use ./check.sh bench for paired samples.
