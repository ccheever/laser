# Panel monitor

| Rust surface | K counterpart and owner |
|---|---|
| build.rs, PLAN | panel_build requests path compilation and plan publication. Cargo owns the immutable embedded bytes. |
| Machine, root, history, Calls::call | panel_file and panel_stats select files, parse readings and publish stats or an error. The host supplies file contents and owns paths and Answer. |
| History, Default, add, picture | panel_add and panel_picture own the bounded ring, redraw state and rasterization. The caller holds storage and consumes the published picture. |
| flipper, PANEL, KEYS | panel_config supplies size and ordered key mapping. |
| on_the_panel, socket | panel_host orders configuration and selects socket failure. The host registers closures and owns the thread and environment. |
| leave, type_text, post | panel_request and panel_reply construct requests and interpret responses. A Unix host owns stream operations and closure. |
| string_field, encoded | panel_field and panel_encode write decoded or escaped bytes into caller storage. |
| main | panel_main selects frame, Wayland or error. The host performs I/O and drives Exact Linux. |

The benchmark compares percent encoding the same mixed Unicode query into owned strings.

This is the target interface. See coverage.csv for verified work. Set RUST_TREE to the pinned Exact3 root and supply LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR and CARGO_TARGET_DIR. Run ./check.sh and ./check.sh bench. Compare alternating optimized samples by median paired difference with a repeated Rust control. Keep shipping Rust until a win survives uncertainty on all primary and integrated workloads.
