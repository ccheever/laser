# Stable CLI interfaces

Copy the module unchanged and import its public names directly. Records
are passed by value. There are no owned pointers or retained loans.
The original `shared.lsrk` remains frozen as described in PLAN.md.

## shared/admission_context.lsrk

`XcliAdmissionContext` has fields in this order.

| Field | Type | Meaning |
| --- | --- | --- |
| route | u32 | 0 absent, 1 tools, 2 translations, 3 locales, 4 iOS style, 5 named command, 6 native clipboard, 7 style, 8 property, 9 root SVG, 10 event, 11 node, 12 explicit sites |
| suffix | u32 | Byte offset of the name in the original key |
| node | u64 | iOS node number with the full host width |
| binding | u32 | 0 absent, 1 style, 2 property |
| wire | u32 | Resolved schema wire ID, meaningful only when binding is nonzero |

* `xcli_context` takes the key and host bytes, listed, missing and shadowed flags, site count, validated iOS suffix (zero for other keys) and parsed node number. The suffix must fit the key. Shadowed denotes a plan module named copyText.
* `xcli_context_bind` edits routes 4, 7 or 8 with style and prop candidates. Use u32::MAX for absence. A miss clears route and binding and returns false.
* `xcli_context_find` checks the resolved binding and wire against a loaned row with a binding tag in 0 through 2.
* `xcli_context_call` checks an opcode for routes 5, 6 and 12. Supply name equality, clipboard membership, explicit module membership and explicit send membership in that order. The tag selects a named operation internally.

Run `./shared/check.sh` to check the importing client with three execution
modes and run its optimized Wasm export. The combined check includes it.

## shared/admission_ranges.lsrk

`XcliSourceSlot` stores `path, text` as u32 source ordinals.
`XcliAuthoredRange` stores `source, line, column, last, row` as u32.
It names a CLI result and is separate from the provider's syntax span.

* `xcli_source_slot(index)` initializes both fields to the input ordinal.
* `xcli_source_replace` edits a slot to refer to a later text for an equivalent path. The ordinal must be at least the current text ordinal.
* `xcli_authored_range(points, row)` constructs a row from four words. The whole row must be in bounds.
* `xcli_authored_find(paths, files, points, ordered, edit order)` owns a source index and the selected ranges for one call. Each file gives its byte offset and length in paths followed by its offset and length in the separate text loan. Each location has two rows of four words, preferred then fallback. Use u32::MAX for an absent source. A present preferred row wins. Ordered mode preserves duplicates and input order. Otherwise the result is a sorted set keyed by native path components, line, column, last column and source identity. Each output pair gives the chosen point ordinal and text ordinal. Allow two words per input location. The result is the pair count or u32::MAX on malformed storage or allocation failure. No offsets remain valid after the loans expire.

## shared/receipt.lsrk

`XcliReceipt` holds `kind, length` as u32. A zero tag means absent,
one an error, two a delivery manifest and three a native release.
Length excludes the one-byte tag. Provider loans expire at return.

* `xcli_receipt_empty()` makes a zero record. Call
  `xcli_receipt_choose(edit r:,state:,native:,syntax:)` with that record.
  A nonempty provider loan means a complete successful projection of
  the first JSON value. Syntax failure takes priority, then state,
  then native. The fallback is the CLI shape error.
* `xcli_receipt_store` writes that decision and its payload.
  `xcli_receipt_document` also accepts the independent end-of-input
  error, used only if the first value matched.
* `xcli_receipt_find` reads a stored tag and length. A missing payload
  or unknown tag returns the zero record. This is a private typed
  packet boundary, never a validator for arbitrary file bytes.
* `xcli_receipt_pair` requests operation 3 for two state records or
  4 for two native records. Supply two tagged packets and a mutable
  destination. The three writers return the byte count or zero for
  a short destination or incompatible pair. Failure publishes no bytes.

## shared/host_pack.lsrk

