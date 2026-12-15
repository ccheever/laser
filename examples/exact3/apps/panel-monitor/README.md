# Panel monitor

| Rust surface | K counterpart and owner |
|---|---|
| build.rs, PLAN | panel_build requests path compilation and plan publication. Cargo owns the immutable embedded bytes. |
| Machine, root, history, Calls::call | panel_call, panel_file and panel_stats select files, parse readings and publish stats or an error. The host supplies file contents and owns paths and Answer. |
| History, Default, add, picture | panel_add and panel_picture own the bounded ring, redraw state and rasterization. The caller holds storage and consumes the published picture. |
| flipper, PANEL, KEYS | panel_config supplies size and ordered key mapping. |
| on_the_panel, socket | panel_host orders configuration and selects socket failure. The host registers closures and owns the thread and environment. |
| leave, type_text, post | panel_request, panel_post and panel_reply construct requests and interpret responses. A Unix host owns stream operations and closure. |
| string_field, encoded | panel_field and panel_encode write decoded or escaped bytes into caller storage. |
| main | panel_main selects frame, Wayland or error. The host performs I/O and drives Exact Linux. |

The benchmark compares percent encoding the same mixed Unicode query into owned strings.

## Running and scope

The adapter performs filesystem and socket operations, materializes Value and Picture, and owns callbacks and threads. K selects the next operation and commits sample and redraw state. Only the immutable key table and dimensions are projected from K at build time. The Contract compiler still produces the plan. A Linux display was unavailable.

Use the pinned Exact3 checkout as `RUST_TREE`. Supply `LASER`, `LASER_LEAN_CHECK`, `LASER_CACHE_DIR` and `CARGO_TARGET_DIR` from the lane environment.

- `./check.sh` rebuilds the oracle, compares frozen vectors, runs Native, ASan/UBSan, Pilot, Wasm, mutations and the Rust adapter tests, then writes [evidence](evidence.json).
- `./check.sh k` builds the native and Wasm libraries with Lean without requiring the Rust checkout. [Source order](oracle/order) lists the joined inputs.
- `./check.sh bench` prints paired samples. [Research](research.md) records the comparison and its limits.

[Coverage](coverage.csv) stops at rung 2. No other crate at the pin depends on this app. The upstream tests run unchanged through the adapter. They cannot supply the missing downstream suite.

Local scaffolding has 366 Rust harness and benchmark lines, 340 Rust adapter lines, 198 Python lines, 13 JavaScript lines, 4 shell lines and 68 private K test lines. These counts exclude frozen vectors, generated bindings and vendor code.
