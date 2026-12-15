# game/kinematic in Laser K

Experimental interface at Exact3 fa6a2bcc. Run ./check.sh in this directory for verification and ./check.sh bench for paired samples. See coverage.csv for implemented paths. The table names the implementation or the remaining Rust boundary for each public item. A failed call discards unpublished scratch. Ordinary refusals retain their reported progress.

## Ownership

- **lib** K controls revisions, work counters, feature flags and checkpoint policy. Core holds world resources and dispatches hooks.
- **character** K controls walk decisions and motion. Collide supplies query results. Core publishes poses and saved anchors.
- **touching** K orders pairs and determines contact changes. Core holds the saved paged map. Source handles remain opaque.
- **refusal** K selects walk refusal codes. Rust keeps arguments, formats messages and raises failures.

## Interface

The owner of each row is specified by its module above. Public fields and cases travel with the enclosing type. Rust reexports share the original row.

| Module | Rust item | K name or boundary |
|---|---|---|
| lib | touching | module touching |
| lib | Body | Core Body column, kin_reach and kin_body_placement |
| lib | Riding | Core Riding column, kin_carry and kin_anchor |
| lib | Limits | Rust const bounds and kin_register |
| lib | register | kin_register |
| lib | Kinematic | Core capability with kin_register, kin_restore and kin_load |
| lib | Work | KinWork, kin_work |
| lib | Seed | Rust discriminant, kin_has and kin_inject |
| lib | inject | kin_inject |
| lib | work | kin_work |
| lib | reset_work | kin_reset_work |
| character | OUT | four passes in kin_out and host loop |
| character | SLIDES | four passes in kin_slide |
| character | Character | KinCharacter |
| character | Character::new | kin_character_new |
| character | Character::in_plane | kin_character_in_plane |
| character | Walked | KinWalk plus host hit and ground identities |
| character | walk | kin_walk_new, kin_walk, kin_slide, kin_step |
| character | walk_against | kin_walk with host Source |
| character | walk_among | kin_walk with host Source slice |
| character | walk_each | kin_walk_each plus host dispatch to walk |
| touching | Pair | two u64 entity words |
| touching | Pair::of | kin_pair_of |
| touching | Touching | Core PagedMap plus K pair scratch |
| touching | Touching::pairs | Core ordered range iterator |
| touching | Touching::len | Core map length |
| touching | Touching::is_empty | Core map length |
| touching | Touching::contains | kin_pair_of and Core lookup |
| touching | Touching::written | Core page and row counters |
| touching | Touching::depth | Core tree depth |
| touching | derived_written | Core by-high map counters |
| touching | begin | Core resource creation |
| touching | observed | Rust observation list length |
| touching | update | kin_refresh, kin_pairing, kin_tested, kin_phase, kin_limit, kin_publish |
| touching | update_with | update plus kin_rank, kin_seen and kin_sensing, host Changes dispatch |
| lib | Limits::{PAIRS,BODIES,RIDING}, list, Capability::{name,checkpoint,restore,save,load,checkpoint_cost,as_any,as_any_mut} | kin_register, kin_restore, kin_load, Core owns list, revisions, storage, costs and type erasure |
| touching | PagedResource::{paged_hash,paged_difference}, Data | core paged storage and codecs |

## Reproduction

Set `LASER`, `LASER_LEAN_CHECK`, `LASER_CACHE_DIR` and `CARGO_TARGET_DIR` to the compiler, checker and writable cache and build directories. Set `RUST_TREE` to the pinned Exact3 root for the checks and timing run. The compiler revision in evidence defaults to dc92ac9b. Set `LASER_PIN` for another revision. The harness also records the executable hash. Use the workspace Rust toolchain, cached Cargo dependencies, Python 3, Node, clang and ar. On macOS an explicit `SDKROOT` overrides SDK detection.

- `./check.sh build` joins the committed files listed in `modules`, verifies both targets with Lean and builds the native ABI and freestanding Wasm without reading Rust.
- `./check.sh` runs the stock crate tests, records Rust vectors, checks optimized, sanitizer and Pilot results, runs Wasm and rejects seeded mutations. It runs the original tests and one dependent in a separate Cargo workspace under `$CARGO_TARGET_DIR/exact3/kinematic`. It rewrites `evidence.json` only after all checks pass.
- `./check.sh bench` checks paired checksums and writes raw timing and process memory samples to `oracle/bench.txt`.

The oracle contains 347 source lines and the adapter contains 357 more, counting Python, Rust, JavaScript and K under `oracle/`. These counts exclude fixtures, measurement logs, generated bindings and vendor snapshots. Neither count contributes to the port.

The overlay copies unchanged test files and checks their bytes. A thread-local observer records the first successful K call per named test thread. The test rows describe this native replay. A call proves entry into K for the case. It cannot show that every assertion depends on a replaced body. The three-arm vectors cover a smaller set. The original Rust surface and the partial rows in `coverage.csv` still matter.
