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

### What changed on compiler 335a4d45

No row changed status. Each partial file still has public serde derives
on the types listed in [BLOCKERS.md](BLOCKERS.md). The following work
moved into K in separate commits, in descending order of file size.

| Source | K ownership gained | Rust still required beyond serde |
|---|---|---|
| lib.rs | Admission index from schema field bytes, shared typed trace records, borrow ordinals, callback and durable history | Returned references, public collections and a runtime-only auth binding |
| lease.rs | Dependency order for loan transfer and key, resource and parent translation | Two exclusive native borrows, symbol copying and public Rust token containers |
| streams.rs | Logical clone and drop order, payload slot assignment and named terminal comparison policies | Opaque T slots, caller traits and closures, borrowed error |
| views.rs | Admission before name conversion, discard and staged lookup from live K rows | Borrowed history and frozen map, comparison of projected JSON values |
| handles.rs | ID reservation before conversion, bulk release order and active record lookup | Borrowed records and release slices |

The added comparisons caught two visible differences in the previous
adapter. A rejected view called the name conversion. A failed handle
conversion left the next ID one too low. Both now agree with Rust.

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

[The response](AUDIT-RESPONSE.md) maps all three findings to code and
regressions. Both audited mutations now fail. The refreshed base matches
snapshot 006 in all eight files. K releases retired call data and
overwritten snapshot and durable payloads. The clock measurements below
use distinct accepted scoped strings per call.

| Sequential pairs | Rust ms | K ms | Trace events | Active K rows | Temporary bytes |
|---:|---:|---:|---:|---:|---:|
| 200 | 2.162 | 2.446 | 400 | 53 | 0 |
| 800 | 4.182 | 10.121 | 1,600 | 53 | 0 |
| 1,600 | 8.375 | 18.944 | 3,200 | 53 | 0 |

The reviewer measured 35,621 ms for 1,600 K pairs on the earlier port.
In this [release run](oracle/scaling.json), doubling from 800 to 1,600
took about twice as long. All 2,600 pairs returned to the same active
lengths. These lengths exclude the trace and resolved request IDs.
The timing samples are specific to the machine and workload.

## Next step

A generated binding for caller-selected Rust traits would unblock the
shared serde limitation. Native borrow returns, opaque payload lifetime
operations and const-capable pure functions would address the remaining
host boundaries. The diagnostic probes and affected lines are in the
[compiler report](BLOCKERS.md). No row was promoted on test counts alone.

## Verification

* The check used a clean Git archive of 5a115bc3b on Linux x86-64,
  compiler 335a4d45 and rustc 1.100.1, with offline locked Cargo and
  the lane's build cache. macOS arm64 remains untested. The [evidence](evidence.json)
  records toolchain pins, executable digest, invocations and results.
* Lean approved 1,316 owner and 1,831 schema sites. The remaining 740
  and 881 sites keep their runtime checks. The origin entry has no sites.
* All 146 cases passed in Pilot, native O3, native ASan/UBSan and Wasm.
  The smaller Wasm build passed 73 portable tests. The suite includes
  57 traces with 1,765 command steps and 16 private tests.
* K matched Rust on one million paths, one million URLs and Debug
  escaping and both case directions for all 1,112,064 Unicode scalars.
  Three entry points refused a million invalid UTF-8 inputs. A million
  generated support tables matched the Rust typed representation. K
  refused the corresponding truncated inputs.
* Both builds passed 15 original door tests and 4 dependent doubles
  tests with zero ignored. All 1,983 lines matched, including 125
  whole-value observations. The separate comparison matched 2,593 public
  observations, including numeric bits and errors. All 91 public methods
  reached K and each separate bypass failed its comparison.
  Skipping dispatch failed 15 tests and inverting
  the live-session gate failed 12.
* All 40 directed controls passed before mutation and failed after it.
  The [20-file sample](oracle/mutations-report.tsv) refused 720
  of 723 changes with no timeouts. The nine edited files account for
  319 of 320 on 335a4d45, including a declaration with zero seed sites.
  Eleven unchanged files retain 401 of 403 on 9d7587d8. [Three edits](mutation-survivors.tsv)
  preserve behavior. This sample also counts build or execution failures.
* The [seven-pair benchmark](oracle/baseline.json) on five million auth
  checks had medians of 6.246 ms Rust and 13.378 ms K including the
  generated binding. Median peak process RSS was 1,536 KiB in both arms.
* [Research notes](research.md) include earlier failures and their fixes.
* With RUST_TREE unset, the archive built the native owner and schema,
  checked the ABI and passed all 146 replays, including Wasm. All 129
  input files retained their hashes and timestamps.
* The offline repository gate passed 22 budget tests, issue formatting and
  2,169 reference checks across 328 LLP documents.
  During a previous compiler cycle, npm's update
  notifier fetched npm version metadata from the registry. This violated
  the lane's offline restriction. No packages were installed. The gate
  was repeated with offline mode and update notifications disabled.
