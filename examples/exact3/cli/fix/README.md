# CLI fix

The invocation owns the input records, their ordered edits and the
completion log. It borrows the original file names and record data for
the whole call. An item keeps both the spelling and the resolved identity.
A completed row retains the first spelling. Edits with the same identity
and different outcomes must remain separate. Preserve record order even
when the input has consequences nested below other records.

| Rust | K | Lifetime and result |
|---|---|---|
| model::File, Reason, Written, Outcome, Asked, Item | xcli_f_item, xcli_f_word | Typed offsets into one read-only invocation loan. The file identity is an OS path. |
| model::Row, rows, Counts, counts | xcli_f_group, xcli_fix_rows | One writable array holds the first item and ordered member indices for each file and outcome. |
| model::without_edits, next, artifacts | xcli_f_remaining, xcli_f_next, xcli_f_artifacts | Keep references to records, commands and applied rows through publication. |
| model::findings, result, text | xcli_f_findings, xcli_f_result, xcli_f_text | Derive the report from decided items. Discard short or failed output. |
| replace::Failure, rename, rehearse, replace | xcli_fix_replace | Own the sibling name and output handle until rename, rehearsal or cleanup. The host performs the requested effect once. |
| file::io_detail, decide | xcli_fix_file | Reject unsuitable metadata before reading. Own the plan and check the current revision again immediately before replacement. |
| run | xcli_fix, xcli_fix_step | Hold the command, records, plans and completed outcomes until a complete result or refusal can be published. |

This is the interface plan. Only the rows supported by evidence in
the coverage ledger count as implemented. The four original test files
remain Rust. All file effects in tests use private scratch directories.

## First implementation

The rows loan has a twelve-byte header followed by length-prefixed
strings and offset lists. The first two words point to items and
records. These are projections from trusted typed Rust values. K groups
items by the full outcome and the components of the resolved Unix path.
It builds one linked list per row in 5 + 4n writable words. An index
back into the original loan preserves the first path and the identity
of each member. The projections share the parser's byte writers.

Run `./fix/check.sh` at the CLI root to recapture the model, compare
all lists and check the stored vectors. Query zero projects everything.
Queries one through four produce counts and row membership, JSON, text
and artifacts respectively. A short output or work slice returns −1.
Discard the unpublished result in full. Rust materializes foreign
values and retains references to the original items. Queries five through seven give error records without edits, ordered next
commands and findings. The third header word refers to optional
producer arguments. K decides which original record, range, fix or
outcome can be reused and supplies the bytes of new fields. The Rust
adapter maps indices back to the original loans and constructs the
foreign values. The host still owns all file operations.

## Replacement

The six writable u64 words passed to xcli_fix_replace hold the pending
request, sibling attempt, accepted byte count, result, operand and first
failed operation. Keep the name, initial revision and replacement bytes
stable until completion. Start with zero state. Retry a short loan (−1)
with the same reply. Discard the invocation on protocol error (−2).
A terminal zero returns the status and leaves a consumed state.

K chooses the sibling name, permissions, write offset and length, when
to reread the original, and when to commit or discard the copy. The
host keeps native handles and the original errors by operation. It
performs exclusive creation, copy, owner change, permission changes,
open, a single write, sync, close, read, the supplied finish action or
unlink on request. A failed owner change is best effort. A failed
cleanup cannot replace an earlier error. In a rehearsal the finish
action unlinks the sibling. The test harness runs inside its temporary
directory. It compares the untouched replacement module and the same
six Rust tests linked with the K adapter on macOS.

## File decisions

xcli_fix_file accepts the edits for one resolved path. Its private
typed input contains an edit count and, per edit, a revision and
replacement count followed by pairs of u64 offsets and the replacement
text. Counts and byte lengths use little-endian u32. All these edits
have the same resolved name. Represent it once as an empty name while
the diagnostic planner works. The invoking group retains each original
spelling for the report.

The six state words hold the pending operation, result length, outcome,
reason, plan length and written byte count. K requests metadata and can
stop before any read. After a read it builds a private diagnostic tree
and calls the unchanged plan, publish and revision functions under
catalog/vendor/diag. The planner writes a complete proposal before K
requests replace or rehearse. The host supplies the native metadata
handle and performs the effects. Keep the plan through completion.
When the controller returns −1, grow the work loans, retain state and
resubmit the current reply. No request has been issued. A terminal zero
publishes a revision or a diagnostic detail and consumes the invocation.

## Ordered decisions

The schedule input is a typed diagnostic forest. K walks the unchanged
operation crate's consequence links, then enumerates every edit in fix
and file order. The output contains a parent and child index for each
record followed by record, fix, file and applicability for each item.
The caller holds all original records until publication. It can borrow
the referenced fields without storing pointer identities in K.

xcli_fix_identity first supplies the path for canonicalization. Feed back
the returned OS bytes or a failed lookup. The latter drops redundant
separator and dot components but retains parent parts. The current
adapter uses Unix path bytes. xcli_fix_groups then owns a list per
identity in first machine-applicable order. Each completion maps to
every member of that list. A reader-only edit receives its own reason.
K supplies both the group numbers and skipped details. The host carries
out the ordered file calls and translates indices back to native fields.

