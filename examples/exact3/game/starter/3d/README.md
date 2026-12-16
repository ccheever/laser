# game/starter/3d in Laser K

Interface plan. See coverage.csv for what runs today. Outstanding operations and their storage remain with Rust. Run ./check.sh with RUST_TREE pointing at Exact3 and the port tool environment loaded.

| Rust interface | K counterpart | Ownership |
|---|---|---|
| IDENTITY, SEED, REACH, GLIDE, Args.default | ct constants and ct_default | immutable configuration |
| Mood.next, lighting, look, SkyMood, MoodChanged | ct_next, ct_preset | world owns resource and emitted journal |
| Rover, Arrived, components list | ct_tick and registration | world lends rover and receives edits and events |
| Courtyard, TheGame, Game.registration, setup, tick, present, view | ct_setup, ct_tick, ct_scene, ct_view | K selects actions, world stores components and renderer consumes instances |
| solids, WebGame.renderer, producers, identity, wasm export | ct_shape, ct_material, ct_quality | render backend owns buffers |
| bindings, main, drive, schema | ct_launch | host runs requested game or tool |
