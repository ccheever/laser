# local-auth port study

## What moved to K

la_admit constructs the door operation, origin, flags and argument key. la_native selects cancellation, capabilities or a fresh prompt. It increments only on success before delivery. la_delivered propagates the door error ahead of a pending invalid argument or prompt failure. K also orders scoped store access, distinguishes missing data and selects error codes and text. Rust evaluates the requested OS and store operations and projects typed replies. A physical biometric prompt was outside this Linux run.

The generated run sends reasons to two separately initialized ModuleDoors with unbound edges. It resets both after each 100 calls to bound trace retention. It compares the returned errors, including messages. Independent checks cover capability text and the double's durable JSON, including control characters and non-ASCII text. The Unicode probe feeds every scalar through the K reason check and compares the refusal with Rust whitespace classification. The first implementation's tests missed invalidation, store failures and exact reply capacity. The current private checks exercise both sides of those limits. A subsequent mutation returned the teardown action during initialization. A direct check now requires the initialization action and a cleared counter.

## Friction

The original integration returned a released handle list where the signature required unit. The adapter now consumes that host result. A separate direct check pins the K action before the door sees it.

## Remaining boundary

K controls capability checks, the store protocol and reducer decisions. Rust owns serde for BiometricStrength, EvaluationEnvironment and LocalAuthCapabilities and calls the injected store. The caller's serializer and deserializer are open generic Rust types. The minimal reproducer is repro/serde.lsrk. Concrete schema bytes and operation replies are owned by K. The adapter converts typed Rust values and borrows backing from its caller. The README describes which storage each side lends. The generic derives leave lib.rs partial.

## Clean archive audit

The pinned development build panics with `attempt to add with overflow` when authenticating at u64::MAX. In the optimized host-dev profile that addition wraps. The harvest captures the overflow panic and checks its text. The optimized side-by-side generator includes ordinary and maximum counts. K reports overflow as zero. The adapter translates that result for the checked profile before publishing an update. A failed prompt leaves the previous count intact. Compound failures also check foreground before activation and a queued admission before a blank reason.

The package ran under Laser 335a4d4504eec71fe52b2eec6c4cfcbad0c7b039 with rustc 1.100.1 (20ddd0171 2026-11-25). All 34 vendored base files matched snapshot 006. With both Rust source variables unset, the native, sanitizer, Pilot and Wasm backends each passed 84 checks. Lean approved 154 sites and retained 89 runtime checks. In the full run, Rust and the adapter reproduced the same 71 committed vectors. With seed 37 the generator compared a million inputs per category (reason, biometry, reply, reducer). The categories share inputs. The Unicode check also compared 1,112,064 scalar values.

The driver rejected all 21 targeted changes and 120 of 120 sampled changes with seed 1. Each implementation file was tested on a separate copy. No sampled edit survived. The original package passed 3 tests. In its own integration run exact-module-registry passed 41 with 23 ignored. All 15 attempts to skip an exported K call failed a test with the expected diagnostic. Each adapter was exercised separately.

The check and benchmark wrote their output outside the archive. The package files kept the same bytes, sizes and modification times. The run was on Linux x86-64. macOS remains unverified. Synthetic capacity tests cover arithmetic at the ABI boundary. Payloads requiring more than u32 addressable storage are outside the measured parity range.

## Private helper probes

In a separate scratch run, each private implementation body was replaced individually with `return false` or `return 0` according to its result type. The unchanged copy passed `./check.sh replay` first. Each replacement reached a failing Wasm assertion. These probes are separate from the kmutate sample.

File | Helper | First failed export
---|---|---
schema.lsrk | `la_copy` | `laser_test_case29`
native.lsrk | `la_blank` | `laser_test_case48`

## Paired baseline

The workload runs 500,000 capability evaluations. Both executables use the optimized host-dev profile. Seven alternating pairs after warmup gave equal checksums. The Rust median was 2,108,657 ns. K with its adapter took 3,362,856 ns (1.59 times Rust). Median process peak RSS was 2,300 KiB for Rust and 2,320 KiB for K, measured with GNU time. Shared-machine load affects these observations. See baseline.json for the raw samples.
