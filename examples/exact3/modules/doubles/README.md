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
| `default_value_for_type` | `db_default_value_for_type` |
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
| Interpreter and defaults | db_table, db_default_value_for_type, db_stream, db_equal, db_web |
| Host calls and input or effect handling | db_admit, db_pre, db_next, db_deadline, db_gap |
| Timer, relaunch and snapshot | db_due, db_reset_mask, db_pending, db_snapshot_header, db_hash |
| Reducer replay | db_purity, db_equal |
| Trace and protocol coverage | db_normalize, db_equal, db_coverage, db_line |
| Adversarial schedules | db_bounded_reorder_schedules |

Rust supplies the generic reducer, door operations and writable public collections and converts typed JSON values and projected fields. K owns private table rewrites, order, masks, selection, hashing and command generation. K has no direct trait-call boundary. Numeric rows use checked u32 indices and byte fields use a little-endian u32 length. Input declarations come from the typed adapter. A depth refusal returns -4. Rust scaffolding totals 298 oracle lines including bench and 1,070 adapter lines including type declarations.

## Reproduction details

Use the lane environment or supply the tool paths above, RUSTUP_TOOLCHAIN from the reference and KPORT pointing to the pin files. Outside that environment provide K_PIN and EXACT3_PIN. The harness records the actual Rust version and hashes the compiler executable. It builds a workspace in the parent of CARGO_TARGET_DIR, checks the resolved packages against the pinned lock and uses Cargo offline with the lock enforced. The setup requires Node for Wasm. On macOS a scratch clang launcher selects the Apple linker for the local SDK.

The harness also includes 293 Python lines, 11 JavaScript lines and a six-line shell launcher. The committed vector text and private K tests are test data. The file oracle/kmutate.tsv records the extra mutation sample separately from the directed edits in evidence.json. To repeat it after the default check, run the following in the sourced environment. Give TMPDIR and PATH the same scratch location and clang launcher as the runner.

```sh
export TMPDIR="$(dirname "$CARGO_TARGET_DIR")"
export PATH="$TMPDIR/bin:$PATH"
for file in *.lsrk
do
  kmutate "$file" --max 4 --seed 1 --root . --run 'python3 -B oracle/replay.py' --out "$TMPDIR/$file.tsv"
done
```
