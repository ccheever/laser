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

## Diagnostic archive

xcli_explain borrows the immutable diagnostic TOML and a framed archive
of the original names, input bytes, record JSON and repaired files.
The Rust generator copies each field without formatting it. K reads
the table, selects the matching fixture, replaces invalid UTF-8 in file
text, parses and renders the record and builds both output channels.
Unknown names use the parser's original range and distance functions.
The owner lends node storage, decoded bytes, JSON tape, one temporary
file buffer and output. Negative one requires more space. Negative two
signals an invalid immutable archive. Neither publishes an outcome.

The catalog vendors the rest of the needed diag modules unchanged.
The digest and 13-word TOML reader come from that port's snapshot.
The reader needs its private number and Unicode helpers in one module
to prove no allocation. The staging step in oracle/diag_reader.py at
the CLI root keeps the original base field declarations imported once.

## Build script

xcli_catalog receives untrusted TOML, a platform bit, a mutable event
tape and a decoded byte buffer. It validates shape, names, declarations,
host rules, integer bounds and schemas in K. It writes a u32 outcome
and the generated Rust table or a semantic error. Only a complete result
is publishable. A negative result signals short storage (−1), TOML
syntax (−2) or a type mismatch (−3). The oracle runs the pinned build
script executable in a private directory with the same input. It
compares both platform tables and semantic errors byte for byte.

The experimental Cargo overlay links a separate host executable to K.
xcli_metadata issues each Git and file query in order. The host keeps a
fresh completion log per invocation. It performs the requested read,
returns the status and bytes, and prints completed directives once. It
also supplies the table bytes and persists the completed source. The
overlay replaces the entire original build script. Shipping Rust stays
unchanged. This remains a partial build port. Syntax and type failures do not yet reproduce the
original source excerpts. Rust debug string escapes can differ for
control and nonprinting characters in synthetic rows. The frozen table
uses only the shared forms.

The diagnostic table in the 0b618a2e6 snapshot includes DG_ROWS.
The linked diagnostic reader now consumes that precomputed table
at runtime. The 13-word TOML events still feed the operation table
generator. Keep the matching reader from diag/vendor/toml. The 16-word
layout in the separate base snapshot uses different field offsets.

## Group interface and verification

Run `./check.sh` in this directory with the lane environment and
`RUST_TREE` pointing at the pinned Exact3 checkout. Use `./check.sh k`
for committed replay, Lean and Wasm without Rust sources, and
`./check.sh bench` for paired samples. The group ledger covers only
the seven paths in GROUPS.tsv assigned to catalog. The public Rust
functions are listed above. The build script also calls xcli_metadata.
Its host owns the completion log and K owns the query cursor and
directive bytes. The private test helpers and fixture test stay in Rust.

The original Rust harvesters and trial driver total 263 lines.
The original Rust ABI adapters total 276 lines. These are scaffolding.
The lead supplies the shared join, manual, parser and typed loan bridge.