XcliHostPackSelection holds the current step (u32), followed by
stamp, simulator, explicit, pinned, parent, commit and rebuilt
(bool). Start with xcli_host_start(stamp:, simulator:, explicit:).
Call xcli_host_part for the Apple stamp label ID. While step is in
1 through 11 inclusive, pass each provider result once to
xcli_host_advance(edit s:, success:, found:, parent:, fetched:).
The caller retains all returned handles until a terminal step.

| Step | Request or result |
|---|---|
| 1–3 | Root and parent availability, core manifest, pin lookup |
| 4–7 | Probe embedded and cached paths, read explicit or selected metadata |
| 8–11 | Emit start, install the requested part, look up the directory, emit done |
| 12–15 | Default or loaded metadata, explicit or installed directory |
| 16–18 | Missing toolchain, missing install entry or provider failure |

The client in release/host_pack_client.lsrk shows the borrowed
provider transcript. Retry a short destination against that same
transcript. Do not retry the external operation.

## shared/build_options.lsrk

XcliBuildOptions holds platform (u32), profile, release, dmg,
identity, notary, export_pack, plan and destination (bool), followed
by phase, first and length (u32). Identity bytes remain borrowed.
The five platform indices follow the toolchain API, starting at web.

* xcli_build_options takes a valid platform and ten or more words.
  Word zero indicates an explicit platform. Words 1 through 8 supply
  the boolean fields in order. Word 9 is the completion phase.
* xcli_build_allowed checks the macOS-only switches before trimming
  the identity. xcli_build_identity installs a checked byte span
  for the chosen identity on macOS. Empty spans mean absent.
* xcli_build_accepts checks that the phase belongs to this platform
  and mode. Zero starts a build. Android uses 1 to 3 and web 4 to 7.
  xcli_build_release returns the release bit as a word.

## shared/step_output.lsrk

XcliStepOutput stores field (u32), status and elapsed (both bool).
xcli_step_output(status:, elapsed:) creates a cursor at zero. Call
xcli_step_next(edit state:) while the field is below eight. The result
is the new field. One through five mean event, step, phase, status and
elapsed milliseconds. The last two fields can be absent independently.
Six requests a complete line, seven requests a flush even after write
failure and eight completes the operation. The caller owns the stream.
The Apple stamp crate owns StepEvent.

## shared/sign_bundle.lsrk

XcliSignBundle holds choice and state as u32. xcli_sign_bundle
chooses 0 for unsigned, 1 for an attached signer and 2 for refusal.
xcli_sign_request(edit s:) opens one request on a signed build.
Supply xcli_sign_complete(edit s:,reply:) with 1 for success, 2
for an I/O error or 3 for a failed child. States are idle (0),
pending (1), success (2), I/O error (3) and unsuccessful exit (4).
A repeated request fails. The stamp owner retains its SignBundle
interface. The CLI owns the command, arguments and error policy.

## shared/android_staging.lsrk

XcliAndroidStaging holds step (u32) and release, custom, direct,
apple, root, staged and published (bool). xcli_android_stage starts
step 1 with the four flag decisions. While step is in 1 through 8,
use xcli_android_advance(edit s:,reply:,bytes:) exactly once per
host completion. Supply 0 for failure or absence, 1 for success or
2 for a child exit failure at step 6. An invalid reply returns false
without changing state. Only step 7 inspects the borrowed bytes via
xcli_android_package. Keep the staged directory and package alive
until a terminal step. Step 9 means published, 10 through 20 refuse.

## shared/builder_stderr.lsrk

XcliBuilderStderr holds first, end and lines as u32. xcli_stderr_tail
borrows a byte stream and returns a half-open interval ending before
its final newline. It covers the last 18 lines or the entire stream
when shorter. Decode that interval with loss replacement and pass it
to xcli_stderr_join(text:,edit dst:). This removes internal CRs
paired with LF and returns the byte length, or −1 on a short loan.

## shared/migration_files.lsrk

