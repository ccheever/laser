# keyboard port study

## Ownership and misses

One K slot coalesces all pushes before a drain. The headless mode arms once per pending item with a saturating 16 ms deadline. K also controls replacement, clearing, dismissal, destruction, the history count, wake selection and removal by request ID. The adapter owns vector capacity, strings, typed history and pending result payloads. The caller pumps the clock. There is no background timer.

The negative edge still accumulates observations and violates the cost law as expected. The real dismiss operation declares no resources. Private checks exercise synthetic wakes, duplicate and unknown IDs, corrupt lengths and capacity refusal. The early native scan missed 16 of 40 mutations, including host initialization, flag handling and scenario order. Extra private probes now cover those cases. Two equivalent edits remain. At the saturated deadline the new value equals the initialized maximum. At clock equality the extra assignment stores the same value. See mutation-survivors.tsv.

The first harvest comparison reported `AssertionError` because warnings had entered the vector stream. The runner now compares stdout separately.

## Dependencies and remaining work

kb_session specializes the door's LatestValueStream with a caller-backed slot. The vendored door_latest needs Arena[DoorRow], which fails to compile for Wasm on this toolchain. kb_number writes the unsigned decimal duration and height directly into kb_metrics. That fixed object omits focus and curve, matching the public wire format. It needs no general JSON parser.

The door, doubles and schema snapshots under vendor are unchanged. Their K row interfaces cannot supply the Rust consumer's typed ModuleDoor, reducer or ModuleSchema. Integration uses those Rust dependencies. K provides the serialized descriptor, concrete reply bytes and operation decisions. Rust still owns generic serde conversions, typed backing storage and calls to injected traits. A retained slice cannot be a K record field and a function type cannot express these open callbacks. Both source rows remain partial. The README maps each public item to its owner.

## Evidence

Lean approved 37 sites and left 53 residual. The original and adapted harnesses agree on 38 vectors including the complete descriptor. All 45 checks passed on native release, forced sanitizers, Pilot and Wasm. All 15 targeted changes and 118 of 120 sampled mutations were refused. The sample fixes seed 1 and takes 40 changes per implementation file. It cannot rule out faults at unsampled sites.

The unchanged package tests passed 8 cases. The unchanged registry passed 41 with 23 ignored, swapping this package alone. The vectors project selected state and results from the public calls. Full typed interactions are covered by integration tests only. The first direct Rust link found multiple builds of serde_json. A Cargo example in a private mirror now resolves the locked dependency graph.

## Baseline

The workload runs 4,096 graphical frames of 32 pushes and one drain each. Cargo uses the optimized host-dev profile. Native includes the release K library and its Rust adapter. After warmup, seven alternating pairs produced matching checksums. The Rust median was 1,078,778 ns and the native median was 1,720,244 ns (1.59 times Rust). Median process peak RSS was 2,428 KiB for Rust and 2,436 KiB for native.

baseline.json retains the raw pairs. VmHWM includes startup and libraries. The first wait4 measurement inherited the launcher peak and was discarded. Shared-machine scheduling and binding cost limit interpretation of these figures.
