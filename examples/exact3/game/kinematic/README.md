# game/kinematic in Laser K

Experimental interface at Exact3 fa6a2bcc. Run ./check.sh in this directory for verification and ./check.sh bench for paired samples. See coverage.csv for implemented paths. The table names the implementation or the remaining Rust boundary for each public item. A failed call discards unpublished scratch. Ordinary refusals retain their reported progress.

## Ownership

- **lib** K controls revisions, work counters, feature flags and checkpoint policy. Core holds world resources and dispatches hooks.
- **character** K controls walk decisions and motion. Collide supplies query results. Core publishes poses and saved anchors.
- **touching** K orders pairs and determines contact changes. Core holds the saved paged map. Source handles remain opaque.
- **refusal** K writes codes, typed argument words and messages. Rust raises the panic.

## Interface

The owner of each row is specified by its module above. Public fields and cases travel with the enclosing type. Rust reexports share the original row.

| Module | Rust item | K name or boundary |
|---|---|---|
| lib | touching | module touching |
| lib | Body | Core Body column, kin_components, kin_components, kin_components, kin_reach and kin_body_placement |
| lib | Riding | Core Riding column, kin_components, kin_ride_motion and kin_keep |
| lib | Limits | Rust const bounds and kin_register |
| lib | register | kin_register |
| lib | Kinematic | Core capability with kin_create, kin_checkpoint, kin_rewind and kin_load |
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
| character | walk | kin_walk_new, kin_mover, kin_walk, kin_slide, kin_leave, kin_support, kin_step and kin_keep |
| character | walk_against | kin_walk with host Source |
| character | walk_among | kin_walk with host Source slice |
| character | walk_each | kin_motion_rows and kin_walk_each plus host dispatch to walk |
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
| touching | update | kin_update, kin_unique, kin_range, kin_query, kin_changes, kin_limit, kin_pages and kin_edit |
| touching | update_with | update plus kin_rank, kin_find_seen, kin_observed and kin_sensing, host Changes dispatch |
| lib | Limits::{PAIRS,BODIES,RIDING}, list, Capability::{name,checkpoint,restore,save,load,checkpoint_cost,as_any,as_any_mut} | kin_create, kin_name, kin_checkpoint, kin_rewind, kin_load and kin_checkpoint_cost with Core storage, list and type erasure |
| touching | PagedResource::{paged_hash,paged_difference}, Data | kin_diff, kin_pair_text, kin_pair_bytes and kin_map_entry over Core pages |
| examples | kinematic_bench | bench_constants.lsrk, kin_bench_setup, kin_bench_query, kin_run, kin_median and kin_timing |
| examples | kinematic_digest, kinematic_digest_wasm | kin_script, kin_digest, kin_print and kinematic_digest |

## Reproduction

Set `LASER`, `LASER_LEAN_CHECK`, `LASER_CACHE_DIR` and `CARGO_TARGET_DIR` to the compiler, checker and writable cache and build directories. Set `RUST_TREE` to the pinned Exact3 root for the checks and timing run. The harness resolves revisions from the environment, then the coordinator’s pin files or Git. It links the Rust oracle against the artifacts reported by the current Cargo build. For an archive outside that environment set `LASER_PIN` and `RUST_PIN` to the build commits. It verifies `rustc --version` against 1.100.1. The harness also records the executable hash. Use the workspace Rust toolchain, cached Cargo dependencies, Python 3, Node, clang and ar. On macOS the harness checks the inherited or active SDK for compatibility with the pinned linker, then looks for a compatible installed SDK if needed.