XcliMigrationFiles holds count and used as u32. XcliMigrationFile
holds first, end (u32) and found (bool). Start a list with
xcli_migration_empty. Call xcli_migration_add(edit files:,edit ends:,
edit store:,name:) on the length and byte loans. Their capacities
must cover the current prefix. False means no change. Grow and retry
the same input. xcli_migration_at(files:,ends:,index:) returns the
half-open byte interval for that zero-based index. Absent and empty
entries have distinct results. Retain both loans for the walk.

## shared/admission_sites.lsrk

XcliAdmissionSites holds keys, bytes and rows (u32). Start with
xcli_sites_empty. Use xcli_sites_put(edit s:,edit names:,edit rows:,
key:,tag:,a:,b:) to register a borrowed key and zero or one borrowed
AdmissionSite. Tags 0 through 6 follow the owner's declaration order.
Tag 7 declares a key with no additional member. Four words per
member hold the one-based key ordinal and the provider triple.
Keep the current prefixes when growing a loan. Retry a short append
with room for one more key and row. Duplicate members succeed even
at capacity. xcli_sites_find returns the ordinal or zero. Call
xcli_sites_collect with that ordinal for ordered triples. The return
counts words, −1 asks for growth and −2 indicates an invalid ordinal
or insufficient backing for existing rows. Keep both loans together
for the duration of one admission.

## shared/admission_guidance.lsrk

XcliAdmissionGuidance holds request, first and end (u32).
xcli_guidance_begin(preview:) issues request 1 only for a native
adviser. On request 1, lend the result of the host mac_guidance
call to xcli_guidance_complete(edit s:,packet:). Request 0 means
there is no host hint. Request 2 selects a half-open hint interval.
False means malformed input, with the request still pending.

## shared/fix_file.lsrk

XcliFixFile holds identity, written and end offsets (u32) in one
byte store. Identity is an opaque OS path. Written is the supplied
name in UTF-8. Each starts at its own u32 little-endian length.
Call xcli_fix_file_start(at:) with the initial free position, then
xcli_fix_file_save(edit file:,identity:,written:,edit dst:). The
current end must fit. A short store does not change the previous
file or prefix. xcli_fix_file_find(data:,at:) validates both fields.
An unchanged end equal to at means the pair was absent or malformed.

## shared/fix_asked.lsrk

XcliFixAsks stores count, bound and used. XcliFixAsked holds
record_id, fix_id, edit_id, level and file. All are u32. Use
xcli_asks_open(order:,edit groups:) on the order suffix beginning
with the request count. Keep order immutable. A zero used count
signals invalid input. Use xcli_asks_get(s:,order:,files:,index:)
on a bound request or the next pending one. Level 3 means absent
and file 0xffffffff means pending. Use xcli_asks_bind(edit s:,
order:,names:,at:,edit files:,edit groups:) after saving a file.
Lend at least bound file slots and used bytes. A short loan leaves
the pending request untouched. Give groups up to used to the
grouping operation after binding all requests.

## Shared transfers for release, admission and catalog

Use the unchanged [Contract definitions](admission/vendor/session/shared.lsrk)
for `CliCompileSession`, `CliStore`, `CliRequest`, `CliCompletion` and
`CliResult`. Stage as contract_cli.lsrk as in oracle/join.py. The Contract
owner retains the graph and overlay state. See admission/session.lsrk for
call and resume. The outstanding graph driver is tracked in NEEDS.md.

Import the following records from [cli_transfers.lsrk](shared/cli_transfers.lsrk).
These are CLI request and completion fields. Where a field identifies
a provider object, supply a nonzero invocation-local handle to the
provider's unchanged value. Keep the provider and all byte loans live
until terminal publication or cancellation, then release them together.
A zero offset or handle means absent. Empty text still has an offset.
Use the v1 framing in PLAN.md for bytes and lists. A list of rows is a
list of offsets to packed fields in declaration order. Flags are 0 or 1.
Validate lengths, UTF-8 for text and provider handles at ingestion.
These declarations confer no file coverage. A published seam still
needs a consumer.

