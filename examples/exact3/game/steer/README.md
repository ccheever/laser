# exact-game-steer in Laser K

K validates scalar and geometry inputs, computes all direct steering modes, advances the path cursor, reduces blends and selects and combines neighbours. Direct calls lend 22 words and receive seven velocity and quaternion words. A school reduction uses ten u64 words and a blend uses sixteen. K selects in distance order before sorting the surviving indices. Plane codes 0, 1 and 2 mean spatial, XY and XZ. The debug fault number follows Rust declaration order.

Rust supplies the public const builders, random calls, error delivery, pose column and query view. It retains the result and projection buffers, applies the selected permutation and calls spatial search. The digest example still opens a Rust Game and Sim. Both native and wasm32 hosts run the 600-tick example. K supplies the seed and tick count, hashes each tick and formats the native output. The Wasm game links the freestanding C emitted for the K ABI. The separate compiler-built Wasm suite runs the differential vectors.

## Reproduction

Use the pinned Laser and Lean tools in `LASER` and `LASER_LEAN_CHECK`. Set `K_PIN` to the compiler revision, `RUSTUP_TOOLCHAIN=1.100.1` and `RUST_TREE` to the pinned checkout. An unpacked Rust tree needs `EXACT3_PIN` or the `exact3-pin` file under `KPORT`. Use absolute scratch directories for `CARGO_TARGET_DIR`, `LASER_CACHE_DIR` and optionally `PORT_WORK`. If omitted, the check uses the environment's `EXACT3_BASE` for the reference and creates a temporary output directory when needed. Python 3, Node, Clang, llvm-ar and the locked offline Cargo dependencies must be available. Select any required SDK in the environment.

Run `./check.sh` here. It verifies the base snapshot, queries Cargo for the actual reference libraries, compares regenerated vectors, verifies both targets with Lean and runs optimized native, sanitizer, Pilot and Wasm replays. Without `wasm-ld` it records the skipped Laser link and omits Wasm replay counts. It runs the fixed mutations, compares local counts with the original suite on this host and runs the dependent through the K overlay. A separate negative control bypasses an adapter entry. A compilation error cannot satisfy that control. A Rust test must fail.

The steering example needs the Rust `wasm32-unknown-unknown` target and Clang Wasm support. The K shader definitions are committed in `definitions.lsrk`. When the Laser Wasm linker is available, the check regenerates them from the shared K expander and compares every byte. The mixed game digest is a separate Rust target using the K C ABI.

NaN results compare by class. Every other floating result compares by bits, including signed zero. Packed input words, hashes and diagnostic payloads retain their exact bytes. `env -u RUST_TREE ./check.sh build` needs no Exact3 sources. `./check.sh bench` records 11 paired samples with joint peak RSS. `./check.sh harvest` writes candidate Rust vectors. The scripts print the output directory, normally `${PORT_WORK:-$CARGO_TARGET_DIR/exact3}/steer/`. Copy reviewed evidence, vectors or timings explicitly. The scripts never refresh tracked files in place.

The oracle and check driver contain 1172 physical lines and the adapter contains 635. These counts exclude generated vectors, bindings, measurements, mutation data and vendor files. No scaffolding counts as ported code. See [coverage](coverage.csv), [evidence](evidence.json), [audit response](AUDIT-RESPONSE.md) and [research](research.md).

## Adapter verification

Before compilation, `oracle/adapter/witness.py` checks the installed source hashes and ordered K call sites against [the reviewed manifest](oracle/adapter/entries.json). Any intentional change to an installed body requires review of its exact text, ordered calls and SHA-256. The check also tries restoring original files and deleting each call in memory. Only the integration library records entry flags, using atomic stores and writing a trace on process exit. Every direct K target in the manifest must run in the positive integration stage. The separate bypass test contributes no hits. Evidence lists the targets as `integration.bindings.entered`. A hit establishes entry, without proving every caller or branch executed.

## Mutation replay

With the tool environment exported and `TMPDIR` in scratch, run `kmutate FILE.lsrk --root "$PWD" --run './check.sh wasm-replay'` here with `wasm-ld` installed. Each copy joins its own K and runs the committed vectors and private tests. A detached copy checks the base file manifest, while a full checkout also compares against the latest published snapshot. The [sample log](oracle/kmutate.tsv) gives the initial results and follow-up test or [equivalence argument](mutation-survivors.tsv). Line numbers refer to the sampled source. The equivalence file also retains earlier findings.

The receipt and payload helpers and `st_plane_normal` have direct replay evidence at rung 2. Rust retains the const method `Plane::normal`.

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
| school · `SchoolWork` | `st_work` | K owns reduction. Rust retains spatial and pose storage |
| school · `school_each` | `st_school_plan + st_slot + st_selection + st_scan + st_work + st_neighbour + st_school_direction` | K owns reduction. Rust retains spatial and pose storage |
| school · `school_each_buffered` | `st_school_plan + st_slot + st_selection + st_scan + st_work + st_neighbour + st_school_direction` | K owns reduction. Rust retains spatial and pose storage |
| school · `school_each_counted` | `st_school_plan + st_slot + st_selection + st_scan + st_work + st_neighbour + st_school_direction` | K owns reduction. Rust retains spatial and pose storage |
| examples · `steer_digest` | `st_demo + st_digest_tick + st_print_digest` | Rust runs the fixture and writes bytes |
| examples · `steer_digest_wasm` | `st_demo + st_digest_tick` | Rust runs the fixture and exports the result |

## Delivery wire format

`st_receipt` writes tagged arguments into a caller-owned byte slice. The input is a preorder sequence with a root marker, five-byte codes, nested markers, eight-byte numeric slots and length-prefixed text. Text passes through the vendored data UTF-8 check. A return of u32::MAX discards the unpublished bytes. This writer has direct differential evidence. The overlay retains Rust panic payloads and caller tracking.

K selects `st_debug_mask` and assembles 18 templates with `st_message`. Rust formats individual tokens and delivers the typed panic.
