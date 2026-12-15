# Module expansion

The group implements the three private modules at the CLI boundary. All
ten crate-visible items are listed below. The table defines the interface.
[Coverage](coverage.csv) records the current implementation.

| Rust item | K entry | Owner |
|---|---|---|
| modules::desugar | cli_desugar | Expansion owns staged syntax rows, generated shapes, calls, state reservations and ordered errors. |
| modules::records | cli_module_records | Expansion creates the platform rows and then the options row. |
| modules::same | cli_module_same | Borrowed comparison of two syntax types. |
| modules::written | cli_module_written | Expansion owns the formatted text in the byte loan. |
| modules::error | cli_module_error | Expansion owns a use-pass diagnostic with a borrowed span identity. |
| module_events::outer_event_names | cli_outer_event_names | Synchronous view over outer attributes in source order. |
| module_events::bind | cli_bind | Binding owns attribute removal, parameter inference and handler slots. |
| shape_schema::tool_inputs | cli_tool_inputs | Expansion owns the per-module unique input list and replacement substitute text. |
| shape_schema::schema | cli_shape_schema | Schema builder owns the active shape path, JSON and error text. |
| shape_schema::rewrite | cli_shape_rewrite | Expansion owns rewritten option values and ordered errors. |

Use the [group plan](../PLAN.md) for loans and status codes. The graph
retains the input file and scopes throughout the pass. K uses zero-based
IDs and UTF-8 bytes. The caller provides disjoint initialized storage,
consumes only a published root and then releases all loans. On capacity
failure retry from the original input. Ordinary diagnostics preserve the
order in which the pass encounters them. A trap discards the attempt.

Run `./check.sh` with the port environment and RUST_TREE pointing to
the pinned Rust tree. Use `./check.sh bench` for paired raw samples.
The test groups keep the original Rust assertions. Oracle and adapter
scaffolding currently have 58 and 50 Rust lines respectively.
