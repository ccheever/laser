# Starter 2D

| Rust | K | Owner |
|---|---|---|
| IDENTITY (logic, content), SEED, REACH, GLIDE | ST_LOGIC, ST_CONTENT, ST_SEED, ST_REACH, ST_GLIDE | K constants |
| Args (paused, stride), Default | st_default | K sets initial arguments. Engine stores them and implements pause. |
| Marker (at, target), Arrived (at), list | st_setup, st_tick, st_register | K computes saved state and message emission. World persists components and messages. |
| TheGame, Game::Args, registration, setup, tick | st_register, st_setup, st_tick | K sets game rules, actions, component writes and transforms. Core provides entity access. |
| Game::view | st_view | K specifies the camera, instances, shapes and puck. Host submits looks for each view. |
| WebGame::producers, identity, web export | st_producers, st_identity | K chooses the atlas, shapes and logic id. Web binds the shell. |
| bindings | st_binding | K selects action and key pairs. Native registers them. |
| main | st_window | K specifies window options. Native owns the event loop. |
| examples/drive and examples/schema main | st_drive, st_schema | K selects the drive entry and schema seed. Scenario and web own I/O. |

Benchmark held direction ticks with alternating stops. There is no downstream package in the pinned workspace.

Run `./check.sh` with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR and RUST_TREE set. Use `./check.sh bench` for alternating optimized pairs with matching outputs. Report raw wall time and process peak RSS without a parity claim. A trap discards unpublished work.
