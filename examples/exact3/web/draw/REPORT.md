# Web drawing port

**Rung 2 for all seven files.** Malformed signature diagnostics and the linked web suite still fail. No source
row is complete and no row reached rung 3. See [coverage](coverage.csv)
and [evidence](evidence.json) for the recorded boundaries.

| Highest verified rung | Files | Rust lines |
|---|---:|---:|
| 1 only | 0 | 0 |
| 2, partial source | 3 | 1,064 |
| 2, replayed tests and fixtures | 4 | 1,361 |
| 3 or 4 | 0 | 0 |
| Total | 7 | 2,425 |

## Results

The run used compiler 91ed8193, rustc 1.100.1, Exact3 fa6a2bcc and
base snapshot 006. K owns surface filtering, checked layout construction,
signature comparison, declarations, drawer ABI checks, carrier and asset
bytes, hook substitution, manifest field selection and file request order. K also checks containment on framed path components.
See [the audit response](AUDIT-RESPONSE.md) for all six findings.

* Native and wasm32 builds each reported 1,632 Lean approvals and
  702 residual checks. The K-only build also passed with RUST_TREE unset.
* All 583 Rust vectors and 21 private checks passed on native O3,
  ASan/UBSan and Pilot. The captured run replayed 113 distinct pairs
  from 435 Rust calls plus the 21 private checks, 134 passes per path.
  Wasm passed 1,128 portable calls and 226 captured calls including
  short output buffers.
* All 6,202,010 generated comparisons agreed. These exercise hooks,
  layouts, signatures, module checks and call selection. The generated
  module grammar covers a limited set of valid core modules.
* The separate million-input signature edit study found **32,835
  different refusal texts** and no decision differences. Both accepted
  6,693 signatures and refused 960,472 with identical messages.
* All 23 targeted and 44 sampled edits were detected. Each of the 14
  production files received three kmutate edits, plus a fourth for
  effects and signature. Four misses in the preliminary sample led
  to additional private checks. See [mutation history](oracle/mutation-history.tsv).
* The linked run passed 21 focused Rust tests including both ignored
  publications. Twenty cases reached K. One native map-body check runs
  independently. Skipping each of 19 K entries failed a previously
  passing test. All seven exact-web-bake tests passed.
* The library, 86 integration targets and doctests recorded **1,034
  passed, 50 failed and 250 ignored**. All 50 failure names matched
  [the stock control](../oracle/failures/stock-exact-static-web.txt).
  Logs include missing esbuild and denied socket operations. Matching
  names alone cannot prove identical causes. See [output](oracle/failures).
* Across seven pairs of 500 viewport turns, median time was 203.29 ms
  for K and 13.94 ms for Rust. Median peak child RSS was 12 MiB for
  K and 11.25 MiB for Rust.
  See [raw samples](bench.json).

The [evidence](evidence.json) comes from one uninterrupted ./check.sh
run on Update 5. It exited 1. Both the signature study and full suite
are recorded as failures. The harness asserts that every linked failure
name occurs in the control. Every suite must also pass for rung 3.
Historical build interruptions are described in [research](research.md).

## Open boundaries

The three [minimal parity checks](repro/README.md) failed on all three
compiler paths. The shares below count the Rust spans directly affected.

* **drawing.rs** needs chunked publication beyond a u32 slice. The
  read-to-publication span is 11/280 lines. The host still lends Value
  and plan fields, performs requested I/O, applies map updates and
  dispatches region, census and world callbacks. Rust supplies path
  components, derives provenance keys and enforces the read capacity.
  Oversized frame counts can panic in wire::count.
* **drawing_layout.rs** has a typed decoding gap affecting 32/524
  lines. The serde_json diagnostic texts for malformed signatures
  differ, including syntax errors and positions. The mapped Contract
  compiler and source-map lookup remain upstream Rust dependencies.
* **drawing_module.rs** needs per-payload WebAssembly instruction and
  type validation. The nine central validation lines out of 260 guard
  every module. The adapter retains wasmparser. Its whole-module pass
  can change which error is reported first. Signature message
  differences also reach module callers.
