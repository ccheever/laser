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
| Refusal Debug and Serialize | wb_debug, wb_refusal | K writes field order, quoting and omission |
| Work, Default, built, counts | wb_work, wb_built, wb_counts | One three-word bank per caller. K initializes, charges debug operations and publishes snapshots |
| Module, Module::compile | wb_admit, wb_compile | K gates the artifact and charges successful compilation. A module retains the validated program until all batches drop |
| Module::batch, Batch | wb_batch | Per-batch state owns the previous instance and first request, answer and source |
| Batch::evaluate | wb_request, wb_span, wb_step | K validates, schedules fresh execution, replay and releases. Only success publishes an answer |
| Batch::finish | wb_finish | Consume the last instance and outstanding first replay even on failure |
| selection::build (private module) | wb_project, wb_manifest, wb_build | K selects query arms and sequences cache publication under one artifact lock. The host performs process and file operations |
| main (binary) | wb_command, wb_mode, wb_line | K controls usage, publication order and protocol framing. Host owns argv, streams and environment |
| wasm_abi::open, alloc, free, answer | wb_open, wb_alloc, wb_free, wb_answer | The generated guest owns its data and transfers boxed spans. Callers release each returned buffer once |

Use fixed-width u32 offsets and u64 byte totals. Borrowed views expire at
return. An unexpected trap invalidates the whole unpublished operation.
Expected refusals remain values. See LLP 0041, Parallel handoff, and
LLP 0041.004, One decision before verification.

## Checks

Run `RUST_TREE=/path/to/exact3 ./check.sh` with LASER, LASER_LEAN_CHECK,
LASER_CACHE_DIR, CARGO_TARGET_DIR, K_PIN and EXACT3_PIN in the environment.
The named baseline for `./check.sh bench` is serialization of the same
sourced dispatch refusal into reused output. Compare optimized paired elapsed
times, output bytes and scratch footprint. This is a baseline only.

The initial Rust vector harness is 47 lines. The oracle and adapters
are scaffolding and receive no coverage credit.
