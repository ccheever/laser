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
| Refusal probe setup, tick, present | gwf_setup_fault, gwf_probe_tick, gwf_look | K selects column and look failures and emits the overflow panic. Rust owns the world and renderer. |
| kept | game/web/store/gws_resume | Reexports fixture plus resume_live. |
| schema, schema/body | gwf_schema, gwf_insert and game/web/page.lsrk, names.lsrk | K selects seed and compact maps. Host lends shapes, prints or panics. |

## Reproduction

Set RUST_TREE to the pinned Exact3 root and use the coordinator environment for LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR and CARGO_TARGET_DIR. Run `./check.sh` or `./check.sh bench`. See coverage.csv for verified scope.

## Audit trail

Use the pinned rustc and export K_PIN and EXACT3_PIN. Cargo runs offline and locked. The default check writes evidence.json under `$CARGO_TARGET_DIR/tiny/fixture`. Use `./check.sh build` for the main K library without a Rust tree. The benchmark writes bench.txt in the same target directory. Round zero warms up. The rotating controls and K run share one RSS peak.

39 K cases passed on each of optimized native, ASan/UBSan, Pilot and Wasm (32 vectors and 4 slots and 3 dispatch). Lean approved 387 of 605 sites, leaving 218 residual checks. The check rejected 13 directed Wasm edits.

The native sensitivity check verified 9 controls in oracle/entries.txt. Each generated control binary selects a single change per process. Perturbing the K result must change the comparison. The Rust substitute must restore agreement. This measures the listed local sites and excludes upstream implementation calls.

The separate seed 1 sweeps rejected 24 of 24 mutations. See AUDIT-RESPONSE.md for the verified inputs and test categories. The shared driver is in game/web/store/oracle. To repeat the main sweep, export TINY_DRIVER as the absolute path of that run.py. Use `kmutate fixture.lsrk --root . --fast './check.sh mutant' --run './check.sh replay' --max 8 --seed 1 --jobs 1`. For registry.lsrk the two commands are `python3 -B oracle/slot_replay.py` and `python3 -B oracle/registry.py`. For dispatch.lsrk use `python3 -B oracle/dispatch.py fast` and `python3 -B oracle/dispatch.py test`.

Scaffolding includes 496 local Rust adapter lines, 435 other harness and benchmark lines, 533 K test and vector lines, and 18 shell lines. The shared harness adds 527 lines counted once under game/web/store. These and generated bindings are excluded from implementation counts.
