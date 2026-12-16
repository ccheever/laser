# Apple tool typography fixtures

The seven assigned files are integration tests. They expose no library
API. The two visible helpers below belong to the Rust test binary.
Rust retains the original assertions. The group has no shared layouts.

| Rust item or private test family | K interface | Ownership |
| --- | --- | --- |
| `line_height::geometry` (parent visibility) | `at_typography_geometry` | The caller lends six floating point pairs and two pairs of exact values. K returns failures in field order as bits. |
| `support::presented` (public in a private module) | `at_typography_presented`, `at_typography_step`, `at_typography_matches`, `at_typography_accept` | K schedules schemes, sizes, seeds, stages and observations, checks replies and orders cleanup. The caller allocates the four-word job. The host owns the lease, child and socket. |
| Line, paragraph, ink and spacing fixtures | `at_selection_typography`, `at_typography_reference` | Selection borrows plan tables. K writes reference fields and a text handle. Rust supplies the text dictionary, IDs, schema and contract compiler. |
| Paragraph, spacing and ink readbacks | `at_typography_paragraph`, `at_typography_spacing`, `at_typography_ink`, `at_typography_two_sizes` | K checks projected fields and distinct quantized sizes. Rust projects JSON and keeps the ordered log. |
| Multiline, selection rectangles and recycled labels | `at_typography_edit`, `at_typography_swift`, `at_typography_probe` | K edits borrowed Swift bytes, writes arguments and checks exit status and messages. The caller owns both output buffers. Swift and UIKit own measurement, pixels, selection and reuse. |
| Device product and simulator | Products and devices, including `at_simulator_tree` | The build owns the product. The device helper writes checkpoint names. Real builds, resident reads and platform side effects remain outside this group. |

## Checks

Source the lane environment and set `RUST_TREE` to the pinned Exact3
checkout if it is outside the default lane location. The checks use
`LASER`, `LASER_LEAN_CHECK`, `LASER_CACHE_DIR`, `CARGO_TARGET_DIR`,
`K_PIN`, `EXACT3_PIN` and the pinned Rust toolchain. Keep the parent
Apple tool tree and the sibling providers in their repository locations.

* `./check.sh` rebuilds K, compares committed vectors with fresh Rust
  answers, runs the native arms, Pilot and Wasm, tests the geometry
  adapter and bypass, checks mutations and inventory, and runs the
  nine enabled stock cases. It writes evidence.json. Supplemental
  host results are marked separately when read from prior runs.
* `./check.sh build` and `./check.sh replay` work without the Rust tree.
  `./check.sh sweep` reuses results only for unchanged mutation inputs.
  Remove the three survey JSON files ending in sweep.json to force a
  fresh sample. Each file gets up to 40 mutations with seed 1.
* `./check.sh full` also rebuilds the lead's join, compiles the Swift
  probes on macOS, runs the selection overlay and dependent control,
  isolates the scroll case and tries the device byte test. A suite
  failure propagates after the report is written. Host steps can be
  run individually with `join`, `swift` and `integration` followed by
  `isolate` and `device`. No mode starts a simulator.
* `./check.sh bench` prints nine paired measurements for the projected
  geometry workload and saves timings and peak memory per process.

## Scaffolding

The seven top-level K files contain 364 lines. Excluded from that count
are the Rust oracle and benchmark (416 lines, including 43 for timing),
the Python oracle and drivers (741), JavaScript Wasm runner (12), K
boundary tests (104), and check.sh (16). The separate adapter directory
has 11 Rust and 188 Python lines. These counts exclude generated code,
vectors, reports and the lead's unchanged selection adapter.
