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

## Schema loans

The input and output builders take the grammar and a row offset.
They borrow the row for a single call, including its global flags.
xcli_input writes compact JSON with sorted object keys. Its required
argument list preserves declaration order, including duplicates.
xcli_output also borrows a u32 parsing tape and two private byte buffers.
It uses the envelope in envelope.lsrk and the original diag data in
vendor/diag/data.lsrk. The check compares both constants to Rust.

A successful call returns the written length. Discard all bytes on a
negative result. Grow the output and scratch on −1. The remaining
codes indicate invalid output JSON (−2), a record definition collision
(−3), invalid refused JSON (−4) or missing immutable fields (−5).
The adapter turns these last four codes into Rust panics. It does
not reproduce every parser-specific panic string.

## Operation listing

xcli_row borrows a single row and builds both schemas in the same
output. xcli_operations looks up a verb or visits all rows in order.
It also owns the budget, global flags, host names and parser refusal
list in the result. It counts verb bytes for the maximum width and
Unicode scalar values for the padding of each cell. Scratch is reused
across rows. The operation and help handlers both consult the original
invocation to locate a misspelling and provide fixes.

The Rust harness calls the original operation handler. Its 60 outcomes
are concatenated in ops.bin with offsets and arguments in ops.json.
Both files are compared byte for byte on each full run. Rust converts
K's finished result back into an Outcome for the original callers.
