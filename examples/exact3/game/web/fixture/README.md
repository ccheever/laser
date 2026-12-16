# game/web/fixture in Laser K

K owns fixture policy and text output. The simulation owns world state, inputs, producer registration and the receipt. Rust loans the first body coordinate and two pointer words. The web session guards panics and releases healthy sessions.

## Interface

| Rust item | K counterpart or boundary | State and effects |
|---|---|---|
| Args, Receipt, IDENTITY | GwfArgs, GwfReceipt, gwf_identity | Local interactive Drift projection. |
| Drift, Game::Args, registration, setup, present, view | gwf_setup and interactive Drift | The dependency supplies the typed world callbacks. |
| Game::tick | gwf_tick_mode, gwf_tick, gwf_panic | K orders invalid-atlas and tick probes before dispatch. |
| WebGame::producers, identity, inspect | gwf_identity, gwf_inspect | Renderer holds sprites and meshes. K emits native and delivery forms. |
| export!(Drift) | game/web/exports.lsrk and session.lsrk | Web owns session_new, session_free, make, load, allocate, set_capabilities, attach, resize, detach, stamp, input, advance, clock, report, hash, save, state, next_tick, panicked, message, message_len, output, output_len, output_arena_len, output_staged, live, frame, rebuild and conditional adoption, fork, save, reconciliation and proof exports. |
| kept | game/web/store/gws_resume | Reexports fixture plus resume_live. |
| schema, schema/body | gwf_schema, gwf_insert and game/web/page.lsrk, names.lsrk | K selects seed and compact maps. Host lends shapes, prints or panics. |

## Reproduction

Set RUST_TREE to the pinned Exact3 root and use the coordinator environment for LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR and CARGO_TARGET_DIR. Run `./check.sh` or `./check.sh bench`. See coverage.csv for verified scope.

## Audit trail

Use the pinned rustc and export K_PIN and EXACT3_PIN. Cargo runs offline and locked. The default check writes evidence.json under `$CARGO_TARGET_DIR/tiny/fixture`. The committed file is the recorded run. The shared driver is in game/web/store/oracle. Use `./check.sh build` for the main K library without a Rust tree. The benchmark writes bench.txt in the same target directory. Round zero warms up. The rotating controls and K run share one RSS peak.

34 tests passed on each of optimized native, ASan/UBSan, Pilot and Wasm. Lean approved 380 of 595 sites, leaving 215 residual checks. The driver rejected 10 directed Wasm edits.

The native adapter controls cover 9 entries in oracle/entries.txt. The generator instruments calls in the local adapter sources and checks the list against that manifest. Each control build contains isolated alternatives selected one at a time in fresh processes. Perturbing the K result must change the comparison. Replacing the perturbed output with the Rust answer must then pass output comparison and fail that sensitivity requirement. These counts exclude calls wholly owned by upstream dependencies.

The separate seed 1 sweeps rejected 16 of 16 mutations. See oracle/mutation-inputs.json for the pin, inputs and counts. Set TINY_DRIVER to the absolute path of game/web/store/oracle/run.py under examples/exact3 and export it. From this directory repeat the main sweep with `kmutate fixture.lsrk --root . --run './check.sh mutant' --seed 1 --max 8`. The separate registry sweep uses registry.lsrk and `python3 -B oracle/registry.py`.

Scaffolding includes 455 local Rust adapter lines, 296 other harness and benchmark lines, 482 K test and vector lines, and 7 shell lines. The shared harness adds 447 lines counted once under game/web/store. These and generated bindings are excluded from implementation counts.
