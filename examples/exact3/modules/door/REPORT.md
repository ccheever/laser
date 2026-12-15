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
* Rust retains borrowed projections, generic stream values and caller
  callbacks. Thread traits and exact private Debug output are unverified.
* The generated owner limits a slice and an arena to i32::MAX elements.
  A failed general row append still invalidates an owner. Histories,
  permanent symbols and reserved capacity can grow with use.

See [the blockers](BLOCKERS.md) for reproductions and type inventories.

## Audit response

[The response](AUDIT-RESPONSE.md) maps all three findings to code and
regressions. Both audited mutations now fail. The refreshed base matches
snapshot 006 in all eight files. K releases retired call data and
overwritten snapshot and durable payloads. The clock measurements below
use distinct accepted scoped strings per call.

| Sequential pairs | Rust ms | K ms | Trace events | Active K rows | Temporary bytes |
|---:|---:|---:|---:|---:|---:|
| 200 | 0.643 | 2.996 | 400 | 53 | 0 |
| 800 | 2.427 | 12.176 | 1,600 | 53 | 0 |
| 1,600 | 4.779 | 24.522 | 3,200 | 53 | 0 |

The reviewer measured 35,621 ms for 1,600 K pairs on the earlier port.
In this [release run](oracle/scaling.json), doubling from 800 to 1,600
took about twice as long. All 2,600 pairs returned to the same active
lengths. These lengths exclude the trace and resolved request IDs.
The timing samples are specific to the machine and workload.

## Verification

* The check used a clean Git archive of 7fb9783ae on Linux x86-64,
  compiler 9d7587d8 and rustc 1.100.1, with offline locked Cargo and
  the lane's build cache. macOS arm64 remains untested. The [evidence](evidence.json)
  records toolchain pins, executable digest, invocations and results.
* Lean approved 1,160 owner and 1,831 schema sites. The remaining 705
  and 881 sites keep their runtime checks. The origin entry has no sites.
* All 145 cases passed in Pilot, native O3, native ASan/UBSan and Wasm.
  The smaller Wasm build passed 73 portable tests. The suite includes
  57 traces with 1,765 command steps and 15 private tests.
* K matched Rust on one million paths, one million URLs and Debug
  escaping and both case directions for all 1,112,064 Unicode scalars.
  Three entry points refused a million invalid UTF-8 inputs.
* Both builds passed 15 original door tests and 4 dependent doubles
  tests with zero ignored. All 1,983 lines matched, including 125
  whole-value observations. Instrumentation observed K returns during
  all 91 public methods. Skipping dispatch failed 15 tests and inverting
  the live-session gate failed 12.
* All 40 directed controls passed before mutation and failed after it.
  The separate [17-file sample](oracle/mutations-report.tsv) refused 640
  of 643 changes with no timeouts. [Three edits](mutation-survivors.tsv)
  preserve behavior. This sample also counts build or execution failures.
* The [seven-pair benchmark](oracle/baseline.json) on five million auth
  checks had medians of 7.513 ms Rust and 12.820 ms K including the
  generated binding. Median peak process RSS was 1,536 KiB in both arms.
* [Research notes](research.md) include earlier failures and their fixes.
* With RUST_TREE unset, the archive built the native owner and schema,
  checked the ABI and passed all 145 replays, including Wasm. All 121
  input files retained their hashes and timestamps. The two clean
  archive comparisons produced byte-identical evidence.
* The repository gate passed 22 budget tests, issue formatting and
  LLP reference checks. During the first repository gate, npm's update
  notifier fetched npm version metadata from the registry. This violated
  the lane's offline restriction. No packages were installed. The gate
  was repeated with offline mode and update notifications disabled.
