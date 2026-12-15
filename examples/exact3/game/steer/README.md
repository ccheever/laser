# exact-game-steer in Laser K

K validates scalar and geometry inputs, computes all direct steering modes, advances the path cursor, reduces blends and selects and combines neighbours. Direct calls lend 22 words and receive seven velocity and quaternion words. A school reduction uses ten u64 words and a blend uses sixteen. K selects in distance order before sorting the surviving indices. Plane codes 0, 1 and 2 mean spatial, XY and XZ. The debug fault number follows Rust declaration order.

Rust supplies the public const builders, random calls, error delivery, pose column and query view. It retains the result and projection buffers, applies the selected permutation and calls spatial search. The digest example still opens a Rust Game and Sim. Both native and wasm32 hosts run the 600-tick example. K supplies the seed and tick count, hashes each tick and formats the native output. The Wasm game links the freestanding C emitted for the K ABI. The separate compiler-built Wasm suite runs the differential vectors.

## Reproduction

Set `LASER` and `LASER_LEAN_CHECK` to the pinned compiler and verifier. Export writable absolute scratch directories for `CARGO_TARGET_DIR` and `LASER_CACHE_DIR`. Set `RUSTUP_TOOLCHAIN=1.100.1` and point `RUST_TREE` to the pinned Exact3 checkout. For unpacked sources supply `EXACT3_PIN` and for a standalone compiler supply `K_PIN`, or use the corresponding pin files under `KPORT`. The check uses Python 3, Node, Clang, llvm-ar and offline locked Cargo dependencies. The mixed example also requires the wasm32-unknown-unknown Rust target and a Clang with the Wasm backend. Select an SDK through the environment if your toolchain requires one.

Run `./check.sh` here. It compares freshly harvested Rust vectors with the committed corpus, verifies native64 and wasm32 with Lean, runs optimized native, sanitizer, Pilot and Wasm replays, rejects the fixed mutations and checks the local and dependent Rust suites in a scratch overlay. `./check.sh bench` measures 11 paired samples and joint peak RSS. `./check.sh harvest` writes candidate vectors for review. Outputs including `evidence.json`, `bench.txt` and `vectors.txt` go under `${PORT_WORK:-$CARGO_TARGET_DIR/exact3}/steer/`. Review and copy published results explicitly. `env -u RUST_TREE ./check.sh build` builds both K targets without a Rust checkout.

The oracle and check driver contain 1024 physical lines and the adapter contains 455. These counts exclude generated vectors, bindings, mutation data, measurements and vendor files. No scaffolding counts as ported code. See [coverage](coverage.csv), [evidence](evidence.json) and [research](research.md).

## Mutation replay

With the tool environment exported and `TMPDIR` in scratch, run `kmutate FILE.lsrk --root "$PWD" --run './check.sh wasm-replay'` here. Each copy joins its own modules and executes the committed corpus and private cases under Node. Its output stays in `.replay` under the copy. Sampled files were `behaviours.lsrk`, `blend.lsrk`, `digest.lsrk`, `dispatch.lsrk`, `lib.lsrk`, `motion.lsrk`, `refusal.lsrk`, `school.lsrk`. The [sample log](oracle/kmutate.tsv) gives the original line, change, outcome and follow-up test or [equivalence argument](mutation-survivors.tsv). Lines refer to the sampled revision. The equivalence file also retains earlier findings.

The receipt and panic payload helpers and st_plane_normal have direct replay evidence at rung 2. Rust retains Plane::normal in const contexts.

## Interface

The last column describes the owner. An entry marked host remains in the original package. Re-exports share the defining row. The planned name is retained for each missing operation. Input loans end on return. A trap discards unpublished output and leaves the charge unknown.

