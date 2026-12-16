# game/web/fixture in Laser K

K owns fixture policy and text output. The simulation owns world state, inputs, producer registration and the receipt. Rust loans the first body coordinate and two pointer words. The web session guards panics and releases healthy sessions.

## Interface

| Rust item | K counterpart or boundary | State and effects |
|---|---|---|
| Args, Receipt, IDENTITY | GwfArgs, GwfReceipt, gwf_identity | Local interactive Drift projection. |
| Drift, Game::Args, registration, setup, present, view | gwf_setup and interactive Drift | The dependency supplies the typed world callbacks. |
| Game::tick | gwf_tick, gwf_panic | K orders invalid-atlas and tick probes before dispatch. |
| WebGame::producers, identity, inspect | gwf_identity, gwf_inspect | Renderer holds sprites and meshes. K emits native and delivery forms. |
| export!(Drift) | game/web/exports.lsrk and session.lsrk | Web owns session_new, session_free, make, load, allocate, set_capabilities, attach, resize, detach, stamp, input, advance, clock, report, hash, save, state, next_tick, panicked, message, message_len, output, output_len, output_arena_len, output_staged, live, frame, rebuild and conditional adoption, fork, save, reconciliation and proof exports. |
| kept | game/web/store/gws_resume | Reexports fixture plus resume_live. |
| schema, schema/body | gwf_schema and game/web/page.lsrk, names.lsrk | K selects seed and compact maps. Host lends shapes, prints or panics. |

## Reproduction

Set RUST_TREE to the pinned Exact3 root and use the coordinator environment for LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR and CARGO_TARGET_DIR. Run `./check.sh` or `./check.sh bench`. See coverage.csv for verified scope.
