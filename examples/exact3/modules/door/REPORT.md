# Module door

The implementation and reproducible oracle are in
`examples/exact3/modules/door` on `lane/modules-door`. No changes were
made to the shipping Rust tree or the compiler.

## Coverage

All **9 files (3,982 lines) reached rung 3** for the implemented runtime
behavior. No files stop at rungs 0, 1 or 2. There is no rung 4 claim.

| Status | Files | Lines | Source |
|---|---:|---:|---|
| Complete | 2 | 207 | bytes.rs and reply.rs |
| Partial | 5 | 2,521 | handles.rs, lease.rs, lib.rs, streams.rs and views.rs |
| Replayed | 2 | 1,254 | bytes_tests.rs and tests.rs |

K owns session admission, schema checks, support generation and digests,
grant decisions, view journals and snapshots, handle lifetimes, lease
queues and resumption, stream delivery, reply validation and failure
traces. The public lease manager can be replaced independently. The
adapter presents the Rust types, loans data to K and materializes
references. It holds generic stream values and invokes caller code when
K requests a delivery. There are no remaining Rust schema validation or
support-generation stand-ins.

## Remaining limits

* Generic Rust serialization remains on 18 public types across the five
  partial source files. The audit counts these traits as Rust work.
  There are 21 derive and rename attributes. A fixed format would not
  implement a caller-selected serde serializer or deserializer.
* The generated K auth binding in lib.rs is runtime only. The original
  Rust function also works in const expressions (lines 62–64).
* The Wasm compiler lacks the Arena runtime. The portable subset runs
  on Wasm and the full owner runs natively. No claim is made for Rust
  thread traits or exact private Debug output. Append-only loan rows can
  grow over a long session.

See BLOCKERS.md and repro/ for the compiler outputs, type list and line
shares. A generic trait bridge and a const-capable binding are the next
requirements for full public interface coverage.

## Audit

1. The full check used compiler 2f0700f0 and rustc 1.100.1 (20ddd0171 2026-11-25), offline and locked. SILENT-FINDINGS.md has no entry for this crate. The joined K contains no f32 arithmetic.
2. The check and benchmark ran from a Git archive of c5e650b70 with a fresh Cargo target on Linux x86-64. All 112 file hashes and modification times matched afterward. macOS arm64 remains untested.
3. With RUST_TREE unset, the archive built the native owner, schema and portable Wasm. Lean, native ABI checks and all replay arms passed.
4. The extra instrumented build observed a K return during each of 91 public methods. Skipping dispatch failed 15 tests and inverting the session gate failed 12.
5. Coverage uses wc -l. Both Rust test files are replayed. The [evidence](evidence.json) records the pins, rustc output, executable digest and commands.
6. Generation overflow, handle counts, lease depth, refusal order and state after failure have boundary checks. Owner loans over i32::MAX remain outside the generated binding's range.
7. Across 16 local implementation files, kmutate seeded 595 faults, rejected 592 and timed out on none. The 3 equivalent changes are in [the survivor table](mutation-survivors.tsv). A refusal can include a build or execution failure.

## Verification

* Lean approved 1,033 owner and 1,686 schema sites. The remaining 634 and 779 sites retain runtime checks. The isolated origin entry has no check sites.
* All 142 tests passed under Pilot, native O3 and native ASan/UBSan. All 73 portable tests passed in Wasm. There were 56 stateful traces and 1,750 command steps.
* K matched Rust on one million paths, one million URLs and Debug escaping for 1,112,064 Unicode scalars. Three text boundaries refused one million invalid UTF-8 inputs.
* The original 15 door tests and 4 exact-module-doubles tests passed in both the reference and K-backed builds. None were ignored. All 1,960 example lines matched, including 118 whole-value observations.
* All 38 directed controls passed before mutation and failed after it.
* The seven-pair benchmark on five million auth checks had median times of 17.209 ms in Rust and 30.063 ms through K. Median process peak RSS was 1,536 KiB in both arms. This scalar measurement includes the FFI call.
* The repository gate passed all 22 budget tests, issue checks and LLP references.
* Earlier failures and their fixes are in [research.md](research.md) and [BLOCKERS.md](BLOCKERS.md).
