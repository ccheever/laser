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
LocalAuthNativeHost.new, is_destroyed, authenticated_count, can_authenticate, authenticate, destroy|la_admit, la_biometry, la_native and la_delivered|K updates count and requests effects, door owns leases
LocalAuthNativeHost.run_canonical_scenario|la_scenario|K sequences fixture

## Execution boundary

K treats each service invocation as a sequence of requests. la_service checks foreground, activation, protection strength and prompt outcomes before authorizing a store request. Requests 10 through 14 ask for capabilities, an ordinary prompt, a strong prompt, a write or a read. Codes 1 through 8 are package errors.

la_admit writes the operation tag, origin, foreground and argument key. la_native selects cancellation, capability lookup, prompt, invalid argument or invalidation. A successful completion increments the single u64 counter before delivery. la_delivered gives the delivery failure priority. The caller lends the counter, performs the requested effects and projects the resulting codes into the door's Rust enums. The evaluator and DesktopSecretStore supply their own handles and the L1 host supplies its JSON slots.

The adapter retains generic Serialize and Deserialize for BiometricStrength, EvaluationEnvironment and LocalAuthCapabilities. This leaves lib.rs partial. The compiler probe is in repro/serde.lsrk. The descriptor and concrete replies originate in K. Rust converts wire bytes to the consumer's ModuleSchema and JSON values. Inputs use disjoint, initialized buffers. Borrowed data must stay live through the last access. Discard unpublished work on a trap.

## Reproduction

Run `./check.sh` with the shared environment and the pinned Rust checkout in RUST_TREE. The driver accepts EXACT3_BASE as a fallback. It uses Python 3, Node, Clang, the bundled or system Wasm linker, Cargo offline and locked, and kmutate. It compares every vendored base file with the newest published snapshot. It builds K independently of Rust and uses Cargo examples in a private mirror for the comparison.

The optimized generator links the original crate and the adapter side by side. It reports the seed-dependent input on a difference. Fixed vectors then run with Lean on native release, forced ASan/UBSan, Pilot and Wasm. The integration pass replaces the two package implementation files only in the mirror and checks the original test bytes, package tests and exact-module-registry. A second test binary forces an early return before each package binding independently and must fail for that binding. The original integration counts exclude this extra binary.

The mutation runner copies the K implementation, linked vendor inputs, vectors and private checks to a standalone test directory. Each fault runs `./check.sh replay` against that copy on Wasm. Only a full successful run writes evidence.json. `./check.sh bench` writes seven alternating sample pairs to baseline.json.

## Scaffolding

File | Lines
---|---:
check.sh | 8
oracle/main.rs | 292
oracle/adapter/lib.rs | 259
oracle/adapter/native.rs | 193
oracle/generate.rs | 151
oracle/audit.rs | 10
oracle/run.py | 320
oracle/wasm.cjs | 11
oracle/bench.rs | 31
oracle/private.lsrk | 181
oracle/vectors.txt | 68
oracle/mutations.txt | 21
repro/serde.lsrk | 4

These counts are excluded from the port. Generated bindings, binaries and the scratch workspace stay outside source control.

The lane-wide [report](REPORT.md) and [compiler probes](BLOCKERS.md) cover all three packages.