Run ./fix/check.sh bench at the CLI root for file and order
measurements in addition to the projections.

## Reading records

xcli_fix_read controls selection of stdin or a file, read sizes, retry,
the 16 MiB limit and closing the file on either success or failure.
The five u32 words are request, accepted byte count, next read size,
failure and input kind. Start zeroed. Feed back reply 0 with the
read count, 1 for missing, 2 for other I/O errors, 3 for interruption.
After a successful full-size input one additional byte distinguishes
EOF from refusal. K never requests a close on stdin.

xcli_fix_records runs the base pull reader to completion, including
trailing whitespace. It selects the last matching findings and receipt
keys after unescaping them. An argv must be an array of strings. The
eight result words are status, two source ranges, a point offset and
its line and column. Discard all eight on −1 and grow the byte loan.
xcli_fix_malformed supplies the location choice, exact text, expected
input, remedy and actual value.

## Diagnostic decoding

xcli_fix_decode takes a selected JSON range and a schema number. Code
20 selects a forest and 29 selects an argument list. K validates fields
with the same diagnostic reader as the catalog. It restores declaration
order, inserts absent optionals and emits schema codes, counts, strings,
u64 values and action tags in preorder. The decoder follows indices to
parents and siblings. Its work stack uses no recursive host calls.

A negative result asks for larger scratch. A positive count is the
required output length. The adapter constructs native values from
these fields. For ordinary records the scheduler borrows the selected
input bytes, including escaped keys. The command does not have to
serialize the forest again. On zero, xcli_fix_normalize walks
the selected JSON in K. It accepts positional structs and enum maps,
keeps the last occurrence of each decoded key and checks fields in
the same order as the Rust Value reader. The response starts with
a little-endian ordinal. All ones precedes a normalized array for
xcli_fix_decode. Otherwise the ordinal identifies the first failed
record and the remaining bytes give its exact error. A short output
returns −1. Keep all scratch private until the call succeeds.
No file is scheduled before the entire records input succeeds.

## File storage

file_name.lsrk binds a spelling and an opaque canonical path after
the host lookup, preserving fallback components on lookup errors.
The scheduled file is a byte-store offset. Reading it for the group
decision borrows a path. File and PathBuf values are materialized
when the public typed result is requested. The Rust oracle renders
its original inputs independently. The typed model uses K to publish
the offsets for both fields in the projection buffer.

## Requested edits

asked.lsrk replaces the Rust tuple list with the original schedule
and a column of file offsets. The shared K owner supplies pending
edits in order and copies the level and identity into the grouping
packet as path lookups finish. A failed reservation never consumes
an edit. All three loans stay alive through file decisions.

## Item list

item.lsrk indexes the final group packet once. The index and
packet are borrowed together to produce the Rust-facing Item
values. A skipped edit borrows its length-prefixed detail. Other
edits carry one-based references to the file decisions. K also
publishes the item rows and offset table used by the projections.
The independent stock serializer still feeds the same rows.bin.

## Outcome storage

The file controller passes terminal decisions to xcli_outcome_save
in file order. The outcome table and payload bytes stay live until
xcli_outcome_get resolves every item. The same file decision can
serve several edits. Reader-only reasons borrow the grouping packet.
See [the shared API](../EXPORTS.md) for the tags and failure contract.

## Reason and write receipts

For a typed Rust item the adapter lends the original strings to
xcli_reason_store or xcli_written_store. K returns the offsets used
by xcli_item_append. Rehearsal preserves the proposed byte count
and revision. A failed item carries the full diagnostic identity.

## Row loans and foreign result construction

xcli_fix_counts and xcli_fix_row read projection 1. K chooses the
representative item and exposes member ordinals in input order.
xcli_fix_value consumes the complete JSON from projection 2. K uses
base_pull and base_unquote to publish constructor tags, strings
and unsigned counts. The only numeric domain is u32. The adapter
maps those constructors to Value. No JSON decoder runs in the model
adapter. Return −1 to retry on short output or −2 to reject an
unexpected token. Discard partial output on either failure.

Run python3 -B fix/oracle/projection_sample.py from the crate root
to isolate the three exports on Wasm. The model tests still compare
the complete bytes from the independent Rust projections.

## Controller loans

xcli_fix_selection publishes the records and optional producer ranges.
xcli_fix_decisions and xcli_fix_request choose each file and member
list. The Rust shim resolves only the requested ordinals and executes
the individual operations of the file controller. The response count
prevents reissuing an earlier request.

## Diagnostic compatibility checks

The Rust oracle feeds 1,334 arrays into both serde and K. For success
it reads the K reply through the actual foreign constructors. For
refusals it compares both ordinal and message. The first 29 rows in
oracle/normalize.jsonl and 57 named by index in normalize_edges.jsonl
also run under laser test and Node. The Wasm harness tries every
undersized output capacity from four bytes to one short. From the
CLI root, python3 -B fix/oracle/normalize_sample.py isolates the Wasm
calls for a mutation sweep. Its temporary build retains only reachable
declarations from the joint source.
