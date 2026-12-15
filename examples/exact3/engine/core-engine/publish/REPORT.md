# Publish group at the Exact3 pin

The port remains experimental. Keep shipping Rust. No production
file is complete. [Coverage](coverage.csv) preserves all six rows
and the assigned 2899 lines. The 317-line generated module is marked
src in the inventory and consists entirely of test support and cases.

| Highest rung | Files | Rust lines | Status |
| --- | ---: | ---: | --- |
| 0 | 0 | 0 | |
| 1 | 0 | 0 | |
| 2 | 6 | 2899 | Two partial production files (1323), four replayed test inputs (1576) |
| 3 | 0 | 0 | Full contract build blocked and Rust bodies remain |
| 4 | 0 | 0 | No independent review permitted |

## Evidence

* Lean verification and release builds succeeded for native64 and
  wasm32. Each approved 216 sites and retained 92 runtime checks.
  The lead's 133-input graph passed laser check with zero diagnostics.
* 163 checks passed separately on optimized native, ASan/UBSan,
  Pilot and Wasm. These include 145 differential rows, 16 private
  probes and two vendored scene tests. Both Cargo captures passed
  three tests and matched all eight delta records. The smaller
  receipt and config oracles compile original method bodies against
  reduced receivers. They omit the surrounding engine.
* The targeted suite refused 46 edits. Final kmutate samples refused
  40/40 per file, without timeouts. The Rust-only control passed
  17 tests and the call check rejected all 17 missing K traces.
* The unchanged default tests ran separately on the partial bridge.
  Library 89 passed (four ignored probes), row pairs three passed,
  17 other integration binaries 142 passed (one ignored iOS target),
  Lean oracle 14 passed and zero doctests ran. The four test files
  include one helper module with no standalone tests. Per-test
  function names are recorded in [evidence.json](evidence.json).
* The normally ignored row-pair benchmark passed in a separate run.
  This brings the default engine total to 249 passing tests. All 21
  tests in the exact-core-products dependent passed. Its scene and
  projection dependencies still include Rust.
* With exact_native and exact_typography enabled, six kept cases,
  three regular row-pair cases and the separately selected benchmark
  passed. All ten cases have K call traces in [native.json](native.json).
  These configuration reruns are separate from the default count.
* The source pin, K compiler, Rust toolchain, host, commands and
  measurements are in the evidence and [research](research.md).
  The final unit and Rust-only control runs are recorded alongside
  the Cargo runs for the same K source digest. The final audit
  and unit steps were rerun separately after the integration run
  started. The aggregate records those steps with the latest Cargo
  results. The vendor text module
  matches snapshots 005, 006 and 007 byte for byte.

## Failures and blockers

Both the stock contract target and the full adapted command
`cargo test --offline --locked -p exact-core-engine --no-fail-fast`
exited 101. The unchanged test fixture is in core-link, outside
this assignment. The default group check retains the failure.

    error[E0063]: missing field `clipboard` in initializer of `Links`
     --> engine/core-engine/tests/../../core-link/tests/fixtures/body.expr:1:1
    1 | exact_core_plan::Links {
      | ^^^^^^^^^^^^^^^^^^^^^^ missing `clipboard`

The projection group is absent at the last refresh. The K scene
package lacks complete navigation entry and typed snapshot support.
Rust holds the behind queue payloads, performs typed comparisons
and applies revisions. The native producer and projection callbacks
remain in Rust. The compiler rejects a retained function field with
`stored.lsrk: K line 2: expected one typed field per line`. K decides
when to invoke the collector. Rust still stores and invokes it.
See [BLOCKERS.md](BLOCKERS.md) for the minimal probe, data contract,
earlier harness errors and fixes. The lane forbids outside reviewers.

Repository checks passed individually. Budget checks covered seven
categories, cap tests passed 22/22, issue format passed, and ref-check
checked 328 LLP documents and 2233 references with zero errors or
unchecked entries. The first npm run timed out in every phase. The
retries passed the first three and failed during the last phase.

    LLP references and metadata: spawnSync python3 ETIMEDOUT
    Gate exceeded its 60-second budget.
    2 check(s) failed in 60.01s.

## Performance decision

The final paired median K/Rust time ratio was 1.1227 for receipt
handling (95% bootstrap interval 1.1146 to 1.2485). The reduced
receiver used 40 bytes in Rust and the K state loan used 48. For one
whole plus four changes to a 128-child tree the ratio fell from 1.9024
to 0.4612 (final interval 0.4578 to 0.4634). Cumulative Rust allocation
requests fell from 290 and 177024 bytes on the stock path to 128 and
133636 bytes on the final bridge. This is a stable-order workload on
a shared machine. It excludes runtime allocation outside the Rust
meter. Full engine parity remains unresolved.