- `./check.sh build` joins the committed files listed in `modules`, verifies both targets with Lean and builds the native ABI and freestanding Wasm without reading Rust.
- `./check.sh` runs the stock crate tests, records Rust vectors, checks optimized, sanitizer and Pilot results, runs Wasm and rejects seeded mutations. It runs the original tests and one dependent in a separate Cargo workspace under `$CARGO_TARGET_DIR/exact3/kinematic`. It checks the regenerated Rust vectors against the committed fixture and writes `evidence.json` and `vectors.txt` under `$CARGO_TARGET_DIR/exact3/kinematic`. The tracked files are read-only inputs.
- `./check.sh replay` replays the committed vectors and private checks in all three native arms. For the changed file the command was `kmutate refusal.lsrk --root . --max 40 --jobs 2 --fast "K_FOCUS=1 ./check.sh mutant" --run "./check.sh mutant"`. The fast stage selects that file’s cases. The second stage checks all committed cases. `oracle/sweep.json` records current input hashes. The remaining rows of `oracle/kmutate.tsv` carry their own historical pins. See `mutation-survivors.tsv` for equivalences.
- For the compile-time Grid and Limits constants use `kmutate bench_constants.lsrk --root . --max 40 --jobs 2 --fast "python3 oracle/constant_check.py" --run "python3 oracle/constant_check.py"`. The check executes the actual binding and compares each value against the pinned Rust declaration.
- `./check.sh bench` checks paired checksums and writes timing and process memory samples to `$CARGO_TARGET_DIR/exact3/kinematic/bench.txt`.

The oracle contains 1,633 source lines and the adapter contains 1,458 more, counting Python, Rust, JavaScript and K under `oracle/`. These counts exclude fixtures, logs, generated bindings and vendor snapshots. None of this scaffolding contributes to the port.

The overlay checks the original tests byte for byte and records successful K calls by test thread and function. The test rows describe native execution. A trace shows which cases reached K and which functions ran across each suite. It cannot establish that every assertion depends on K. See `research.md` for the scope of the standalone comparisons and the mixed services.

The replay compares arithmetic NaNs by class. Every other numeric result is checked bit for bit, including signed zeros and the full f64 benchmark median. Raw placement and refusal payloads preserve NaN bits. The slope cosine uses the shared Game Math dependency, matching the Rust call to `math::cos` backed by software libm.

## Recorded scope

K sorts complete hit records with raw ordering keys. It applies the stable motion permutation in place, gathers contact candidates, writes the pair count and keeps a KinMark through restore. The host owns the World and resource handles. K drives all 9,000 timed queries and emits the three timing lines. The benchmark uses a host clock and stdout.

Laser `3214567e49a7c269f30b969994aa3e2fde1541a2`, `rustc 1.100.1 (20ddd0171 2026-11-25)` and Exact3 `fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f` ran on macOS-27.2.1-arm64-arm-64bit. All 133 comparisons ran on optimized native, ASan/UBSan, Pilot and Node Wasm. The generated native comparison checked 9,000,000 input/function pairs.

The native harness requires 3,074 test and function pairs in `oracle/adapter/calls.json`. The original tests reached 86 of 115 local exports. Supplemental checks and examples exercise the remainder. The harness corrupts eight individual results and checks the observable failure. The delivery probe also corrupts the E0320 float mask. The audit response is in [AUDIT-RESPONSE.md](AUDIT-RESPONSE.md).

The following files retain a Rust boundary.

- `src/character.rs` — K sorts complete hit rows and moves motion payloads stably in place. Rust lends initialized row storage, derives Data for Character, reads World change marks and dispatches open Collide and Source callbacks.
- `src/lib.rs` — K owns KinMark through save and restore, configuration, seeds, counters, revision flags and Body/Riding encoding. Rust retains Core map and Any handles, component_schema decode and migration, and the Limits const bound.
- `src/touching.rs` — K gathers sorted unique candidates, encodes pair counts and keys and directs deltas and publication. Core still owns PagedMap, changes, Rc source snapshots, key decode and the Data schema for Pair and Touching.

### Return paths

The harness checks the generated consumers against the reviewed sources in `oracle/adapter/consumers.json`. The source checks rejected both restoring the stock body and retaining the K call before returning the stock body in 55 changed methods with matching Rust names and occurrence counts. These variants stop before Rust typechecking. Extra helpers and methods with changed multiplicity have no individual stock substitution. The complete generated modules are still checked.

In a fresh test process for each of 115 local bindings reached by the original tests, supplemental tests and examples, the wrapper calls K, traces success and replaces the returned value with an error. Each run must fail the selected test or example with that error. The separate value controls alter successful results and check specific Rust assertions. The evidence lists these three checks separately.