| Rust item | K implementation or outstanding target | State and publication |
|---|---|---|
| behaviours · `seek` | `st_seek` | Caller lends path, samples and candidates, K returns steer and cursor |
| behaviours · `arrive` | `st_seek + st_radial` | Caller lends path, samples and candidates, K returns steer and cursor |
| behaviours · `flee` | `st_chase` | Caller lends path, samples and candidates, K returns steer and cursor |
| behaviours · `pursue` | `st_chase` | Caller lends path, samples and candidates, K returns steer and cursor |
| behaviours · `evade` | `st_chase` | Caller lends path, samples and candidates, K returns steer and cursor |
| behaviours · `wander` | `st_random_request + st_wander` | Caller lends path, samples and candidates, K returns steer and cursor |
| behaviours · `follow` | `st_waypoint + st_follow` | Caller lends path, samples and candidates, K returns steer and cursor |
| behaviours · `avoid` | `st_avoid` | Caller lends path, samples and candidates, K returns steer and cursor |
| behaviours · `blend_weighted` | `st_candidate + st_blend` | Caller lends path, samples and candidates, K returns steer and cursor |
| behaviours · `blend_priority` | `st_candidate + st_blend` | Caller lends path, samples and candidates, K returns steer and cursor |
| lib · `Steer` | `StSteer` | Caller owns limits, pose and returned steering |
| lib · `Steer::ZERO` | `st_still with identity` | Caller owns limits, pose and returned steering |
| lib · `Steer::new` | `StSteer` | Caller owns limits, pose and returned steering |
| lib · `Plane` | `st_project plane code` | Caller owns limits, pose and returned steering |
| lib · `Plane::normal` | `st_plane_normal` (replay only) | Rust retains the const method |
| lib · `Plane::forward` | `st_plane_forward` | Caller owns limits, pose and returned steering |
| lib · `Fault` | `StLimits.fault` | Caller owns limits, pose and returned steering |
| lib · `Limits` | `StLimits` | Caller owns limits, pose and returned steering |
| lib · `Limits::new` | `st_limits + st_limits_new` | Caller owns limits, pose and returned steering |
| lib · `Limits::in_plane` | Host, planned `st_limits_in_plane` | Rust retains this interface and its storage |
| lib · `Limits::with_plane` | Host, planned `st_limits_with_plane` | Rust retains this interface and its storage |
| lib · `Limits::max_speed` | `StLimits.speed` | Caller owns limits, pose and returned steering |
| lib · `Limits::turn_rate` | `StLimits.rate` | Caller owns limits, pose and returned steering |
| lib · `Limits::plane` | `StLimits.plane` | Caller owns limits, pose and returned steering |
| lib · `Limits::hz` | `st_limits_dt input` | Caller owns limits, pose and returned steering |
| lib · `Limits::dt` | `st_limits_dt` | Caller owns limits, pose and returned steering |
| lib · `Limits::seeded` | Host, planned `st_limits_seeded` | Rust retains this interface and its storage |
| motion · `UNIT_TOLERANCE` | `ST_TOL` | Motion call owns projected and widened intermediates |
| school · `SchoolScratch` | `st_selection and st_neighbour scratch` | K owns reduction. Rust retains spatial and pose storage |
| school · `SchoolScratch::new` | Host, planned `st_school_scratch_new` | Rust retains this interface and its storage |
| school · `SchoolRule` | `st_neighbour and st_school_direction inputs` | K owns reduction. Rust retains spatial and pose storage |
| school · `SchoolRule::new` | Host, planned `st_school_rule_new` | Rust retains this interface and its storage |
| school · `SchoolRule::with_separation` | Host, planned `st_school_rule_with_separation` | Rust retains this interface and its storage |
| school · `SchoolRule::with_weights` | Host, planned `st_school_rule_with_weights` | Rust retains this interface and its storage |
| school · `SchoolRule::with_filter` | Host, planned `st_school_rule_with_filter` | Rust retains this interface and its storage |
| school · `SchoolWork` | `st_selection count` | K owns reduction. Rust retains spatial and pose storage |
| school · `school_each` | `st_school_plan + st_slot + st_selection + st_neighbour + st_school_direction` | K owns reduction. Rust retains spatial and pose storage |
| school · `school_each_buffered` | `st_school_plan + st_slot + st_selection + st_neighbour + st_school_direction` | K owns reduction. Rust retains spatial and pose storage |
| school · `school_each_counted` | `st_school_plan + st_slot + st_selection + st_neighbour + st_school_direction` | K owns reduction. Rust retains spatial and pose storage |
| examples · `steer_digest` | `st_demo + st_digest_tick + st_print_digest` | Rust runs the fixture and writes bytes |
| examples · `steer_digest_wasm` | `st_demo + st_digest_tick` | Rust runs the fixture and exports the result |

## Delivery wire format

`st_receipt` writes tagged arguments into a caller-owned byte slice. The input is a preorder sequence with a root marker, five-byte codes, nested markers, eight-byte numeric slots and length-prefixed text. Text passes through the vendored data UTF-8 check. A return of u32::MAX discards the unpublished bytes. This writer has direct differential evidence. The overlay retains Rust panic payloads and caller tracking.

K selects `st_debug_mask` and assembles 18 templates with `st_message`. Rust formats individual tokens and delivers the typed panic.
