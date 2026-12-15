# CLI catalog

Use the unchanged XcliGrammar and XcliOp layout in ../PLAN.md. Each
handler receives typed loans from a single invocation. Only the owner
may publish its complete result. A negative result signals refusal of
the loan. Discard it and grow on −1. A normal refusal of a user command
uses the same ordered diagnostic transfer as the parser.

| Rust | K | Owner |
|---|---|---|
| ops::version::run | xcli_version | Catalog counts rows and formats the JSON and terminal result. The caller lends package version and op and diag metadata. |
| ops::help::run | xcli_help | Catalog selects top, per-verb or unknown. It borrows the manual writer and parser's diagnosis. |
| schema::input, output | xcli_input, xcli_output | Catalog constructs the schemas. Each call borrows grammar, record and envelope bytes. |
| ops::operations::row, run | xcli_row, xcli_operations | Catalog selects rows, composes schema and publishes JSON and table text. |
| ops::explain::run | xcli_explain | Catalog looks up a diagnostic and borrows its fixture data until return. |
| build script | xcli_catalog | Table reader owns validation and declaration order. Host owns filesystem calls and linkage. |

This table specifies the boundary. Only entries with evidence in the
CLI coverage sheet count as implemented. The fixture test remains Rust.
