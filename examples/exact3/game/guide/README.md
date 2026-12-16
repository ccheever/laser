# Guide

K owns the chapter search, value updates and operation order shown below.
The Rust adapter stages the original chapters separately from the linked
library, so the documentation and source budget tests read the original
bytes. A run through a partial file establishes only the indicated operations.

| Rust surface | K counterpart | Remaining owner |
|---|---|---|
| GuideGame, registration, list | No typed registry | Rust registers components, resources, clips, tiles, collision and pause |
| GuideArgs and Default | guide_defaults, guide_valid | Rust owns paused and wasteful_query, K checks dots |
| Actor, Dot, GuideClock, Game.setup | guide_spawn | K fills the actor and all placement rows. World stores entity IDs, poses and the clock |
| Game.tick | guide_clock, guide_lift, guide_steps, guide_tick, guide_motion_axis, guide_contact, guide_batches | K orders calls and computes updates. Rust rolls, reads input, queries, moves and dispatches events |
| Game.present, Game.view | guide_steps, guide_view, guide_camera | Present and ViewTick own typed look and camera objects |
| sounds | guide_samples | Audio owns the named mono sound |
| two_pass_update, end_a_guard_before_another_read, follow_other_actors, remove_dot | guide_actor, guide_remove | Rust iterates and manages loans, lookup and despawn |
| bindings, pointer_in_points | guide_binding, guide_pointer | Rust binds axes, selects pointer and preserves phase |
| sprites, guide_atlas, shape_examples | guide_art, guide_shape | Rust constructs the typed objects |
| text_and_number_options, pixel_art | guide_layout, guide_pixels | K writes title, counters and viewport. Rust calls the typed 2D builders |
| steer_school | guide_school | Rust executes steering with K settings |
| crossfade_marker_order, presentation_track | guide_fade, guide_track | Rust clips supply markers and tracks |
| exercise_state_boundaries | No K simulator | Rust runs checkpoint, save and replay |
| scenario | guide_steps, guide_condition | K orders steps and expectations. Rust constructs the scenario |
| IDENTITY, WebGame.identity, producers, window | guide_host, guide_steps | Host owns the window, sound and renderer |
| assert_spatial_cost, check_candidate_cost_at_two_sizes, check_dense_cost_at_two_sizes | guide_cost, guide_sizes, guide_dense | Rust supplies counters |
| paged_values, tile_level | guide_page, guide_level | Host owns paged storage, legend and layer |
| tile_registration, tile_picture, walk_on_tiles | guide_steps schedules tile_picture | Rust handles tiles and kinematic walk |
| drift_every_dot, nudge_the_actor | guide_shift | World lends transform runs |
| SECTIONS, check_examples | guide_section, guide_check, guide_diagnostic | K returns exact error bytes. Rust provides UTF-8 slices |
| physics.Shelf, list, ShelfGame.registration | No K registry | World owns paddle, boxes, paddle_x, touches, seen |
| physics.limits, at, block | guide_limits, guide_pose, guide_half_depth | Rust builds solver types |
| physics.ShelfGame.setup, tick, shelf_tick | shelf_layout, guide_motion, shelf_contacts, guide_publish | Solver owns colliders, impulses, contacts and ray queries |
| physics.asleep, press, check_the_shelf | shelf_sleep, guide_trial | Sim owns input, save, fork and checks |
| physics.spatial | Documentation | Rust doctests |

## Reproduction

Source the lane environment and export RUST_TREE pointing to the pinned
Exact3 checkout. Run ./check.sh to rebuild and write evidence.json.
./check.sh test replays the library suite without Rust. ./check.sh bench
prints seven paired samples. The build uses the environment's pinned
compiler and offline locked Cargo. Intermediates stay in the target tree.

## Adapter audit

The harness contains 303 Rust lines and 438 Python and JavaScript lines.
The adapter contains 4 Rust lines and 436 Python lines, including staged
Rust snippets. Counts exclude generated bindings and staged copies.

The check recompiles every entry with the original Rust answer using
rustc metadata builds. It compares each staged body and its K calls
against oracle/adapter/inventory.json. It separately checks a discarded
result edit against the same source gate and runs one linked bypass.
Evidence lists the methods and the number rejected. The gate detects
changes to the reviewed bodies. A matching digest alone cannot show a
method was exercised on every path.
