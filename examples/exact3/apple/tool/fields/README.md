# Apple field fixture replay

The fields assignment contains nine Rust test files and no library sources.
The test modules stay in Rust. The table names the replay boundary.
See coverage.csv for each file’s status and remaining gaps. Names below are
relative to apple/tool/tests.

| Rust module and externally visible items | K counterpart or pending dependency | Ownership |
| --- | --- | --- |
| fields.rs (private tests) | at_selection_native_hints, at_fields_queue, at_fields_product_text, at_fields_traits | The selector borrows a plan. K checks Swift ordering, plist keys, header symbols and findings. The build owns stamped bundles. |
| fields/completed.rs (private tests) | at_fields_budget, at_fields_checkpoint | Each walk owns ordered observations. K skips the initial snapshot and charges later work. The host owns UIKit and the filesystem. |
| fields/xctest.rs run_field_xctest | at_fields_xctest | K constructs ordered requests and filters output. The caller lends device ID, test name, project root, product directory and Burst.swift. Root and product paths use the repository and product_directory forms with no trailing slash. The host executes file and child operations. |
| ios_keyboard_resize.rs (private test) | at_fields_swift, at_fields_symbols, at_fields_keyboard | K applies source edits and checks exit status and diagnostics. Swift owns viewport and focus state. |
| simulator/fields.rs programs | at_fields_states, at_fields_launch, at_fields_qualify | The scene producer owns revisions. K checks the ordered state changes and chooses the launch arguments. |
| simulator/notes.rs prepare, case_names | at_fields_notes_step, at_fields_notes_compare | K selects steps and compares single observations, including Back counts. Rust retains the engine, TOML, reply files and press handling. |
| simulator/products.rs comparison_programs, install_cases | at_fields_product, at_fields_awaited, at_fields_fixture, at_fields_map, at_fields_identity, at_fields_launch | K checks revision summaries, names, link maps, identifiers and launch bytes. Rust retains the scene producer and bundle. Installation and signing are host boundaries. |
| simulator/products.rs re-export qualify | devices/oracle/fixtures.lsrk | The devices group owns qualification.rs. |
| simulator/schema.rs Operation (field, action, apply), base, operations, case, named | at_fields_schema_prepare, at_fields_for_pairs and the scene producer | K chooses preparation order, visits pairs and singles through a callback and records counts. Rust owns tables, closures, acknowledgements and JSON revisions. |
| simulator/schema.rs simulator_cases, CLIP_READER_CASE | at_fields_schema_sample, at_fields_awaited | K owns the sampling cursor and owned copies. The caller lends indices and names. |
| slider.rs (private tests) | at_fields_slider, at_fields_symbols, at_selection_slider, at_emit_control_hooks | K checks product selection, source mutation and probe results. The host links and runs binaries. |

## Running the checks

Use the pinned Laser and Rust toolchains. Set LASER, LASER_LEAN_CHECK,
LASER_CACHE_DIR, K_PIN, EXACT3_PIN and CARGO_TARGET_DIR in the environment.
Point RUST_TREE at a disposable checkout of the Exact3 pin. Cargo uses its
offline lock file and Rust 1.100.1. The portable pass requires Node.
The SDK pass needs Xcode and the simulator SDK. On Linux the check records
the SDK and exact-macos exclusions. Set AT_SDKROOT only to override native
SDK discovery. All modes write under CARGO_TARGET_DIR/apple-fields.
Review the files in its reports subdirectory before copying any to this
directory. No mode updates committed files.

| Command | What runs |
| --- | --- |
| `./check.sh` | Re-harvest and compare the Rust vectors, build with Lean, run the three native arms and Wasm, compare 12 million generated inputs, check mutation records, compile SDK probes where available and challenge each adapter at runtime. Reuse the Cargo record only on a matching host, pins, K and adapter. Write reports/evidence.json. |
| `./check.sh full` | The same check with fresh stock and linked Cargo runs and all bypass controls. The library and dependent failures are recorded even when the comparison finds no regression. |
| `./check.sh build`, `./check.sh replay` | Build the standalone library or replay committed vectors without the Rust checkout. |
| `./check.sh harvest` | Write only the newly harvested corpus to reports/vectors.jsonl and stop. |
| `./check.sh generated`, `./check.sh bridge`, `./check.sh sdk`, `./check.sh integrate` | Run one supplemental check. |
| `./check.sh audit` | Validate mutation inputs and rerun changed files with kmutate, seed 1, at most eight faults per file, one job. |
| `./check.sh bench` | Seven alternating optimized batches and a second Rust control. See benchmark.json for time and peak resident bytes. |

## Boundary and accounting

Only budget.lsrk goes into the lead’s production order. Each fixture job
owns its unpublished output arena. The caller supplies borrowed byte spans
and retains each host result until consumed. A failed XCTest operation
records its first error handle. An undersized destination leaves the stage
unchanged. Discard scratch after each case. The joined scratch build takes
whole declarations from controls, selection and devices in provider order.
It checks the eight vendored base files against the newest snapshot.

The oracle has 1,982 lines of Rust, Python and JavaScript plus 602 lines
of K fixture code. The adapter directory adds 110 lines including its
probe. It reuses 67 lines of the selection plan projection with
checked lengths in scratch.
Generated bindings, generated cases, vendored sources, the oracle and
adapter do not count toward the 5,199 assigned lines.

The adapter replaces native_hints, native and literal_string in a
disposable copy. K computes those three answers from plan projections.
Rust supplies foreground blur and press haptics. This is evidence for the
provider calls only. A script can reproduce a host failure without running
UIKit. No live simulator, XCTest, stamp or device qualification is claimed.
