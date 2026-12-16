# local-auth port study

## What moved to K

la_admit constructs the door operation, origin, flags and argument key. la_native selects cancellation, capabilities or a fresh prompt. It increments only on success before delivery. la_delivered propagates the door error ahead of a pending invalid argument or prompt failure. K also orders scoped store access, distinguishes missing data and selects error codes and text. Rust evaluates the requested OS and store operations and projects typed replies. A physical biometric prompt was outside this Linux run.

The generated run sends reasons to two separately initialized ModuleDoors with unbound edges. It resets both after each 100 calls to bound trace retention. It compares the returned errors, including messages. Independent checks cover capability text and the double's durable JSON, including control characters and non-ASCII text. The Unicode probe feeds every scalar through the K reason check and compares the refusal with Rust whitespace classification. The first implementation's tests missed invalidation, store failures and exact reply capacity. The current private checks exercise both sides of those limits. A subsequent mutation returned the teardown action during initialization. A direct check now requires the initialization action and a cleared counter.

## Friction

The original integration returned a released handle list where the signature required unit. The adapter now consumes that host result. A separate direct check pins the K action before the door sees it.

## Remaining boundary

K controls capability checks, the store protocol and reducer decisions. Rust owns serde for BiometricStrength, EvaluationEnvironment and LocalAuthCapabilities and calls the injected store. The caller's serializer and deserializer are open generic Rust types. The minimal reproducer is repro/serde.lsrk. Concrete schema bytes and operation replies are owned by K. The adapter converts typed Rust values and borrows backing from its caller. The README describes which storage each side lends. The generic derives leave lib.rs partial.

## Independent audit

The pinned development build panics with `attempt to add with overflow` when authenticating at u64::MAX. In the optimized host-dev profile that addition wraps. The harvest captures the overflow panic and checks its text. The optimized side-by-side generator includes ordinary and maximum counts. K reports overflow as zero. The adapter translates that result for the checked profile before publishing an update. A failed prompt leaves the previous count intact. Compound failures also check foreground before activation and a queued admission before a blank reason.

See [the audit response](AUDIT-RESPONSE.md) for the reproduced failures, fixes and remaining limits. Laser 3214567e49a7c269f30b969994aa3e2fde1541a2 and rustc 1.100.1 (20ddd0171 2026-11-25) ran on Linux x86-64. All 34 vendored base files matched snapshot 007. The library build approved 157 sites and retained 91 runtime checks. The standalone run cleared both Rust source variables. Native release, ASan/UBSan, Pilot and Wasm each passed 91 tests.

The stock and adapted harvests agreed on 76 vectors. With seed 37, the generator compared one million inputs in each category (reason, biometry, reply, reducer). Categories share inputs. The Unicode check also compared all 1,112,064 scalar values. The unchanged package passed 3 tests and the registry passed 41 with 23 ignored. The separate binding executable detected 15 early errors and 15 corrupted successful results.

The targeted replay refused 23 edits. Seed 1 refused 120 of 120 sampled edits. The native reason checks and schema writer changed. The sample for lib.lsrk retains its Update 6 pin. The additional reason cases reach the same zero-to-one increment already checked there. Each record gives its compiler pin and source fingerprint. A change to the joined replay invalidates the stored sample. The Linux run left the archived package files unchanged. macOS remains unverified.

## Earlier private helper probes

These diagnostics refer to the case numbering at commit 72263197da. The current totals above exclude them.


In a separate scratch run, each private implementation body was replaced individually with `return false` or `return 0` according to its result type. The unchanged copy passed `./check.sh replay` first. Each replacement reached a failing Wasm assertion. These probes are separate from the kmutate sample.

File | Helper | First failed export
---|---|---
schema.lsrk | `la_copy` | `laser_test_case29`
native.lsrk | `la_blank` | `laser_test_case48`

## Paired baseline

The workload runs 500,000 capability evaluations. The executable pairs used the host-dev profile. Seven alternating measurements after warmup gave equal checksums. Median time was 1,489,653 ns in Rust and 3,180,513 ns through the K adapter (2.14 times Rust). The median peak RSS was 2,300 KiB and 2,380 KiB respectively. GNU time measured memory under shared-machine load. See baseline.json for raw samples.
