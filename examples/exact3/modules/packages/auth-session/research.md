# auth-session port study

## What moved to K

au_native issues validation, sheet and verification requests in order. It clears the launch flag on every completion and keeps the previous published result on error. au_publish writes the last result as four end offsets and two presence flags. au_message renders all public error variants, including nested server errors. The escape table in data/escape.lsrk was generated from the pinned string Debug formatter. The driver rebuilds it from all Unicode scalars and requires byte equality on each run. The generator also compares full public messages with Rust.

Six library mutations initially survived. Rust vectors now distinguish same-length incorrect schemes and hosts, an IPv6 grant ending at the authority and unknown operation names. The private suite checks invalid and descending grant offsets and asks for a close on cancelling a listener. A seventh change stalled on a query separator. The Wasm runner bounds the synchronous suite after compilation and loading so that a failure to advance stops the test.

The local-server snapshot is now present. au_loopback uses its ls_origin address writer. The host still performs requested TCP calls. The validator and parser probes cover authority delimiters, loopback ports, embedded control characters, 511/512/513-byte states, duplicate parameters, fragment ordering and malformed percent-encoded UTF-8. All 256 escaped tag bytes occur in the seeded corpus. Raw invalid bytes are tested privately because the Rust public signatures require valid strings. Full equal-length state comparison makes no machine timing claim. Real local TCP tests run on Linux. The ignored macOS Swift test's literals are included in the validator replay. No Swift runtime or live identity provider was exercised.

## Friction

Initial short inputs trapped when eq_at read beyond a two-byte slice. Each prefix comparison now checks length first. Splitting the vocabulary assertions into smaller functions also resolved a Lean cutpoint failure without dropping cases.

## Remaining boundary

K validates requests, parses redirects and controls listener lifetime. Rust owns serde for AuthSessionRequest and AuthSessionResult and performs the requested socket calls. The caller's serializer and deserializer are open generic Rust types. The minimal reproducer is repro/serde.lsrk. Concrete schema bytes and operation replies are owned by K. The adapter converts typed Rust values and borrows backing from its caller. The README describes which storage each side lends. The generic derives leave lib.rs partial.

## Updated checks

The build used Laser 91ed8193ec878057442a32463ff2c33e4a7b57be and rustc 1.100.1 (20ddd0171 2026-11-25). Every vendored base file matched snapshot 006 (36 copies). The silent-results audit checked the joined sources for unresolved names, duplicate declarations, byte comparisons, signed slices, floating arithmetic and oversized locals. No package was named by the published silent findings. There is no floating-point math in these operations.

Lean approved 316 sites with 273 residual. Residual bounds and arithmetic checks remain active. The reference and adapted harnesses agree on 137 committed vectors, including the descriptor. Native release, forced sanitizers, Pilot and Wasm passed 156 cases each. The optimized side-by-side generator recorded 1,112,064 Unicode scalars, 1,000,000 loopback, 1,000,000 publication, 1,000,000 double, 1,000,000 debug, 1,000,000 url, 1,000,000 grant, 1,000,000 request, 1,000,000 redirect, 1,000,000 reducer, 1,000,000 reply. The comparisons share inputs from a seeded corpus. The generator starts with seed 0x1172.

All 40 targeted changes were refused. The sampler refused 119 of 120 changes with seed 1 and up to 40 changes per implementation file. The only survivor changes the test on a JSON string length of zero. The writer returns a negative error or a length of at least two. See mutation-survivors.tsv. This sample cannot establish exhaustiveness. The original Rust tests passed 8 cases. The dependent registry passed 41 with 23 ignored. Only this package was replaced for that run. In a separate binary the test driver returned early before each of 19 generated package calls in turn and required a failing test and the named skip diagnostic. Failure injection never changes the original test source.

## Paired baseline

The workload runs 10,000 redirect verifications with a loopback port and a returned code. Both executables use the optimized Cargo host-dev profile. Seven alternating pairs after warmup gave equal checksums. The Rust median was 3,390,238 ns. K with its adapter took 4,665,416 ns (1.38 times Rust). Median process peak RSS was 2,444 KiB for Rust and 2,588 KiB for K. The process reads VmHWM after the loop. This includes startup and libraries. The raw samples in baseline.json reflect contention on a shared machine.
