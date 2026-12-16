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
| build script | xcli_build_table, xcli_catalog | Table reader owns validation and declaration order. Host owns filesystem calls and linkage. |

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

K canonicalizes each supplied value once at its original depth.
Only keys and placeholders enter the envelope sort. After sorting,
K fills these positions with the canonical bytes. xcli_value_tokens
describes the foreign Value constructors and scalar spans for the
completed output and operation row. The Rust bridge materializes that
enum. This avoids imposing a second depth limit on the combined
document. A floating-point span represents K's shortest round-trip
spelling of the final number.

A successful call returns the written length. Discard all bytes on a
negative result. Grow the output and scratch on −1. The remaining
codes indicate invalid output JSON (−2), a record definition collision
(−3), invalid refused JSON (−4) or missing immutable fields (−5).
For malformed output, a shadowed definition or a malformed refused
result, xcli_schema_error returns the UTF-8 panic payload. It reads
the original row and owns the diagnostic cursor. For parse errors it
lends XcliParseFailure at offset 4, including the label and original
reader message. EOF has a zero-width span. Other errors cover the
byte at the reported column. A definition collision has no parser
record and keeps its own panic text. The Rust bridge
raises that panic. The record and envelope are static inputs. Their
bytes are checked against Exact3 before any release comparison.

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
The digest comes from that port’s snapshot. The CLI uses the 16-word
TOML reader from base 007.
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
xcli_metadata issues each Git and file query in order.
xcli_git_text converts the raw Git reply to UTF-8 with replacement. The host keeps a
fresh completion log per invocation. It performs the requested read,
returns the status and bytes, and prints completed directives once. It
also supplies the table bytes and persists the completed source. The
overlay replaces the entire original build script. Shipping Rust stays
unchanged. xcli_build_table consumes the original reader events. For malformed
TOML it writes the shared XcliParseFailure at byte 4 of the failure
loan, followed by the path and original message. Syntax spans use
the reader offset and width. Descriptor failures use the offending
key or value span. The unlocated recursion error uses two all-ones
offsets. The raw TOML entry keeps the first invalid UTF-8 offset and
omits the source excerpt if the byte loan fails before decoding.
K renders stderr and selects exit status 1 for
either parse failure. No error reparse or status selection crosses
the ABI.
types.lsrk also writes the Rust Debug spelling of generated literals.
The Rust host writes the returned bytes. OS errors during environment
access, reading and persistence still go through Rust unwrap.

The diagnostic table uses DG_ROWS at runtime. The original ingestion
source remains in vendor/diag. The joined copy ingest.lsrk steps through
16-word events and uses the matching parent offset. The unchanged
reader, position and diagnostic files live under vendor/toml. The
checked concatenation in vendor/base/dg_reader.lsrk lets the lead's
driver inline private number and text helpers for Lean certification.

## Fixtures and integration

oracle/fixtures.rs borrows all CLI entries in catalog order, recreates
their input and repair trees under scratch and captures the original
parser packets. The K replay checks 44 commands, including the SDK
and signing cases. The archive replay also covers the raw argv,
panic and output-error files. oracle/suites.py runs the unchanged
fixture test as part of the whole CLI suite, then exercises the CLI
binary through exact-session-verify. The Rust process and non-catalog
handlers stay in place in this focused overlay. The CLI's K parser
and manual supply the command loan and help text. The check records
stock failures and requires the same case names, outcomes and selected
failure output from the adapter.

## Group interface and verification

Run `./check.sh` in this directory with the lane environment and
`RUST_TREE` pointing at the pinned Exact3 checkout. Use `./check.sh k`
for committed replay, Lean and Wasm without Rust sources, and
`./check.sh bench` for paired samples. The group ledger covers only
the seven paths in GROUPS.tsv assigned to catalog. The public Rust
functions are listed above. The build script also calls xcli_metadata.
Its host owns the completion log and K owns the query cursor and
directive bytes. The private test helpers and fixture test stay in Rust.

The Rust harvesters, generated comparisons and trial driver total 552 lines.
The Rust ABI adapters total 352 lines. These are scaffolding.
The lead supplies the shared join, manual, parser and typed loan bridge.


Use `./check.sh diff` for the independent harvest and native adapter
comparison, `./check.sh faults` for the directed mutants, and
`./check.sh integration` for the private Cargo overlay. The full
check records the compiler version from the running binary. The
sampled kmutate check hashes the compiler, scripts, vectors, vendors
and joined sources. A stale digest triggers a new sample of types.lsrk and failures.lsrk,
the two K files changed to adopt the shared record.

The differential and full checks also run oracle/generated.rs with seed
7171. The harness puts the original build.rs inside a private Rust
module so the same typed TOML reader can run in process. For accepted
tables it uses the original emission statements with a generated
summary. Four extra cases query toml::de::Error::span directly. The
schema comparison lends the first grammar row with no target and a
generated output, then compares the complete serialized Rust value
or the reader's error and the enclosing panic. A third comparison
uses raw Git replies. The report counts successful and refused inputs
for TOML and JSON and valid and lossy input for Git.

The build probes independently replace replies for metadata, Git
text and table generation before checking the host's exit, output
and persisted table. The schema controls compare panic payloads
through the Rust adapter before and after changing K's answer.
The typed controls also inject a distinct valid return value into
each schema and operation entry.
