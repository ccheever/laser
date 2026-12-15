# Web drawing port

**Rung 2 for all seven files.** The linked web suite failed. No source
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

The run used compiler 9d7587d8, rustc 1.100.1, Exact3 fa6a2bcc and
base snapshot 006. K owns surface filtering, checked layout construction,
signature comparison, declarations, drawer ABI checks, carrier and asset
bytes, hook substitution, manifest field selection and file request order.

* Native and wasm32 builds each reported 1,618 Lean approvals and
  695 residual checks. The K-only build also passed with RUST_TREE unset.
* All 539 Rust vectors and 17 private checks passed on native O3,
  ASan/UBSan and Pilot. The captured run replayed 113 distinct pairs
  from 435 Rust calls plus the 17 private checks, 130 passes per path.
  Wasm passed 1,049 portable calls and 226 captured calls including
  short output buffers.
* All 6,202,010 generated comparisons agreed. These exercise hooks,
  layouts, signatures, module checks and call selection. The generated
  module grammar covers a limited set of valid core modules.
* All 17 targeted and 42 sampled edits were detected. Each of the 14
  production files received three kmutate edits. Three earlier misses
  led to new checks. See [mutation history](oracle/mutation-history.tsv).
* The linked run passed 21 focused Rust tests including both ignored
  publications. Twenty cases reached K. One native map-body check runs
  independently. Skipping each of 18 K entries failed a previously
  passing test. All seven exact-web-bake tests passed.
* The library, 86 integration targets and doctests recorded **1,034
  passed, 50 failed and 250 ignored**. All 50 failure names matched
  [the stock control](../oracle/failures/stock-exact-static-web.txt).
  Logs include missing esbuild and denied socket operations. Matching
  names alone cannot prove identical causes. See [output](oracle/failures).
* Across seven pairs of 500 viewport turns, median time was 96.91 ms
  for K and 10.81 ms for Rust. Both showed 12 MiB median peak child RSS.
  See [raw samples](bench.json).

A separate focused build lost its Cargo search path when another build
used the target. During the final check, disk exhaustion interrupted the
caltrain-home link. The full linked stage ran again after space became
available. The evidence retains the original error and the retry. The
source hashes, Lean counts and binding bytes outside the first-line Git
revision matched. The integrated gate still exits nonzero.

## Open boundaries

The three [minimal parity checks](repro/README.md) failed on all three
compiler paths. The shares below count the Rust spans directly affected.

* **drawing.rs** needs chunked publication beyond a u32 slice. The
  read-to-publication span is 11/280 lines. The host still lends Value
  and plan fields, performs requested I/O, applies map updates and
  dispatches region, census and world callbacks.
* **drawing_layout.rs** needs serde-compatible errors for malformed
  untagged list contents, affecting 32/524 lines. The mapped Contract
  compiler and source-map lookup remain upstream Rust dependencies.
* **drawing_module.rs** needs per-payload WebAssembly instruction and
  type validation. The nine central validation lines out of 260 guard
  every module. The adapter retains wasmparser. Its whole-module pass
  can change which error is reported first.
