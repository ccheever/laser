# JavaScript carrier interface

Experimental K interface for js/api. K names below use the ja_ prefix. Enum tags follow declaration order, starting at zero except for faults (one). See coverage.csv for evidence by file.

| Rust public item | K representation or entry | Ownership |
|---|---|---|
| execution_mode module and root reexports | execution_mode.lsrk | One immutable table |
| ExecutionMode, GlobalAccess, SubtleCryptoGroup | mode 0..3, access 0..4, group 0..2 | Caller values |
| GlobalRule (name, stateless, actor, build_bake, driven_verify_stateless, driven_verify_actor), access | name, packed five policy bytes, access | K selects from any supplied row |
| EXECUTION_MODE_GLOBALS, SCRUBBED_WEB_WORKER_GLOBALS | name, policy, scrub | K ROM in declaration order |
| global_access | global_access | K validates and searches the name |
| DEFAULT_MEMORY_LIMIT_BYTES, DEFAULT_RUNAWAY_TIMEOUT_MS, DEFAULT_MAX_STACK_BYTES | defaults fields 0..2 | K constants |
| EngineConfig, Default, memory_limit_bytes, runaway_timeout_ms, max_stack_bytes, disable_eval, freeze_intrinsics, agent_seed | JaConfig, defaults | K defaults, dispatcher holds the active config |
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

The full check composes seeded inputs, compares returned values and refusals, and checks six public entry traces against unmodified Rust. In a separate staged build it instruments the generated bindings and bypasses each adapter entry in turn. Both the trace and the corresponding K call count must change. For each trace, the driver also changes individual results after the actual K call. Ignoring any of these results fails the trace check. The runner compares each vendored base file with snapshot 007 and prints matching snapshot numbers. The normal integration runs first with unmodified tests and uninstrumented bindings.

The Rust harness has 275 vector lines, 203 generated comparison lines, 78 entry trace lines, 50 lines projecting K constants, 134 session test lines and 26 benchmark lines. Rust adapter bodies occupy 414 lines.

The production entry uses JaSession in owner.lsrk. It owns the state machine, ordered record arena, active configuration, immutable module and signature descriptors. The keys, ordered argument handles, optional result handle, fault details, source names and console bytes are all read back from K. The adapter projects the module into Rust on each call. It holds the generic factory, VM, typed Shape values and a typed view of records. Plan values are projected from the K tape. See research.md for verification scope. The shared drivers are oracle/check.py, oracle/integration.py, oracle/assets.py, oracle/bypass.py and oracle/wasm.js. The shared Python drivers total 496 lines and the Node driver 11 lines. API adapter installation takes 13 lines of Python. The listed Rust line counts exclude generated bindings and retained trait and type declarations. The public Rust tables are generated in scratch by reading ja_name and ja_policy. The bridge exposes GlobalRule::access as a runtime function. Rust const evaluation is unavailable through the ABI.

The mutation logs and the compiler used for each file are listed in mutation-pins.tsv. For mutation testing, run the following in a fresh copy or checkout with the same compiler and scratch environment. Each invocation operates inside a kmutate copy. The two Python replay drivers total 86 lines. The session replay repeats with eight bytes of text storage and two argument handles to force allocation failures. The helper and ABI tests add 103 lines of K.

```sh
kmutate execution_mode.lsrk --root . --run 'python3 oracle/mutate_mode.py'
for f in dispatch faults decode plan types owner
do
  kmutate --timeout 90 "$f.lsrk" --root . --run "python3 oracle/mutate.py $f"
done
```
