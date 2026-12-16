# auth-session port study

## What moved to K

au_native issues validation, sheet and verification requests in order. It clears the launch flag on every completion and keeps the previous published result on error. au_publish writes the last result as four end offsets and two presence flags. au_message renders all public error variants, including nested server errors. The escape table in data/escape.lsrk was generated from the pinned string Debug formatter. The driver rebuilds it from all Unicode scalars and requires byte equality on each run. The generator also compares full public messages with Rust.

Six library mutations initially survived. Rust vectors now distinguish same-length incorrect schemes and hosts, an IPv6 grant ending at the authority and unknown operation names. The private suite checks invalid and descending grant offsets and asks for a close on cancelling a listener. A seventh change stalled on a query separator. The Wasm runner bounds the synchronous suite after compilation and loading so that a failure to advance stops the test.

The local-server snapshot is now present. au_loopback uses its ls_origin address writer. The host still performs requested TCP calls. The validator and parser probes cover authority delimiters, loopback ports, embedded control characters, 511/512/513-byte states, duplicate parameters, fragment ordering and malformed percent-encoded UTF-8. All 256 escaped tag bytes occur in the seeded corpus. Raw invalid bytes are tested privately because the Rust public signatures require valid strings. Full equal-length state comparison makes no machine timing claim. Real local TCP tests run on Linux. The ignored macOS Swift test's literals are included in the validator replay. No Swift runtime or live identity provider was exercised.

## Friction

Initial short inputs trapped when eq_at read beyond a two-byte slice. Each prefix comparison now checks length first. Splitting the vocabulary assertions into smaller functions also resolved a Lean cutpoint failure without dropping cases.

## Remaining boundary

K validates requests, parses redirects and controls listener lifetime. Rust owns serde for AuthSessionRequest and AuthSessionResult and performs the requested socket calls. The caller's serializer and deserializer are open generic Rust types. The minimal reproducer is repro/serde.lsrk. Concrete schema bytes and operation replies are owned by K. The adapter converts typed Rust values and borrows backing from its caller. The README describes which storage each side lends. The generic derives leave lib.rs partial.

## Independent audit

The harvest now includes seven requests with overlapping faults, plus redirect cases combining a wrong callback, duplicates and malformed state. The first matching failure must agree with Rust. K validates the callback before parsing parameters and compares state after rejecting duplicate fields. Grant end offsets and output expansions are checked before allocation. Synthetic sizes exercise the u32 limit without allocating several GiB.

See [the audit response](AUDIT-RESPONSE.md) for the reproduced failures, fixes and remaining limits. Laser 3214567e49a7c269f30b969994aa3e2fde1541a2 and rustc 1.100.1 (20ddd0171 2026-11-25) ran on Linux x86-64. All 36 vendored base files matched snapshot 007. The library build approved 318 sites and retained 275 runtime checks. The standalone run cleared both Rust source variables. Native release, ASan/UBSan, Pilot and Wasm each passed 189 tests.

The stock and adapted harvests agreed on 166 vectors. With seed 0x1172, the generator compared one million inputs in each category (loopback, publication, double, debug, url, grant, request, redirect, reducer, reply). Categories share inputs. The Unicode check also compared all 1,112,064 scalar values. The unchanged package passed 8 tests and the registry passed 41 with 23 ignored. The separate binding executable detected 19 early errors and 19 corrupted successful results.

The targeted replay refused 44 edits. Seed 1 refused 120 of 120 sampled edits. All three samples ran on Update 7. The previous quote writer equality change and the separate A8 review mutation are explained in mutation-survivors.tsv. Each record gives its compiler pin and source fingerprint. A change to the joined replay invalidates the stored sample. The Linux run left the archived package files unchanged. macOS remains unverified.

## Earlier private helper probes

These diagnostics refer to the case numbering at commit 72263197da. The current totals above exclude them.


In a separate scratch run, each private implementation body was replaced individually with `return false` or `return 0` according to its result type. The unchanged copy passed `./check.sh replay` first. Each replacement reached a failing Wasm assertion. These probes are separate from the kmutate sample.

File | Helper | First failed export
---|---|---
schema.lsrk | `au_copy` | `laser_test_case114`
native.lsrk | `au_debug_string` | `laser_test_au_debug`
native.lsrk | `au_loop_error` | `laser_test_au_loop_errors`
lib.lsrk | `au_port` | `laser_test_case19`
lib.lsrk | `au_equal` | `laser_test_case19`
lib.lsrk | `au_lower` | `laser_test_case5`
lib.lsrk | `au_loop_host` | `laser_test_case19`
lib.lsrk | `au_blank` | `laser_test_case52`
lib.lsrk | `au_decode` | `laser_test_case48`
lib.lsrk | `au_lossy` | `laser_test_case48`
lib.lsrk | `au_key` | `laser_test_case48`

## Paired baseline

The workload runs 10,000 redirect verifications with a loopback port and a returned code. The executable pairs used the host-dev profile. Seven alternating measurements after warmup gave equal checksums. Median time was 11,407,229 ns in Rust and 13,534,270 ns through the K adapter (1.19 times Rust). The median peak RSS was 2,300 KiB and 2,400 KiB respectively. GNU time measured memory under shared-machine load. See baseline.json for raw samples.
