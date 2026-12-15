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

`st_tick` takes the first marker, the stride and both held and pressed flags. Bits 0, 1 and 2 request marker, transform and message writes. A short output returns 8 before writing. The engine still supplies the world query, pause, typed component list, view submission, static string names, and command-line and web runtimes. The adapter translates the twelve finite view commands and binding IDs to that API. It does not calculate motion, geometry, placement or colour.

## Reproduction and scaffolding

Point RUST_TREE at the pinned Exact3 root and use a dedicated CARGO_TARGET_DIR. The driver replaces its scratch copy in CARGO_TARGET_DIR/ports/game. It reads the game lockfile and needs the offline registry, Rust 1.100.1, Python 3, Node, clang and llvm-ar. The release shell check also needs the wasm32-unknown-unknown Rust target and a Wasm-capable clang beside llvm-ar. The native reload test uses Bun 1.4.5. A scratch Cargo launcher adds --offline --locked to the consumer build. The benchmark uses macOS /usr/bin/time -l. The compiler pin comes from KPORT/compiler-pin, LASER_PIN or the Git revision of the compiler checkout. The Rust pin comes from EXACT3_PIN or the reference checkout. Evidence also records the actual rustc version and compiler binary SHA-256.

The Rust oracle has 203 lines and the Rust adapter has 255 lines including declarations and comments. The benchmark adds 22 Rust lines. The shell, Python and Node drivers use 319 lines. Handwritten K test helpers use 10 lines. Generated vectors, bindings, unchanged vendor files and all scaffolding are excluded from coverage.

## Mutation audit

Run from the crate directory with the same environment and an existing Cargo target directory. The driver reads the join manifest and committed vectors in each copy. It checks duplicate declarations before testing the joined suite. Raw results are in `oracle/kmutate-*.tsv`.

```sh
kmutate game.lsrk --root . --seed 1 --max 40 --timeout 45 --run 'python3 -B oracle/replay.py'
```
