# @exact/local-auth in Laser K

Run `./check.sh` with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR, EXACT3_PIN, K_PIN and RUST_TREE set. Use `./check.sh bench` for paired timings.

## Interface and ownership

The native module maps to native.lsrk. Enum tags follow declaration order for strengths and environments. Error tags are listed in schema.lsrk. Borrowed text uses UTF-8 and lengths use u32. Each instance owns its state. A host completion belongs only to the issuing instance.

Rust item | K counterpart | Ownership
---|---|---
PACKAGE_ID and schema() | la_id and la_schema | immutable K data, caller owns returned ModuleSchema
LocalAuthReducer (Default, Clone, L1Reducer.initial_state and step) | la_reduce and la_text | K selects state changes and ordered effects, doubles own external state
BiometricStrength, EvaluationEnvironment|strength and environment tags|caller owns input
LocalAuthCapabilities (biometry, device_passcode_set, can_protect_secrets, environment), evaluate|la_capable|K computes protection
LocalAuthError|la_service, la_error and la_text|K selects refusal, caller owns detail
AuthEvaluator.capabilities, evaluate_prompt|la_service requests|injected evaluator
LocalAuthService.new, capabilities, authenticate, protect_secret, unprotect_secret|la_service|K orders checks, prompt and store requests. Host owns evaluator and scoped store handles
native.LocalAuthEdge.invalidate, is_invalidated|la_edge|edge owns invalidation
UnboundLocalAuthEdge (Default and both traits)|la_edge|K sets invalidation and refusal
LocalAuthNativeHost.new, is_destroyed, authenticated_count, can_authenticate, authenticate, destroy|la_native|K updates count and requests effects, door owns leases
LocalAuthNativeHost.run_canonical_scenario|la_scenario|K sequences fixture

## Execution boundary

K orders foreground and activation checks, capability lookup, prompt selection and store access. The service starts in phase zero. Requests 10 through 14 ask for capabilities, an ordinary prompt, a strong prompt, a write or a read. Return zero ends a successful call and tags 1 through 8 carry LocalAuthError. A fresh native counter lives in one u64 cell. Success increments it before the door receives the reply. Destroy resets it and requests edge invalidation and door teardown.

Rust holds the actual evaluator and desktop store handles and lends CallContext, prompt, key and value. The adapter invokes the requested interface, translates typed results and retains store error detail. The doubles host holds session and durable JSON, and the adapter projects fields and applies the returned changes. Tests use the original in-memory backend and platform doubles.

The adapters preserve the public Rust signatures and serde derives. They decode the immutable K descriptor into ModuleSchema. The caller supplies disjoint, initialized backing for the specified widths, discards unpublished scratch after a trap and releases storage after the last borrow. Each package is checked independently with the other registry packages left intact. Coverage is partial wherever these typed projections and host-owned allocations remain.

## Reproduction

Use the pinned Rust toolchain, Python 3, Node, Clang, the Wasm linker and kmutate. The driver can use rustc's bundled Wasm linker. It joins the K files in filename order and builds an optimized static library with Lean. It compiles the oracle in a scratch mirror with Cargo offline and locked, checks committed vectors, runs three-arm parity and Wasm, then tests mutations. The final step swaps only the mirror's two library source files, links generated bindings and reruns the oracle, unchanged tests and exact-module-registry. The driver restores the mirror on exit.

`./check.sh replay` runs the committed K vectors and private checks on Wasm for mutation sampling. Only the full command writes evidence. `./check.sh bench` prints alternating pairs and writes baseline.json. Use the raw samples for comparisons.

## Scaffolding

File | Lines
---|---:
check.sh | 7
oracle/main.rs | 292
oracle/adapter/lib.rs | 259
oracle/adapter/native.rs | 179
oracle/run.py | 223
oracle/wasm.cjs | 11
oracle/bench.rs | 31
oracle/private.lsrk | 158
oracle/vectors.txt | 68
oracle/mutations.txt | 17

These counts are excluded from the port. Compiler bindings, binaries and scratch workspaces stay outside source control.

The lane-wide [report](REPORT.md) and [compiler probes](BLOCKERS.md) also cover keyboard and auth-session.
