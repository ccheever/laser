# exact-web-bake in Laser K

Experimental port of the optional static publication evaluator. See
[coverage.csv](coverage.csv) for implemented scope. The table defines the
interface and intended ownership, including exports inside generated apps.
The crate has no Cargo dependents. The real process consumer is
exact-static-web through EXACT_WEB_BAKE.

| Rust interface | K counterpart | Ownership |
|---|---|---|
| MAX_VALUE_BYTES, MAX_MEMORY_BYTES | WB_VALUE, WB_MEMORY, wb_limit | K sets byte budgets and the private table limit |
| Refusal, id, detail, source | wb_refusal with UTF-8 id, detail, optional source slices | The caller owns bytes. K validates and writes a complete serialized value or reports failure |
| Refusal::new, Refusal::at | wb_new, wb_at | K constructs and replaces the optional source range. The Rust view owns returned strings |
| Refusal Debug and Serialize | wb_debug, wb_refusal, wb_fields | K writes Debug and JSON and instructs the Serde bridge on field order and omission |
| Work, Default, built, counts | wb_work, wb_built, wb_counts | One three-word bank per caller. K initializes, charges debug operations and publishes snapshots |
| Module, Module::compile | wb_admit, wb_compile | K gates the artifact and charges successful compilation. A module retains the validated program until all batches drop |
| Module::batch, Batch | wb_batch | Per-batch state owns the previous instance and first request, answer and source |
| Batch::evaluate | wb_request, wb_span, wb_evaluate, wb_replay, wb_step | K validates, schedules fresh execution, replay and releases. Only success publishes an answer |
| Batch::finish | wb_finish | Consume the last instance and outstanding first replay even on failure |
| selection::build (private module) | wb_project, wb_manifest, wb_build | K selects query arms and sequences cache publication under one artifact lock. The host performs process and file operations |
| main (binary) | wb_command, wb_build_args, wb_mode, wb_publish, wb_line | K controls usage, publication order and protocol framing. Host owns argv, streams and environment |
| wasm_abi::open, alloc, free, answer | wb_open, wb_alloc, wb_free, wb_give, wb_answer | The generated guest owns its data and transfers boxed spans. Callers release each returned buffer once |

Use fixed-width u32 offsets and u64 byte totals. Borrowed views expire at
return. An unexpected trap invalidates the whole unpublished operation.
Expected refusals remain values. See LLP 0041, Parallel handoff, and
LLP 0041.004, One decision before verification.

## Replacement boundary

The five implementation areas are local K files listed in coverage.csv. The K
library builds from these files and vendored K alone. Generated
bindings and native objects stay under CARGO_TARGET_DIR.

* The Work facade lends a bank to K. Refusal lends UTF-8 views. K
  determines lengths, option state, field selection and wire bytes.
  The facade owns Rust Strings, converts the three field numbers to
  static Serde keys, and invokes the caller's generic serializer.
* The engine is K: wasmparser 0.228's binary reader and validator with
  the features wasmi 2.0.5 enables (reader, decode, admit, module and
  the body pass of body.lsrk), wasmi's translation model for fuel and
  frame size (body.lsrk), and an executor with wasmi's traps, fuel,
  value-stack and call-depth limits (num, exec, interpreter). K owns
  decoding, every validation message, linking, execution, the batch's
  replay decisions and every error text. The host lends the program
  bytes, the index, an engine table, instance state and memory, and
  keeps the first request and reply until K asks to replay them. One
  text cannot be reproduced: wasmi's element-segment refusal names a
  process-global store counter (BLOCKERS.md, StoreId); K writes `?`.
* The selector reads Cargo JSON, projects the supported Rust syntax,
  hashes inputs, writes manifest bytes and controls cache steps. Rust
  locates paths, invokes Cargo, holds the lock and handles some errors.
  See [research.md](research.md) for syntax and dependency gaps.
* The publisher uses K for argument policy, app package, modes,
  publication steps, traces and wire framing. The host supplies
  streams, time, names in a BTreeSet, and real Contract, Plan and web
  APIs. The guest calls K for layout and span operations and splitting
  the call. Rust supplies the allocator, app object, Value conversion
  and app callback. These four partial areas need more work.

## Reproduction

Use the pinned environment, an offline Cargo registry and the matching
Exact3 source tree. Set RUST_TREE, LASER, LASER_LEAN_CHECK, K_PIN,
EXACT3_PIN, LASER_CACHE_DIR and CARGO_TARGET_DIR. The harness uses
Python 3, Node, Clang with wasm32, wasm-ld, the selected Rust toolchain
and its wasm32-unknown-unknown target. Run from this directory.

| Command | What runs |
|---|---|
| `./check.sh` | Check vendor snapshot, build native and wasm32 with Lean, run stock Rust, compare generated cases, regenerate and compare stored vectors, replay all three Laser arms, reject seeded faults, run integration and write evidence.json to the work directory. It writes no tracked file |
| `./check.sh record` | The same, then copy evidence.json into the crate after every stage passed |
| `./check.sh build` | Build both K units without RUST_TREE |
| `./check.sh vm` | Only the engine: regenerate the module vectors from the stock crate and replay them with the seeded faults on all three arms |
| `./check.sh sweep` | Extended kmutate sample on every implementation file. Optional trailing file stems restrict the sample. Output goes to wb-scratch/sweep |
| `./check.sh bench` | Alternate 12 pairs of optimized refusal serialization samples, 100,000 calls per sample, and write bench.csv to the work directory (`bench record` copies it into the crate) |
| `./check.sh harvest` | Explicit maintenance run that rewrites the checked-in vector files from Rust |

Floating-point results compare bit for bit, signed zeros included,
except NaN. K computes NaN signs and payloads as wasmi does on x86-64
(research.md). On another host the generator leaves out the operators
that expose NaN bits (reinterpretation and float stores), so a NaN
compares by class there; evidence.json records which was run
(`nan_bits_compared`).

The exact-web-bake integration tests are compiled unchanged with rustc.
The harness extracts the three private unit tests verbatim into the
adapter modules. The publisher tests run through EXACT_WEB_BAKE and
export to an empty temporary directory. This crate has no downstream
Cargo edge. The executable consumer supplies the integration evidence.

Scaffolding counts are 949 lines of Rust adapter (261 library, 238
publisher, 325 selector, 125 guest), 3,442 lines of other Rust, Python,
JS and shell harness including check.sh and the module generator
(oracle/wasm_inputs.rs and oracle/wasm_inputs/), 581 lines of K test
helpers and 356 lines of generated K vectors. None receives source
credit.