| Record | Producer and lifetime |
|---|---|
| XcliFaultAndArchive | Release retains the fault path spelling and resolved archive path. Phase 0 requests a fault, 1 reports its error, 2 holds a Delivery fault handle and requests an archive, 3 reports its error, 4 lends both handles to the resolver. Only errors carry a message. |
| XcliAdmissionPlan | Keep the provider plan and source map together. Platform uses xcli_check_platform 2 through 5 for iOS, macOS, Android or preview. Strict checks without a platform and web checks do not produce this tuple. An admitted collection sets is_origin. |
| XcliCompilation | The session lends compiled file rows and ordered diagnostics. An optional XcliAdmissionPlan and a list of compile errors are mutually exclusive. Keep the original Contract session, overlay store and source or target argument tuple live across xcli_session_call and xcli_session_done. Dereference a result handle only after the provider accepts its session, generation and sequence. |
| XcliAdmissionLink | Borrow the same XcliAdmissionPlan. Column 1 is iOS and 2 is web. Mode 0 skips the link for a non-preview origin plan, 1 selects the development link and 2 selects dynamic images. The development link consumes account_classification. Dynamic images consume clipboard_writer. Engine acceptance is the zero-error predicate after link findings and before host callbacks. |
| XcliMissingCount | On successful linking, missing names an ordered list of key offsets and u64 counts in Rust map order. On failure, supply the error message and no list. The site collector stays live through the last lookup. |
| XcliRefusal | Host callback supplies message and optional key, hint and site list. Use admission_sites triples and preserve their order until ranges are resolved. Compare each event with the same frozen prefix ending at XcliReportAccumulator.previous. |
| XcliDiagnosticEdit, XcliDiagnosticFile, XcliDiagnosticReplacement | Check retains the title and applicability in diagnostic declaration order, files in source order, displayed paths and revisions and the ordered replacement lists. Byte intervals are half open. |
| XcliReportAccumulator | Check owns findings, text lines and holes. Freeze previous at the finding count before host callbacks. Preserve error count and ok separately. |
| XcliParseFailure | Catalog retains the table path or schema label and original parser message. First and end delimit the input byte span, both all ones if unavailable. |
| XcliInspectionReceipt | Module lends target text, provider release handle, selected link strings and optional output name through receipt publication. |
| XcliManifestError | Module owns the message, optional parse failure offset and operation 1 for inspect or 2 for create. |
| XcliFormatCompletion | Fmt receives formatted text on success or a provider diagnostic on failure with optional source path and provider span. |
| XcliProviderSuccess | Update retains provider result handle and display text. Supply the original provider request step 5 through 12. The age warning is an input bit on update only. |
| XcliSessionReplays | Verify keeps committed and pending Next lists separate. A valid claim appends all pending commands at once. Invalid input discards that claim. Fact is a text offset. |
| XcliReceiptLookup | Build why retains directory, optional app root and revision. Completion carries exactly one build handle or error text. |
| XcliBufferSet, XcliBuffer | For the editor input, first is a zero-based row index into a loan of Buffer rows. Check count against remaining rows. Path and source are UTF-8 offsets. Release after overlay insertion or refusal. |
| XcliTransferPage | A producer lends one page of an immutable byte stream. The start and total are u64 logical byte positions. Offset and length locate the payload in this u32-sized loan. Final_page is 0 or 1. |
| XcliBufferError | The overlay reader reports a failed BufferSet or Buffer before publishing any pair. Failure is a nonzero offset to XcliParseFailure with the exact message and half-open byte span. |

For a page, require start to equal the next unacknowledged byte and
keep total fixed. Check start <= total and length <= total - start
before advancing. Check offset <= loan size and length <= size - offset.
Final_page must equal one exactly when length equals total - start.
A zero-length page represents only the empty stream at start zero.
Retain the same producer handle, bytes and page until acknowledgement.
Retries present the same page. Acknowledge the final page once, then
release the handle. Only a complete stream can publish the result.

