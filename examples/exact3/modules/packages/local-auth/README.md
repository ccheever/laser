# @exact/local-auth in Laser K

Run `./check.sh` for integration, `./check.sh k-only` without the Rust source tree and `./check.sh bench` for paired timings. See Reproduction below for inputs and outputs.

## Interface and ownership

The native module maps to native.lsrk. Enum tags follow declaration order for strengths and environments. Error tags are listed in schema.lsrk. Borrowed text uses UTF-8 and lengths use u32. Each instance owns its state. A host completion belongs only to the issuing instance.

Rust item | K counterpart | Ownership
---|---|---
PACKAGE_ID and schema() | la_id and la_schema | immutable K data, caller owns returned ModuleSchema
LocalAuthReducer (Default, Clone, L1Reducer.initial_state and step) | la_reduce, la_increment, la_protects, la_reply and la_text | K selects state changes and ordered effects, doubles own external state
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

The K increment uses zero to signal a u64 overflow. The Rust development profile turns that result into the same checked-add panic. In the optimized host-dev profile the result wraps to zero. Native prompt completion works on a temporary word and publishes only after this check. K frames JSON across scalar-aligned chunks of up to 65,536 input bytes. Each transfer reserves six bytes per input byte plus 64 bytes for framing.

The generated bindings check borrowed slice lengths against u32. An unrepresentable extent at an infallible host interface fails explicitly before conversion. The checks cover the ABI limits with synthetic lengths. They make no claim about Rust parity on objects whose storage exceeds the K addressable range.

## Reproduction

Use the shared environment with `LASER`, `LASER_LEAN_CHECK`, `K_PIN` (or `LASER_PIN`), `EXACT3_PIN` and the pinned Rust toolchain. Set `RUST_TREE` to the reference checkout or use `EXACT3_BASE`. The runner uses Python 3.9 or newer, Node, Clang, the system or bundled Wasm linker, Cargo offline and locked and kmutate. The benchmark uses the host time executable. Set `CARGO_TARGET_DIR` and `LASER_CACHE_DIR` to reuse scratch directories. The runner creates temporary storage if needed.

The checkout can be read-only. The full check writes `evidence.json` and the benchmark writes `baseline.json` under `$CARGO_TARGET_DIR/oracle-local-auth`. The driver prints the result path. The committed records are snapshots of successful runs. To rebuild the K library and run all fixed and private checks independently, use `./check.sh k-only`. This clears both Rust source variables and reads the committed K files, including vendored dependencies. All modes except isolated mutation replay compare every vendored base file with the latest published snapshot.

The optimized generator links the original crate and the adapter side by side. It reports the seed-dependent input on a difference. Lean checks the release library and Wasm build. The version 2 test report must name the complete replay file and every expected test. It must report success on native release, ASan/UBSan and Pilot. Node runs the same cases on Wasm. The integration pass replaces the two package implementation files only in the mirror and checks the original test bytes, package tests and exact-module-registry. A second test binary first runs unchanged. For each exported package binding it then injects an early error and separately corrupts a successful return after K writes the buffers. Both trials must fail a test that reached that binding. A timeout or missing diagnostic fails the check. The original integration counts exclude this extra binary.

The mutation runner copies the K implementation, linked vendor inputs, vectors and private checks to a standalone test directory. Each fault runs `./check.sh replay` against that copy on Wasm. The driver retains each recorded sample with its original compiler pin while its source and replay fingerprints match. A changed replay triggers a fresh sweep. Set `RESWEEP=1` to force it. The benchmark runs one warmup pair followed by seven alternating measured pairs.

## Scaffolding

File | Lines
---|---:
check.sh | 9
oracle/main.rs | 321
oracle/adapter/lib.rs | 297
oracle/adapter/native.rs | 197
oracle/generate.rs | 156
oracle/audit.rs | 103
oracle/run.py | 409
oracle/wasm.cjs | 11
oracle/bench.rs | 24
oracle/private.lsrk | 211
oracle/vectors.txt | 76
oracle/mutations.txt | 23
repro/serde.lsrk | 4

These counts are excluded from the port. Generated bindings, binaries and the scratch workspace stay outside source control.

The lane-wide [report](REPORT.md) and [compiler probes](BLOCKERS.md) cover all three packages.
