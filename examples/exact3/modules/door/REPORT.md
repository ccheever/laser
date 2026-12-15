# Module door

The implementation and reproducible oracle are in
`examples/exact3/modules/door` on `lane/modules-door`. No changes were
made to the shipping Rust tree or the compiler.

## Coverage

All **9 files (3,991 lines) reached rung 3** for the implemented runtime
behavior. No files stop at rungs 0, 1 or 2. There is no rung 4 claim.

| Status | Files | Lines | Source |
|---|---:|---:|---|
| Complete | 2 | 209 | bytes.rs and reply.rs |
| Partial | 5 | 2,526 | handles.rs, lease.rs, lib.rs, streams.rs and views.rs |
| Replayed | 2 | 1,256 | bytes_tests.rs and tests.rs |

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

## Verification

The full check used compiler 2f0700f0 and Rust 1.100.1, offline and locked.
The precise pins, commands, executable digest and results are in
evidence.json. The compiler changed during the wider mutation campaign.

* Lean approved 1,031 owner sites and 1,686 schema sites. The remaining
  627 and 779 sites retain runtime checks. The isolated origin entry has
  no check sites. The joined declaration and local array audit passed.
* All 140 tests passed under Pilot, native O3 and native ASan/UBSan.
  All 73 portable tests passed in Wasm. There were 55 stateful traces
  and 1,724 command steps.
* K matched Rust on one million paths, one million URLs and Debug
  escaping for 1,112,064 Unicode scalars. The three text boundaries
  refused one million invalid UTF-8 inputs.
* The original 15 door tests and 4 exact-module-doubles tests passed
  in both the reference and the K-backed builds. None were ignored.
  All 1,932 example lines matched, including 117 whole-value observations.
  Bypassing K dispatch failed 15 tests. Inverting the session gate failed 12.
* All 37 directed controls passed before mutation and failed after it.
  The separate kmutate samples covered all 16 local implementation files.
  Of 595 edits, 592 were refused and 3 equivalent survivors are explained
  in mutation-survivors.tsv. No final sample timed out. A kmutate refusal
  can include compilation or execution failure.
* The seven-pair benchmark on five million auth checks had median times
  of 20.124 ms in Rust and 32.770 ms through K. Median process peak RSS
  was 1,536 KiB for each. This scalar measurement includes the FFI call.
* The repository gate passed, including 22 budget tests. Earlier failures
  and their fixes are in research.md and BLOCKERS.md.
