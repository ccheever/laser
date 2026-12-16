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

## Audit results

The reviewer confirmed the nine rows above. No status changed. The
[two findings](AUDIT-RESPONSE.md) now have separate checks. The public
predicate probe observes K's answer at the schema binding and flips
one result at a time. A Rust substitution agreed with the values and
failed the new evaluator check. The shortened duplicate scan failed on
a five-byte buffer followed by a one-byte duplicate under a four-byte
limit. The public comparison repeats it after 300 completions.

K also took over the field-path walk the review identified in lib.rs.
It skips list indices, preserves empty keys and writes the result in
one output loan. The adapter returns the Rust String. The previous
ownership work on session traces, lease transfers, stream slots, view
commands and handle lifetimes remains in place.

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

## Session scaling after the earlier audit

The eight vendored base files match snapshot 007. K releases retired call data and
overwritten snapshot and durable payloads. The clock measurements below
use distinct accepted scoped strings per call.

| Sequential pairs | Rust ms | K ms | Trace events | Active K rows | Temporary bytes |
|---:|---:|---:|---:|---:|---:|
| 200 | 1.216 | 6.339 | 400 | 53 | 0 |
| 800 | 13.155 | 18.070 | 1,600 | 53 | 0 |
| 1,600 | 19.766 | 40.072 | 3,200 | 53 | 0 |

The reviewer measured 35,621 ms for 1,600 K pairs on the earlier port.
In this [release run](oracle/scaling.json), all 2,600 pairs returned to the same active
lengths. These lengths exclude the trace and resolved request IDs.
The timing samples are specific to the machine and workload.

## Next step

A generated binding for caller-selected Rust traits would unblock the
shared serde limitation. Native borrow returns, opaque payload lifetime
operations and const-capable pure functions would address the remaining
host boundaries. The diagnostic probes and affected lines are in the
[compiler report](BLOCKERS.md). No row was promoted on test counts alone.

## Verification

* The check used a clean Git archive of 31ef3b48d2 on Linux x86-64,
  compiler 3214567e and rustc 1.100.1, with offline locked Cargo and
  a separate copy of the lane's warmed Cargo cache. macOS arm64 remains untested. The [evidence](evidence.json)
  records toolchain pins, executable digest, invocations and results.
* Lean approved 1,323 owner and 1,833 schema sites. The remaining 753
  and 879 sites keep their runtime checks. The origin entry has no sites.
* All 151 cases passed in Pilot, native O3, native ASan/UBSan and Wasm.
  The smaller Wasm build passed 73 portable tests. The suite includes
  62 traces with 1,843 command steps and 16 private tests.
* K matched Rust on one million paths, one million URLs and Debug
  escaping and both case directions for all 1,112,064 Unicode scalars.
  Three entry points refused a million invalid UTF-8 inputs. A million
  generated support tables matched the Rust typed representation. K
  refused the corresponding truncated inputs.
* Both builds passed 15 original door tests and 4 dependent doubles
  tests with zero ignored. All 2,073 lines matched, including 132
  whole-value observations. The separate comparison matched 2,593 public
  observations, including numeric bits and errors. All 91 public methods
  reached K and each separate bypass failed its comparison.
  Skipping dispatch failed 15 tests and inverting
  the live-session gate failed 12.
* All 41 directed controls passed before mutation and failed after it.
  The [20-file sample](oracle/mutations-report.tsv) refused 821
  of 824 changes with no timeouts. This round includes every seeded
  fault in bytes and reply, and 40 each in storage and owner. Sixteen
  files retain their earlier pins. The [survivors](mutation-survivors.tsv)
  preserve behavior. This sample includes build or execution failures.
* The [seven-pair benchmark](oracle/baseline.json) on five million auth
  checks had medians of 14.033 ms Rust and 34.682 ms K including the
  generated binding. Median peak process RSS was 1,536 KiB in both arms.
* [Research notes](research.md) include earlier failures and their fixes.
* With RUST_TREE unset, the archive built the native owner and schema,
  checked the ABI and passed all 151 replays, including Wasm. All 129
  input files retained their hashes and timestamps.
* The offline repository gate passed 22 budget tests, issue formatting and
  2,288 reference checks across 337 LLP documents.
  During a previous compiler cycle, npm's update
  notifier fetched npm version metadata from the registry. This violated
  the lane's offline restriction. No packages were installed. The gate
  was repeated with offline mode and update notifications disabled.