For an overlay error use shape 1 or 2 for BufferSet object or sequence,
3 or 4 for Buffer object or sequence, and 0 before the shape is known.
Kind 1 is malformed input, 2 duplicate, 3 missing, 4 wrong type,
5 unknown key and 6 wrong sequence length. Field, expected and actual
are optional v1 text offsets. Preserve the raw offending key or index
and both type descriptions when present. Use the parse failure's
original byte span, with both bounds all ones if unavailable.


The joined check tests all fields in separate producer and consumer
modules, including edits of local arrays through row slices.

## shared/fix_item.lsrk

XcliFixItems holds count and used. XcliFixItem holds the zero-based
ask, a one-based group or zero, and the offset of a skip detail
when group is zero. Pass the bound XcliFixAsks, completed group
count, the final count and item suffix of xcli_fix_groups, and
one writable u32 slot per request to xcli_items_index. The table
is scratch until a nonzero used size is returned. Keep the suffix
and slots immutable for xcli_items_get. Its absent ask is 0xffffffff.

XcliFixProjection holds the 14 u32 fields of a typed item loan in
wire order. xcli_items_append writes exactly 56 bytes at a valid
destination position. xcli_items_commit publishes the ordered
offset list after a 12-byte header and updates its first word.
The caller retains the data and every referenced diagnostic.

## shared/fix_outcome.lsrk

XcliFixResults holds count and used. Initialize with xcli_results_open.
Lend six u32 slots per group and one byte store to xcli_results_save.
Supply the terminal file state and its payload. False leaves both
prefixes and the cursor unchanged. Grow and retry a capacity failure
without repeating the filesystem call.

xcli_results_get takes that state, the table, the XcliFixItem and
the immutable item suffix. It returns XcliFixOutcome. Tags 0 through
3 follow the Rust declaration order. Tag 4 refuses lookup. Read
size bytes from start in the byte store for ids 0 through 3 or in
the suffix for id 4. Id 0 carries a revision and a byte count in low
and high words. Ids 1 through 4 mean I/O, stale revision, invalid edit
and reader required.

## shared/fix_reason.lsrk and shared/fix_written.lsrk

Initialize XcliFixReason and XcliFixWritten with xcli_fix_reason_start
and xcli_fix_written_start at the first free byte. Lend the prefix
through end. xcli_fix_reason_save takes id, detail and title as UTF-8
loans followed by diagnostic category and severity. It saves the three
length-prefixed fields and retains the two tags. xcli_fix_written_save
takes revision bytes and a u64 byte count. xcli_fix_written_count
recovers it from the low and high words. Both writers return false
without edits on a short loan. Keep the prefix and retry after growth.

## shared/fix_rows.lsrk

xcli_row_counts reads the first 16 bytes of projection 1 as
XcliFixCounts, in applied, would_apply, skipped and failed order.
The next word counts rows. xcli_row_at takes that packet and a byte
offset. Start at 20, then pass the previous end. XcliFixRow holds
the first item ordinal, the byte offset of its member list, the
count of u32 ordinals and the exclusive end. A zero count signals
an absent, empty or truncated row. End then equals the input offset.
Use this same reader for the nonempty groups of xcli_fix_groups.

## shared/fix_controller.lsrk

XcliFixRecords holds two half-open ranges into the original read loan.
xcli_record_ranges takes the read size and the selector result. An end
of zero refuses publication. Stop zero means no producer. Otherwise
argv through stop holds the command, in either order relative to the
records at first through end.

xcli_decisions_open borrows the output of xcli_fix_groups and returns
XcliFixDecisions with groups, done and at. Zero at refuses the packet.
Supply the immutable packet and number of completed decisions to
xcli_decisions_next. A nonempty XcliFixRow requests one file decision
using first for the path and items through end for ordered ordinals.
A zero count leaves the cursor unchanged. A stale completion cannot
advance the request. On completion of all groups the suffix at at
belongs to xcli_items_index.
