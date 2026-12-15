# Starter 2D

| Rust | K | Owner |
|---|---|---|
| IDENTITY (logic, content), SEED, REACH, GLIDE | ST_LOGIC, ST_CONTENT, ST_SEED, ST_REACH, ST_GLIDE | K constants |
| Args (paused, stride), Default | st_default, st_paused | K sets initial arguments. Engine stores them and implements pause. |
| Marker (at, target), Arrived (at), list | st_setup, st_tick, st_register, st_list | K computes saved state and message emission. World persists components and messages. |
| TheGame, Game::Args, registration, setup, tick | st_register, st_setup, st_tick | K sets game rules, actions, component writes and transforms. Core provides entity access. |
| Game::view | st_camera, st_view | K specifies the camera, instances, shapes and puck. Host submits looks for each view. |
| WebGame::producers, identity, web export | st_producers, st_identity | K chooses the atlas, shapes and logic id. Web binds the shell. |
| bindings | st_binding | K selects action and key pairs. Native registers them. |
| main | st_window | K specifies window options. Native owns the event loop. |
| examples/drive and examples/schema main | st_drive, st_schema | K selects the drive entry and schema seed. Scenario and web own I/O. |

Benchmark held direction ticks with alternating stops. There is no downstream Rust package in the pinned workspace.

A trap discards unpublished work.

`st_tick` takes the first marker, the stride and both held and pressed flags. Bits 0, 1 and 2 request marker, transform and message writes. A short output returns 8 before writing. The engine still supplies the world query, pause, typed component list, view submission, static string names, and command-line and web runtimes. The adapter translates the twelve finite view commands and binding IDs to that API. It does not calculate motion, geometry, placement or colour.

## Reproduction and scaffolding

Use the environment’s LASER, LASER_LEAN_CHECK and K_PIN or LASER_PIN. Set RUST_TREE to the pinned Exact3 root and EXACT3_PIN to its revision for an unpacked source tree. The full check accepts EXACT3_BASE as the reference fallback. It records the active compiler pin, binary SHA-256 and rustc version. The runner needs Python 3.9+, Node, clang, an archiver and the offline registry for the reference toolchain. CC and LLVM_AR can override native tools. The release web check needs the wasm32-unknown-unknown target and a clang that can emit Wasm. Set WASM_CC to override discovery. The native reload test uses the Bun version pinned by Exact3. A scratch Cargo launcher adds --offline --locked to the unmodified consumer build.

Use a dedicated CARGO_TARGET_DIR. With none set the driver creates a temporary target and prints its location. The working game copy under audit-ports/game is replaced between runs. Files generated for this crate go under `$CARGO_TARGET_DIR/audit-ports/exact-game-starter-2d/`. The source tree remains unchanged. The checked-in evidence, oracle/k-only.json and bench.json are copies of completed scratch runs.

- `./check.sh` verifies K, runs native and Wasm checks, compares a fresh Rust harvest with the committed vectors, runs the mutation checks and integrates the adapter. It writes scratch evidence.json.
- `./check.sh k-only` builds and runs the K suite and Wasm smoke test with no Rust tree. It writes k-only.json.
- `./check.sh harvest` regenerates only scratch vectors.lsrk for inspection.
- `./check.sh bench` writes seven alternating release pairs to scratch bench.json. The workload records elapsed nanoseconds. The driver uses wait4 for each child and converts Linux KiB to bytes. On macOS the value already counts bytes.

Compare arithmetic NaNs by class. No test treats a computed NaN payload as a bit oracle. Finite output bits, signed zeros and serialized bytes must match exactly.

st_tick returns 8 for a short destination. A malformed saved marker can overflow either the requested target or the distance to it. K checks those operations in i64 and returns 16 or 32 before any write; the adapter invokes the corresponding Rust arithmetic check in the compiled profile so checked builds panic identically and unchecked builds retry through `st_tick_release`, where K wraps each operation before clamping. Tests cover both signed extrema across debug, workspace release and unchecked release profiles, exact and overflowing deltas, refusal precedence, glide and reach boundaries and the camera floor.

The Rust oracle and auxiliary tests use 284 lines. The Rust adapter uses 278 lines. The benchmark adds 22 Rust lines. The shell, Python and Node drivers use 437 lines. Handwritten K test helpers use 46 lines. Scaffolding, bindings, generated vectors and vendor files are excluded from coverage.

The Wasm build needs wasm-ld on PATH or in the active Rust toolchain’s gcc-ld directory. The full check also compares all three Cargo overflow profiles (`saved_markers`) and bypasses `st_tick` in a separate scratch test after the normal runs. A compilation error cannot satisfy that negative control. The failing test names are recorded in evidence.json under skip_k. See [the audit response](AUDIT-RESPONSE.md) for the new checks.

## Mutation audit

Run from the crate directory. The replay driver joins the copy under test with its own committed vectors. See `oracle/kmutate-*.tsv` for individual outcomes.

```sh
kmutate game.lsrk --root . --seed 1 --max 40 --timeout 45 --run 'python3 -B oracle/replay.py'
```
