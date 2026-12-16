# JavaScript carrier interface

Experimental K interface for js/api. K names below use the ja_ prefix. Enum tags follow declaration order, starting at zero except for faults (one). See coverage.csv for evidence by file.

| Rust public item | K representation or entry | Ownership |
|---|---|---|
| execution_mode module and root reexports | execution_mode.lsrk | One immutable table |
| ExecutionMode, GlobalAccess, SubtleCryptoGroup | mode 0..3, access 0..4, group 0..2 | Caller values |
| GlobalRule (name, stateless, actor, build_bake, driven_verify_stateless, driven_verify_actor), access | name, columns, row_access | K selects from any supplied row |
| EXECUTION_MODE_GLOBALS, SCRUBBED_WEB_WORKER_GLOBALS | name, policy, scrub | K ROM in declaration order |
| global_access | global_access | K validates and searches the name |
| DEFAULT_MEMORY_LIMIT_BYTES, DEFAULT_RUNAWAY_TIMEOUT_MS, DEFAULT_MAX_STACK_BYTES | defaults fields 0..2 | K constants |
| EngineConfig, Default, memory_limit_bytes, runaway_timeout_ms, max_stack_bytes, disable_eval, freeze_intrinsics, agent_seed | [EngineConfig](EXPORTS.md), ja_default_config, ja_config_word | K defaults, dispatcher holds the active configuration |
| BytecodeFormat, CompiledModule (name, format, bytes) | format 0..2, JaModule | Immutable module spans held for dispatcher lifetime |
| RuntimeFault (all nine variants and payloads), Error, Display, retires_vm, prefix, to_call_failure | JaFault, render, retires, kind | K maps tag, numeric limit or UTF-8 detail and source to owned caller output |
| BufferOwnership (Owned, DetachedOnReturn) | JaBuffer | Engine owns backing or detaches after callback |
| CallSignature, Default, args, result | JaSignature | Immutable Shape handles, no result by default |
| CallOutcome (value_bytes, entropy_draws, console_lines, engine_crossings), CallRecord (source, entropy_draws, console_lines, fault, vm_retired, engine_crossings) | JaOutcome, JaRecord | Engine supplies completion, K publishes ordered turn records and selects reply |
| JsEngine, format, config, compile_module, call_stateless, call_stateless_bytes, is_retired, live_vm_count | JaEngine request tags 0..6 | Host implements the generic trait and owns VM resources |
| decode_arg_list | node_count and plan_columns on native, decode on Wasm | K validates a single plan list and returns decoded nodes in caller storage |
| StatelessDispatcher, new, answer, records, replacements, live_vm_count | JaDispatcher, init, step, records, replacements, live | K orders factory, probe, call and drop. Host performs requested effects and mirrors results into typed Rust views |

## Reproduction

Run `./check.sh build` with LASER and LASER_LEAN_CHECK set to build native and Wasm K without RUST_TREE. For the full comparison set RUST_TREE to the pinned Exact3 workspace and run `./check.sh`. The shared driver reads K_PIN or LASER_PIN and EXACT3_PIN from the environment, records the compiler digest and rustc version, and stages Cargo under CARGO_TARGET_DIR. Set that directory and LASER_CACHE_DIR to writable scratch space outside the checkout. The driver compares committed fixtures read-only and writes fresh evidence to `$CARGO_TARGET_DIR/k-api/evidence.json`. Use `./check.sh bench` for seven alternating release pairs and combined process peak RSS. Discard unpublished state on a trap.

The full check compares the K vectors with the stock Rust fixtures and runs the original Rust tests through ordinary bindings. It then builds a separate audit executable. For every adapter entry and trace, one run skips the entry and must reduce the associated K call count and change the trace. A second changes an answer after K runs and must change the trace. A third keeps that change and substitutes the stock result for just that method. The unchanged reference trace then violates the second check. See `entry_cases` in the evidence for the selected method, symbol and trace digests.

The runner stages only the writable packages, links unchanged workspace members and reuses Cargo dependencies inside one crate's scratch directory. It caches the stock vectors and entry traces by executable and input digest. It rebuilds the K targets with Lean and runs the differential, mutations and integration on each invocation. It prints each matching base snapshot and requires byte equality with the newest. With Git history available, run `python3 ../api/oracle/sweep.py` here to check the separate historical kmutate logs against their recorded revisions, dependencies and compiler pins.

The shared harness in `js/api/oracle` uses 756 Python lines across check, integration, batch, assets, bypass and substitute. The history and checkout sweep verifiers add 92 Python lines. Wasm replay uses 11 Node lines. Each Rust adapter also uses the shared 45-line diagnostic helper. Counts exclude generated bindings, retained declarations and unmodified Rust tests.

The Rust harness has 275 vector lines, 234 generated comparison lines, 91 entry trace lines, 51 lines projecting K constants, 134 session test lines and 26 benchmark lines. Rust adapter bodies occupy 402 lines.

The production entry uses JaSession in owner.lsrk. The native owner imports [shared/engine_config.lsrk](shared/engine_config.lsrk) as a declaration-only sibling. It retains one copy with the live module and projects it back to every factory invocation. [EXPORTS.md](EXPORTS.md) fixes the public layout and explains the Apple import. The portable and native builds use the same seven-word projection from shared/engine_defaults.lsrk. The dispatcher owns the state machine, ordered record arena, active configuration, immutable module and signature descriptors. The keys, ordered argument handles, optional result handle, fault details, source names and console bytes are all read back from K. The adapter projects the module into Rust on each call. It holds the generic factory, VM, typed Shape values and a typed view of records. Plan values are projected from the K tape. See research.md for verification scope. API adapter installation takes 13 lines of Python. The listed Rust line counts exclude generated bindings and retained trait and type declarations. The public Rust tables are generated in scratch by reading ja_name and ja_columns. The bridge exposes GlobalRule::access as a runtime function. Rust const evaluation is unavailable through the ABI.

The full check verifies the current dependencies, fixtures, logs and recorded pins against mutation-inputs.json. The 21-line mode runner includes the 17-line column fixture and all committed mode cases. Reproduce this sweep with `kmutate execution_mode.lsrk --root . --fast 'python3 oracle/mutate_mode.py fast' --run 'python3 oracle/mutate_mode.py' --timeout 90 --max 40 --jobs 2`. For `shared/engine_config.lsrk` and `shared/engine_defaults.lsrk` use `--fast 'python3 oracle/mutate.py config fast' --run 'python3 oracle/mutate.py config'` with the same root and limits. For types, faults and owner use the corresponding file stem in place of config. Declaration-only files have no mutable expressions. Each log records the original revision and compiler pin.

To reproduce the const restriction, build repro/const_access.lsrk with `"$LASER" build repro/const_access.lsrk --lean --release --emit-abi "$TMPDIR" --static-lib "$TMPDIR/libconst.a"`. Then run `K_ABI="$TMPDIR/const_access.rs" rustc --edition 2021 --crate-type lib --out-dir "$TMPDIR" repro/const_access.rs`. Rustc 1.100.1 reports E0015 at the call to k::access.
