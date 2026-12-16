# doubles in Laser K

Run `./check.sh` with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR and RUST_TREE set. Run `./check.sh bench` for bounded event schedules. Compare alternating paired elapsed times after warmup and record peak process RSS. No replacement claim follows from these samples.

## Interface and ownership plan

The table maps public items including their fields and variants by enclosing type. Names are intended entry points or data layouts. See coverage.csv for implementation status. Callers lend UTF-8 bytes and storage. K chooses output lengths and publication order. A capacity refusal discards scratch output and permits retry. The caller releases the backing storage.

### lib.rs

L0 owns overrides and sample series. The L1 session owns its clock, pending requests, effects, wakes, streams and durable history. Crash resets session state only. The door owns lease grants and the caller supplies the reducer. Trace and protocol comparisons borrow their inputs and publish fresh lists.

| Rust | K |
|---|---|
| `L0Outcome` | `db_l0outcome` |
| `L0Interpreter` | `db_l0interpreter` |
| `L0Interpreter::new` | `db_l0interpreter_new` |
| `L0Interpreter::set_override` | `db_l0interpreter_set_override` |
| `L0Interpreter::set_stream_series` | `db_l0interpreter_set_stream_series` |
| `L0Interpreter::evaluate_operation` | `db_l0interpreter_evaluate_operation` |
| `L0Interpreter::drain_stream_samples` | `db_l0interpreter_drain_stream_samples` |
| `L0Interpreter::emit_web_l0_module` | `db_l0interpreter_emit_web_l0_module` |
| default_value_for_type | db_values and db_walk |
| `ReducerState` | `db_reducer_state` |
| `StepEnv` | `db_step_env` |
| `ReducerInput` | `db_reducer_input` |
| `ReducerEffect` | `db_reducer_effect` |
| `L1Reducer` | `db_l1reducer` |
| `L1Reducer::initial_state` | `db_l1reducer_initial_state` |
| `L1Reducer::step` | `db_l1reducer_step` |
| `PendingCallbackRecord` | `db_pending_callback_record` |
| `EmittedDurableIntent` | `db_emitted_durable_intent` |
| `DoorSnapshot` | `db_door_snapshot` |
| `DoorSnapshot::canonical_state_key` | `db_door_snapshot_canonical_state_key` |
| `L1SessionHost` | `db_l1session_host` |
| `L1SessionHost::new` | `db_l1session_host_new` |
| `L1SessionHost::call` | `db_l1session_host_call` |
| `L1SessionHost::apply_input` | `db_l1session_host_apply_input` |
| `L1SessionHost::advance_clock` | `db_l1session_host_advance_clock` |
| `L1SessionHost::crash_and_relaunch` | `db_l1session_host_crash_and_relaunch` |
| `L1SessionHost::snapshot` | `db_l1session_host_snapshot` |
| `verify_reducer_purity` | `db_verify_reducer_purity` |
| `NormalizedDoorAction` | `db_normalized_door_action` |
| `normalize_door_trace` | `db_normalize_door_trace` |
| `compare_door_traces` | `db_compare_door_traces` |
| `MAX_REORDER` | `db_max_reorder` |
| `bounded_reorder_schedules` | `db_bounded_reorder_schedules` |
| `ProtocolAssumption` | `db_protocol_assumption` |
| `ProtocolAssumption::receipt_line` | `db_protocol_assumption_receipt_line` |
| `ProtocolCoverage` | `db_protocol_coverage` |
| `ProtocolCoverage::evaluate` | `db_protocol_coverage_evaluate` |
| `ProtocolCoverage::receipt_lines` | `db_protocol_coverage_receipt_lines` |

## Implemented boundary

| Logical group | K entry points |
|---|---|
| Interpreter and defaults | DbBinding, db_bind, db_lookup, db_slot, db_operation, db_table, db_default_value_for_type, db_values, db_stream, db_web |
| Host calls and input or effect handling | db_admit, db_pre, db_next, db_deadline, db_gap, db_add_refused |
| Timer, relaunch and snapshot | db_due with DbWake rows, db_reset_mask, db_pending, db_snapshot_header, db_hash |
| Reducer replay | db_purity, db_reducer_equal |
| Trace and protocol coverage | db_normalize, db_equal, db_coverage, db_line |
| Adversarial schedules | db_bounded_reorder_schedules |

K orders the L0 table, stores error fields and timestamps, selects opaque JSON payloads by K-assigned dense slot, walks defaults and emits typed records. It owns command sequencing, schedule order and snapshot hashing. A cycle or an insufficient traversal stack returns -4. The adapter allocates a cursor per shape plus one. Rust retains the mutable public L1 collections, reducer and door callbacks and JSON projection.

See AUDIT-RESPONSE.md for the reviewed boundaries, mutation results and compiler identity check.

db_message renders unknown operations, trace mismatches and both reducer purity failures. See messages.lsrk.

## Reproduction details

The harness needs Rust 1.100.1, the pinned Laser and Lean tools, Node, RUST_TREE, K_PIN and EXACT3_PIN. It also accepts KPORT pointing at the pin files. The reference build resolves the registry closure offline, compares dependency versions and checksums with the pinned lockfile and builds with Cargo offline and locked. The macOS launcher selects the SDK linker. The base refresh check rejects stale or edited shared files.

The release example compares the adapter with a second package containing the unchanged Rust source. The fault probe then runs a separate test binary once as a control and once per skipped entry. Supplemental boundary tests run only in that binary. The default crate and dependent suites retain the original tests. See evidence.json for the test inventories, comparisons, hashes, proof sites and directed mutations.

### Standalone build

Run `./check.sh k` without RUST_TREE or EXACT3_BASE to build the committed K for native64 and wasm32. The full check uses RUST_TREE, falling back to EXACT3_BASE. Use an absolute CARGO_TARGET_DIR for persistent outputs. With no target directory the runner creates a temporary one. The scratch linker, generated vectors and evidence go under `$CARGO_TARGET_DIR/exact3-modules/doubles/`. The benchmark writes baseline.json there too. The check requires generated vectors to match oracle/vectors.txt byte for byte. It leaves the checkout unchanged.

Scaffolding comprises 664 Rust oracle lines including the benchmark, 1,232 adapter lines, 571 Python lines, 14 JavaScript lines and 15 shell lines. These counts exclude generated bindings and test data.

The additional fault trials are in oracle/kmutate.tsv. See oracle/kmutate-pins.tsv for the compiler and hashes of each sweep. Run this only for changed implementation files, passing their names as arguments in the same environment. check.sh verifies the current hashes in oracle/replay-inputs.json. After reviewing new ledger and source hashes, run `python3 oracle/inputs.py --record "$K_PIN"` to refresh the current input manifest before the full check. Each unchanged copy must pass. The default sample tries up to 40 faults per file. Timeouts are reported separately. Each surviving change has a test or an explanation in mutation-survivors.tsv.

```sh
export TMPDIR="$CARGO_TARGET_DIR/exact3-modules/doubles"
export PATH="$TMPDIR/bin:$PATH"
for file in "$@"
do
  kmutate "$file" --max 40 --seed 1 --timeout 28 --root . --jobs 2 --fast "python3 -B oracle/focus.py $file" --run 'python3 -B oracle/replay.py --wasm' --out "$TMPDIR/$file.tsv"
done
```
