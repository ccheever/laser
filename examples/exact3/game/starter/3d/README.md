# game/starter/3d in Laser K

This experimental port is partial. The table covers the public Rust surface. See [coverage.csv](coverage.csv) for the highest evidence rung of each file.

| Rust interface | K counterpart | Ownership |
|---|---|---|
| IDENTITY, SEED, REACH, GLIDE, Args.default | Rust identity, ct_launch, CT_REACH, CT_GLIDE, ct_default | immutable configuration |
| Mood.next, lighting, look, SkyMood, MoodChanged | ct_next, ct_preset | world owns resource and emitted journal |
| Rover, Arrived, components list | ct_tick and ct_registration | world lends rover and receives edits and events |
| Courtyard, TheGame, Game.registration, setup, tick, present, view | ct_setup, ct_turn, ct_draw, ct_rover_draw, ct_scene, ct_camera, ct_glow, ct_emission, ct_view | K selects actions, world stores components and renderer consumes instances |
| solids, WebGame.renderer, producers, identity, wasm export | ct_shape, ct_material, ct_quality | render backend owns buffers |
| bindings, main, drive, schema | ct_launch and Rust drive_program | host runs requested game or tool |

K edits a four-integer rover loan and returns an action for each step. The game world owns entity identity, action lookup, journal publication and resource storage. K supplies geometry, materials and ordered placements, including the per-rover draw. The Rust host registers components, turns the requests into renderer objects and calls lighting, post, native and web APIs. The drive program is a generic Rust call with no separate K implementation. The starter has no Cargo dependent.

## Running

Load the pinned port environment and export RUST_TREE pointing at the Exact3 root. Run these commands from this directory. The harness writes build products under CARGO_TARGET_DIR and leaves the reference tree alone.

| Command | Purpose |
|---|---|
| `./check.sh` | Verify Lean, require exact reference vectors, run all three test builds, run wasm32 in Node, seed faults and run the adapter. Record evidence.json. |
| `./check.sh k-only` | Build and replay the committed vectors without a Rust tree. |
| `./check.sh harvest` | Refresh committed vectors from Rust and run the checks. |
| `./check.sh bench` | Print seven paired measurements and refresh baseline.json. |

The harness has 777 lines of Rust, Python and JavaScript, including 298 Rust lines. The adapter has 175 additional lines including its installation scripts. The committed vectors and contract probes occupy 924 lines. These counts exclude generated bindings. None count as ported code.

CtTurn embeds the rover fields in fields.lsrk. The World adapter loans those fields to ct_turn. K merges input, advances mood and publishes the updated rover. The launcher gets its constant title from K at build time.

CtDraw holds the global presentation cursor and requests solids, emission or a local lamp. The per-rover request uses its own query and can run when the engine skips the global scope.

Generated terrain, exposure and lamp calculations compare exact f32 bits including signed zero. Arithmetic NaNs compare by class under WORKAROUNDS R4. Copying an emission channel preserves all bits including the payload of a NaN.

## Audit checks

See [AUDIT-RESPONSE.md](AUDIT-RESPONSE.md) for the rerun and limits. The full check verifies the installed Rust bodies against oracle/entries.json and compiles one bypass per entry. After changing an adapter, review each changed body before updating its SHA-256 digest. The behavioral comparisons run independently. Use `./check.sh replay` for the committed K vectors alone. On macOS without Metal the default check announces the skipped Rust comparison and runs the K stages without replacing the integration evidence.
