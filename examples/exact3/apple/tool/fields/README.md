# Apple field fixture replay

The fields assignment contains nine Rust test files and no library sources.
The test modules stay in Rust. This table fixes the intended boundary before
implementation. See coverage.csv for what actually runs. Names below are
relative to apple/tool/tests.

| Rust module and externally visible items | K counterpart or pending dependency | Ownership |
| --- | --- | --- |
| fields.rs (private tests) | at_selection_native_hints, at_fields_queue, at_fields_launch | The selector borrows a plan. K checks Swift ordering and schedules launches. The build owns stamped bundles. |
| fields/completed.rs (private tests) | at_fields_budget, at_fields_checkpoint | Each walk owns ordered observations. K skips the initial snapshot and charges later work. The host owns UIKit and the filesystem. |
| fields/xctest.rs run_field_xctest | at_fields_xctest | K constructs ordered requests and filters output. The caller lends device ID, test name, project root, product directory and Burst.swift. The host executes file and child operations. |
| ios_keyboard_resize.rs (private test) | at_fields_keyboard | K applies source edits and checks exit status and diagnostics. Swift owns viewport and focus state. |
| simulator/fields.rs programs | at_fields_states, at_fields_launch | The scene producer owns revisions. K checks the ordered state changes and chooses the launch arguments. |
| simulator/notes.rs prepare, case_names | at_fields_notes_step, at_fields_notes_compare | K selects ordered steps and checks observations. Rust retains the engine, TOML and reply files. |
| simulator/products.rs comparison_programs, install_cases | at_fields_product, at_fields_launch | K verifies temporal changes and drives device requests. Rust retains the scene producer and bundle. |
| simulator/products.rs re-export qualify | devices/oracle/fixtures.lsrk | The devices group owns qualification.rs. |
| simulator/schema.rs Operation (field, action, apply), base, operations, case, named | at_fields_schema_prepare and the scene producer | K chooses preparation order. Rust owns tables, closures, acknowledgements and JSON revisions. |
| simulator/schema.rs simulator_cases, CLIP_READER_CASE | at_fields_schema_sample, at_fields_product | K owns the sampling cursor and owned copies. The caller lends indices and names. |
| slider.rs (private tests) | at_fields_slider, at_selection_slider, at_emit_control_hooks | K checks product selection, source mutation and probe results. The host links and runs binaries. |

Run ./check.sh with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR
and RUST_TREE set. The build mode needs no Rust tree. Each test owns a new
job. Discard unpublished scratch on refusal. A recorded host response does
not establish a successful simulator run.

The baseline workload is the completed walk publication budget. Measure
alternating optimized Rust and K batches on identical numeric rows, including
the return value, with a repeated Rust control. Record elapsed nanoseconds
and process peak resident bytes. This does not measure end-to-end UIKit time.
