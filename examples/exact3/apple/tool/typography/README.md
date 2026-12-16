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

Source the compiler environment and set `RUST_TREE` to the pinned
Exact3 checkout. The check takes `LASER`, `LASER_LEAN_CHECK`,
`K_PIN`, `EXACT3_PIN` and `RUSTUP_TOOLCHAIN` from that environment.
Set `CARGO_TARGET_DIR` and `LASER_CACHE_DIR` for persistent build
directories. With neither set, the check creates temporary directories.
The parent Apple tool tree and sibling groups must be present.

* `./check.sh` compares fresh Rust answers with committed vectors and
  runs optimized native, ASan/UBSan, Pilot and Wasm tests. It checks
  the adapter, generated cases, stock tests, inventory and mutations.
  Results go under `$CARGO_TARGET_DIR/typography/results`. The command
  prints the path to evidence.json. All checked-in inputs stay unchanged.
* `./check.sh build` and `./check.sh replay` require no Rust source.
  `./check.sh harvest` writes a candidate corpus in the results directory.
* `./check.sh full` also builds the lead's join. On macOS it compiles
  the Swift probes, installs the selection overlay in scratch, runs
  stock and linked suites, isolates the scroll case and attempts the
  device byte test. Set `AT_TEST_TMPDIR` to a short scratch directory
  for host socket tests. No mode launches CoreSimulator. The comparison
  checks failing test names against stock. Matching failures remain
  failures in the report and cannot earn rung 3. Other systems record
  the Apple-only steps as skipped.
* `./check.sh sweep` checks the per-file evidence in oracle/mutations.json.
  Changed inputs trigger kmutate with seed 1, a maximum of 40 faults
  and one job. Each trial first runs the file's fixed Wasm cases. Only
  survivors pay for the full replay of that file. Results in scratch
  include the compiler pin and the hash of the source, helpers, test
  generator, cases, vectors and driver. A prior survey hash identifies
  a retained sample from the original grouped runs.
* `./check.sh bench` prints nine paired measurements of projected geometry
  and saves timings and peak memory for each process.

## Input and refusal conventions

Missing numerical fields use NaN, tested by class. The comparisons
produce failure flags, never a NaN result. The reference fields use
binary64 bits. Rust still projects serde_json::Value and preserves
its equality rule for signed floating zeros in exact fields. Integer
zero remains distinct. Rust owns contract compilation, schema decoding,
file operations, log serialization and process execution.

The generated bindings check slice lengths before narrowing. Numeric
rows with the wrong width and invalid ink tags return 256. An empty
anchor returns -1 even with malformed text. Otherwise invalid UTF-8
returns -3, an absent anchor returns -1 and insufficient space returns
-2. The Swift argument writer reserves 0xffffffff for refusal and checks
the complete width before writing. File arguments are OS bytes. Both
writers preserve the destination on refusal. See the fixed boundary
tests and oracle/generated.rs for the seeded, cross-language comparisons.

## Scaffolding

The seven top-level K files contain 372 lines. Excluded from that count
are the Rust oracle and benchmark (575 lines, including 43 for timing),
Python oracle and drivers (752), JavaScript Wasm runner (12), K boundary
tests (149) and check.sh (37). The separate adapter directory has 11
Rust and 218 Python lines. These counts exclude generated code, vectors,
reports and the lead's unchanged selection adapter.
