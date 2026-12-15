# auth-session port study

## Ownership and misses

K validates URL syntax, matches grants, decodes query values, handles malformed UTF-8 in escaped bytes, detects duplicates and compares every byte of equal-length states. No timing guarantee follows from functional tests. The core owns single-flight identity, ephemeral mode, matching completion, cancellation, the 16-attempt limit and release decisions. The adapter retains strings and handles, maps error details and invokes the supplied edge and listener. The unchanged tests run real local TCP calls. The macOS Swift driver is platform-gated and ignored. Its URL literals run through the Rust and K validators on Linux. No browser or live identity provider ran.

The first expanded replay passed 110 of 114 cases. A short prefix triggered `slice.eq_at(0, len=16) out of bounds (slice len=2)`. Explicit length checks now precede prefix tests. Grouped mutable arguments left the second buffer read-only. Spelling out both edits fixed LSR1003. The first full vocabulary test hit LEAN_CUTPOINT_FAIL and stopped the schema scan before seeding. Smaller groups preserve every comparison. The initial scan also missed undersized buffers, validation propagation and failed launch paths. Probes now include a 47-byte reply buffer and separately clipped callback and state fields. The only equivalent edit changes the base_quote error test at zero. A successful quoted string takes at least two bytes.

## Dependencies and remaining work

There is no local-server K snapshot in the merged tree. au_loopback, au_http and au_retry provide the package's address formatting, HTTP choice and retry decisions. Rust performs the requested bind, serve and close through the original local-server dependency. Base 004 supplies the UTF-8 routines, base_nibble for decoding and the JSON string writer for au_reply. The local hexadecimal decoder was removed.

The door, doubles and schema snapshots under vendor are unchanged. Their K row interfaces cannot supply the Rust consumer's typed ModuleDoor, reducer or ModuleSchema. Integration uses those Rust dependencies. K provides the serialized descriptor, concrete reply bytes and operation decisions. Rust still owns generic serde conversions, typed backing storage and calls to injected traits. A retained slice cannot be a K record field and a function type cannot express these open callbacks. Both source rows remain partial. The README maps each public item to its owner.

## Evidence

Lean approved 246 sites and left 164 residual. The original and adapted harnesses agree on 129 vectors including the complete descriptor. All 142 checks passed on native release, forced sanitizers, Pilot and Wasm. All 37 targeted changes and 119 of 120 sampled mutations were refused. The sample fixes seed 1 and takes 40 changes per implementation file. It cannot rule out faults at unsampled sites.

The unchanged package tests passed 8 cases. The unchanged registry passed 41 with 23 ignored, swapping this package alone. The vectors project selected state and results from the public calls. Full typed interactions are covered by integration tests only. The first direct Rust link found multiple builds of serde_json. A Cargo example in a private mirror now resolves the locked dependency graph.

## Baseline

The workload runs 10,000 redirect verifications with a dynamic loopback port and a returned code. Cargo uses the optimized host-dev profile. Native includes the release K library and its Rust adapter. After warmup, seven alternating pairs produced matching checksums. The Rust median was 9,164,172 ns and the native median was 13,521,916 ns (1.48 times Rust). Median process peak RSS was 2,444 KiB for Rust and 2,528 KiB for native.

baseline.json retains the raw pairs. VmHWM includes startup and libraries. The first wait4 measurement inherited the launcher peak and was discarded. Shared-machine scheduling and binding cost limit interpretation of these figures.
