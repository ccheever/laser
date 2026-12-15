# Contract output publication, surfaces and manifest reach

This is the publish group of the [CLI plan](../PLAN.md). See
[coverage.csv](coverage.csv) for implemented scope. The table specifies
the interface before implementation, including crate-private callers.

| Rust item | K entry | State and release |
| --- | --- | --- |
| publication::publish_plan | cli_publish_plan | The publisher appends the plan after the supplied outputs. Caller retains the bytes until settlement. |
| publication::publish_plan_output | cli_publish_plan_output | The publisher selects destinations, issues effects and owns the transaction through commit or recovery. An absent plan preserves the primary. The host holds file handles and executes each request. |
| surface::SURFACE_ARGUMENTS_FILE | CLI_SURFACE_ARGUMENTS_FILE | Immutable UTF-8 path in the module. |
| surface::arguments | cli_surface_arguments | The reader owns the declaration result until it publishes a complete sorted map or a diagnostic. |
| surface::keys | cli_surface_keys | The reader discards the entire warning map after any unreadable entry. |
| surface::newer_rust | cli_surface_newer_rust | Uses the default declaration. |
| surface::newer_rust_than | cli_surface_newer_rust_than | The scan owns the best path and timestamp. The host lends directory entries and metadata. |
| surface::shape | cli_surface_shape | The validator borrows plan resources and returns the first lint in plan order. |
| reach::from_manifest | cli_from_manifest | The pass borrows syntax and a declared manifest. The caller owns the plan. Hatches, substitutes and tool faces update in order and the final app ID commits last. |

The two integration files exercise the driver, lowering, code generation,
command and plan decoder. They stay Rust. Their status depends on which
of those producers actually run in K.

Use the port environment with RUST_TREE pointing to the pinned Rust tree.
Run `./check.sh` for evidence and `./check.sh bench` for paired samples.
The benchmark compares optimized Rust and K selection of the newest
eligible game source, including equal timestamps. Alternate order after
warmup and keep raw elapsed times and memory observations. No shipping
performance decision follows from this workload.
