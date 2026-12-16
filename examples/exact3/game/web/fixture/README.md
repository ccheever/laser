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

## Audit trail

Run from this directory with the pinned rustc and K_PIN and EXACT3_PIN exported. The shared driver in game/web/store/oracle uses offline locked Cargo. The default check writes evidence.json to `$CARGO_TARGET_DIR/tiny/fixture/`. The file here is the recorded run. Use `./check.sh build` for the standalone K builds without a Rust tree. The bench command writes bench.txt beside the new evidence. Round zero warms up. Each later round compares two Rust timings with one K timing and checks the sum. RSS is a combined peak.

30 cases passed on optimized native, ASan/UBSan, Pilot and Wasm. Lean approved 367 of 566 sites with 199 residual. The default check refused 10 directed Wasm edits. The separate seed 1 kmutate run refused 7 of 8 edits. See oracle/mutations.tsv for outcomes. Equivalent survivors are explained in mutation-survivors.tsv.

To repeat the separate campaign, set TINY_DRIVER to the absolute path of game/web/store/oracle/run.py under examples/exact3 and export it before running the command. The driver compares each temporary copy with the committed answers in Wasm.

`kmutate fixture.lsrk --root . --run './check.sh mutant' --seed 1 --max 8`

Scaffolding comprises 450 local Rust adapter lines, 185 other local harness and benchmark lines, 440 generated K vector lines and 4 check script lines. The shared runner, Wasm replay and timing loop add 271 lines counted once under game/web/store. These and generated ABI bindings receive no implementation credit.
