# @exact/local-auth in Laser K

Run `./check.sh` with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR and RUST_TREE set. Use `./check.sh bench` for paired timings.

## Interface and ownership

Native items follow the native module entry. Borrowed text uses UTF-8 and lengths use u32. Each instance owns its state. A host completion belongs only to the issuing instance.

Rust item | K counterpart | Ownership
---|---|---
PACKAGE_ID and schema() | la_schema | immutable K data, caller owns returned ModuleSchema
LocalAuthReducer (Default, Clone, L1Reducer.initial_state and step) | la_reduce | K selects state changes and ordered effects, doubles own external state
BiometricStrength, EvaluationEnvironment|strength and environment tags|caller owns input
LocalAuthCapabilities (biometry, device_passcode_set, can_protect_secrets, environment), evaluate|la_capable|K computes protection
LocalAuthError|la_service and la_error|K selects refusal, caller owns detail
AuthEvaluator.capabilities, evaluate_prompt|la_service requests|injected evaluator
LocalAuthService.new, capabilities, authenticate, protect_secret, unprotect_secret|la_service|K orders checks, prompt and store requests. Host owns evaluator and scoped store handles
native.LocalAuthEdge.invalidate, is_invalidated|la_edge|edge owns invalidation
UnboundLocalAuthEdge (Default and both traits)|la_edge|K sets invalidation and refusal
LocalAuthNativeHost.new, is_destroyed, authenticated_count, can_authenticate, authenticate, destroy|la_native|K updates count and requests effects, door owns leases
LocalAuthNativeHost.run_canonical_scenario|la_scenario|K sequences fixture
