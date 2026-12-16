The first adapter run passed all nine original scenarios. Skipping K tick failed three. There is no dependent of the starter in this workspace. The one million mood benchmark includes the call boundary. Results vary substantially on this shared host.

The second adapter also takes geometry parameters, materials, scenery, lamp gain, the view pose and terrain samples from K. The ordered instance digest covers names, numeric ids, scale, translation and yaw. A Rust trace sink runs the original instance block, omitting the atmosphere effect, and a model sink receives the original shape arguments. Real materials are constructed for the catalog. A separate pair of real high and low render calls in the unchanged tests checks the producer stack. The drive, schema and held window invocations have matching stdout hashes. No pixel or real window comparison ran.

Vendor contains the original game/math graph through vector, including its data helpers. The game math is already a deterministic implementation in Rust. Exact comparisons use its own f32 results. The renderer, game/3d, post, core, web and native type registries remain Rust. Neither the engine's procedural mesh tessellation nor the web export macro has been replaced here.

The K view supplies list order, lens values, cascade count, shadow settings, contact strength and emission. The K adapter still asks the Rust engine to register the actual types. Short destination loans are now checked separately for the catalog, launch, light and camera entry points. A missing generic engine and post-processing interface prevents a standalone K launcher.

## Measurements

One million mood transitions, cycling all four input tags. The table gives medians of seven alternating optimized pairs with matching checksums. See baseline.json for raw samples. Linux process peak RSS includes startup and can reflect the parent high-water mark. It does not isolate heap allocation.

| Arm | Wall time in ms | Peak RSS in KiB |
|---|---:|---:|
| Rust | 1.910 | 18304 |
| K | 5.156 | 18304 |

## Fault injection

The full check runs the fixed edits in oracle/mutations.json. The separate kmutate runs in oracle/sweeps.tsv sampled each implementation file. No sample timed out. Use `kmutate FILE.lsrk --root . --run "python3 oracle/sweep.py FILE.lsrk"` to replay the relevant tests for one file. The sweep selects tests that reach that file and retains their transitive calls. See mutation-survivors.tsv for each equivalent edit.

| Source | Seeded | Refused | Equivalent |
|---|---:|---:|---:|
| game.lsrk | 40 | 38 | 2 |
| scene.lsrk | 40 | 38 | 2 |
| assets.lsrk | 40 | 40 | 0 |
| view.lsrk | 40 | 40 | 0 |
| launch.lsrk | 22 | 22 | 0 |
| instances.lsrk | 40 | 38 | 2 |
turn.lsrk had 38 refusals in 40 attempts. draw.lsrk had 36 refusals in 40 attempts. The original mutation observations used Laser 3214567e49a7c269f30b969994aa3e2fde1541a2.

The integrated run passed all 9 scenarios. Bypassing ct_turn failed 4. A separate generated comparison used 512 turns and 8,192 floating point cases including both zeros, both infinities, a subnormal and NaNs. Compare by bits except for NaN payloads, which are compared by class. The sweep checks invalid entry contracts separately from the 59 passing K and wasm tests. ABI observations detect an entirely missing entry during the observed run, without proving that every return value is used.

## Presentation scopes

The first CtDraw adapter depended on the global scope running before the rover query. Five tests failed with “the look `Solid` of Entity(Entity { index: 0, generation: 0 }) differs when every scope runs”. The engine reuses unchanged scopes. Issuing the rover request independently restores incremental equivalence. There are 57 global requests followed by a stop. The separate entity request supplies the rover shape and material.

The generated comparison now includes the two emissive solids and lamp gain across the 8,192 exposure cases. It checks both channel selections against arbitrary intermediate float bits as well. The K suite also tries short name, pose, glow and ID loans. The mutation sweep checks invalid cursor admission with a separate caller.

The final suite passed 61 K tests on each build including wasm32. All nine original scenarios passed with the adapter. The disabled tick control failed four cases. The drive, schema and held run hashes agreed. Five fixed K mutations were rejected. The four sampled edits that survived the draw sweep all grew private scratch arrays without changing any element in use.
