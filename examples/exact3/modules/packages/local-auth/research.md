# local-auth port study

## Ownership and misses

K selects the authentication path, checks foreground and user activation in order, and requests a capability query, a prompt or scoped store access. It distinguishes a missing value from a backend failure. The native transitions reject a blank reason, handle queued admission and cancellation, increment before reply delivery and reset on destruction. The evaluator, operating system and DesktopSecretStore remain injected. The Rust harness uses an in-memory backend. No physical biometric prompt ran.

The first service mutations exposed gaps in capability-only calls, access after a successful prompt, invalidation and failed store reads. The private checks now exercise the request order, error vocabulary, counter and exact output limits. Changing a 28-byte tail requirement to reject equality originally survived. The new equality case catches it. The integration build first printed `error[E0308]: mismatched types` on destroy. The adapter now discards the vector of released handles where the public method returns unit.

## Dependencies and remaining work

The port vendors the secrets snapshot in addition to the module dependencies. la_blank uses the base 004 UTF-8 tables and la_reply uses the base JSON string writer. There is no replacement backend hidden in the adapter.

The door, doubles and schema snapshots under vendor are unchanged. Their K row interfaces cannot supply the Rust consumer's typed ModuleDoor, reducer or ModuleSchema. Integration uses those Rust dependencies. K provides the serialized descriptor, concrete reply bytes and operation decisions. Rust still owns generic serde conversions, typed backing storage and calls to injected traits. A retained slice cannot be a K record field and a function type cannot express these open callbacks. Both source rows remain partial. The README maps each public item to its owner.

## Evidence

Lean approved 125 sites and left 78 residual. The original and adapted harnesses agree on 68 vectors including the complete descriptor. All 78 checks passed on native release, forced sanitizers, Pilot and Wasm. All 17 targeted changes and 120 of 120 sampled mutations were refused. The sample fixes seed 1 and takes 40 changes per implementation file. It cannot rule out faults at unsampled sites.

The unchanged package tests passed 3 cases. The unchanged registry passed 41 with 23 ignored, swapping this package alone. The vectors project selected state and results from the public calls. Full typed interactions are covered by integration tests only. The first direct Rust link found multiple builds of serde_json. A Cargo example in a private mirror now resolves the locked dependency graph.

## Baseline

The workload runs 500,000 capability evaluations over three strengths, both environments and alternating passcode inputs. Cargo uses the optimized host-dev profile. Native includes the release K library and its Rust adapter. After warmup, seven alternating pairs produced matching checksums. The Rust median was 4,588,297 ns and the native median was 6,215,778 ns (1.35 times Rust). Median process peak RSS was 2,428 KiB for Rust and 2,508 KiB for native.

baseline.json retains the raw pairs. VmHWM includes startup and libraries. The first wait4 measurement inherited the launcher peak and was discarded. Shared-machine scheduling and binding cost limit interpretation of these figures.
