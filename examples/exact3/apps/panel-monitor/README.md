# Panel monitor

| Rust surface | K counterpart and owner |
|---|---|
| build.rs, PLAN | panel_build requests path compilation and plan publication. Cargo owns the immutable embedded bytes. |
| Machine, root, history, Calls::call | panel_call, panel_file, panel_read, panel_slot and panel_stats select files, parse readings and publish stats or an error. The host supplies file contents and owns paths and Answer. |
| History, Default, add, picture | panel_add, panel_dimensions and panel_picture own the bounded ring, redraw state and rasterization. The caller holds storage and consumes the published picture. |
| flipper, PANEL, KEYS | panel_config supplies size and ordered key mapping. |
| on_the_panel, socket | panel_host, panel_callback and panel_message order configuration and select socket failure. The host registers closures and owns the thread and environment. |
| leave, type_text, post | panel_request, panel_post and panel_reply construct requests and interpret responses. A Unix host owns stream operations and closure. |
| string_field, encoded | panel_field and panel_encode write decoded or escaped bytes into caller storage. |
| main | panel_main, panel_main_text and panel_cli_error select frame, Wayland or error. The host performs I/O and drives Exact Linux. |

K chooses each compiler, file, argument, socket and display request, consumes success or failure, and formats public errors. The adapter performs OS operations, hosts foreign callbacks and threads, projects Rust values and passes the opaque platform error detail back to K. K owns the seven read completions, output order and 120-sample ring. A short picture buffer preserves the dirty flag. The host owns the allocated pixels, thread lifetimes, file descriptors and Wayland service.

The unmodified suites exercise Unix sockets and files. A second harness replaces only the OS endpoints and answer sink in scratch copies. It compares a million generated cases per entry, including complete request bytes, HTTP refusals, optional keyboard text, calls, readings and picture results. The Unicode whitespace predicate is checked over all scalars. Floating results compare by bits except for NaNs, which compare by class. The frame test runs headless. A live Wayland session was not exercised.

## Reproduce

Use the pinned lane environment. Set `RUST_TREE` to the Exact3 checkout and keep build products under `CARGO_TARGET_DIR`. The [evidence](evidence.json) records the compiler and Rust versions, commands and counts. The check compares shared files with the newest published base snapshot. It validates every named test in the compiler’s version 2 report. A timeout, missing test or incomplete entry fails the check, including during fault injection. [Source order](oracle/order) describes the join.

- `./check.sh` runs locked offline Cargo tests, regenerates the answers in scratch, checks the committed vectors, runs the native, sanitizer, Pilot and Wasm replays, and checks the adapters. Each early-return control must change an observed result or fail a test. A separate control must detect a correct Rust answer that skips K on one branch. See the [audit response](AUDIT-RESPONSE.md).
- `./check.sh k` builds native and Wasm with Lean without reading the Rust checkout.
- `./check.sh replay` joins the sources and tests the copied tree against committed vectors on Wasm. From the crate directory run the following for each implementation file, including files that contain only constants.

```sh
kmutate lib.lsrk --root . --run 'python3 oracle/check.py replay'
```

[Mutation results](oracle/kmutate.tsv) list the sampled faults. `./check.sh bench` prints paired timings and allocation totals. See [research](research.md) for limitations.

[Coverage](coverage.csv) stops at rung 2. The crate's own tests pass through K. No real dependent at the pin supplies the additional suite required by rung 3.

[Equivalent mutations](mutation-survivors.tsv) explains the two surviving changes.

## Scaffolding

The local harness and benchmarks use 789 Rust lines, 409 Python lines, 13 JavaScript lines and 4 shell lines. The application adapter adds 382 Rust lines. The private K tests use 255 lines. These counts exclude generated bindings, vector data and vendor code.
