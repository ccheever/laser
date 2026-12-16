# Check, format and module commands

The invocation owns the request, original bytes, private result, effect
sequence and completion storage through publication. The host holds OS
handles until K asks to close them. A short result is never published.
Retry a pure call with a larger loan without repeating the host effect.

| Rust entry | K interface | State owned by K |
|---|---|---|
| check::run and read_bounded_stdin | xcli_check and xcli_check_read | Input mode, limit, compilation request, diagnostics, fixes, holes and totals |
| check_overlays::read | xcli_check_buffers | Editor paths, sources, extension and duplicate checks through session publication |
| check_admit range and finding functions | xcli_admit | Admission sites, ordered spans, repairs, severity and reporting |
| fmt::run and write_atomic_source | xcli_fmt and xcli_fmt_write | Target, format mode, span, revision, outcome, exclusive sibling and first write failure |
| module::run, inspect and create | xcli_module and xcli_admission_step | Host and slug selection, manifest, receipt, source bytes, reservation, replacement and cleanup |

The table describes the interface worklist. See this group’s coverage.csv for
implemented paths. All sources use the same shared.lsrk declarations
as the other groups. The joined build supplies the command transfer
writer, path component comparison and unmodified diagnostic helpers.
Rust tests stay in the Exact3 tree. The integration driver uses a
disposable copy.

## Formatter

The nine input words to xcli_fmt are phase, target present, canonical,
check, stdout, error path present and three Contract span coordinates.
Read the first result word before consuming the remaining fields.

| Result | Host action and next phase |
|---|---|
| 1 | Read the given target under the working directory. Supply source on 1 or the I/O error on 4. |
| 2 | Call Contract with the given canonical bit. Return formatted source on 2 or the error fields and Display text on 3. |
| 3 | Start a fresh xcli_fmt_write. Complete on 5 or return its failure on 6. |
| 4 | Publish the cli.internal refusal. |
| 0, 5, 6 | Publish the value and text, adding the returned check finding for 5 or machine edit for 6. |

Start at phase 0. On −1 increase capacity and repeat the current call.
The write controller stores the operation, attempt, committed length,
result, operand and first failed operation as six u64 words. Zero them
once. A reply is 0 for success, 1 for collision, 2 for interruption,
3 for another error. Only a write can return a nonzero count.

| Operation | Effect |
|---|---|
| 1 | Read metadata |
| 2 | Exclusively create the named sibling |
| 3 | Write at the committed offset, up to the requested count |
| 4 | Set the original permissions |
| 5 | Sync the file |
| 6 | Release the handle |
| 7 | Rename the sibling over the target |
| 8 | Unlink the sibling |
| 0 | Return success, the saved I/O error, exhaustion or a zero write |

xcli_format_completion checks a pending operation against the shared
completion record. A success carries a formatted text offset. A failure
carries a diagnostic handle, optional path and a four-word span.
The adapter still calls Contract's format_source_at. Its Rust dependency
owns the actual Slate formatting and any imported style lookup. K owns
the CLI choices and the replacement. The final JSON value is decoded
into the Rust operation type. The Rust unit test remains byte-identical.

## Editor input

xcli_check takes six flags in this order, overlays, stdin, TextMate,
tree-sitter, stdin-as present and target present. It selects refusal
(0), TextMate (1), tree-sitter (2), overlays (3), stdin (4) or a file
(5). A refusal includes a length-prefixed message. Modes 3–5 return
the entry name. xcli_check_id selects the published finding name.

xcli_check_read issues a read into a caller loan and consumes the
completion. It owns the four progress words until terminal status,
including retries on interruption. The final word selects a valid
string, the saved I/O error or a K InvalidData message. The byte limit
is inclusive. One extra byte proves overflow. The host supplies the
read operation, the Vec backing the loan and Rust error construction.

xcli_buffer_index validates the complete row range and indexes the text
offsets in declaration order before the first session lookup.

xcli_check_buffers validates the entire document before publishing
a count and pairs of length-prefixed path and source bytes. Zero asks
the adapter for the original serde diagnostic or an alternate accepted
representation. A short destination returns −1 and publishes nothing.
xcli_check_overlay selects refusal, lookup or insertion. The Contract
session owns path canonicalization, map lifetime and alias lookup.
Dropping a failed session discards its tentative edits. The compiler,
grammar generation and the remaining report assembly still run in Rust.

## Admission findings

xcli_admit_guidance selects whether a target hint is needed. xcli_admit
writes the actual hint, if any, and final refusal text. The core-plan
list advice comes unchanged from engine/core-plan/lists/advice.lsrk.
The CLI applies the target override before the binding default and
inserts the special root-drawing repair only for inferred sites.

xcli_admit_style parses the optional iOS node index. The caller loans
the earlier primary and related ranges to xcli_admit_previous. It scans
them with xcli_admit_duplicate. The latter checks the singleton
constraint, key prefix and exact range match. xcli_admit_finding borrows
displayed filenames and six u64 fields per site. The fields are the
file offset and byte length followed by start, end, line and column.
K orders the site indices and writes one primary line, then secondary
lines and notes. The adapter consumes each original range once.

The [shared CLI interfaces](../EXPORTS.md) define the context and the
source and authored range storage. xcli_admit_next matches the missing
and site maps. xcli_admit_requests reads the core-plan projection and
writes a route followed by triples giving an operation, a node or
action index and a wire, handler ID or bytecode PC. A zero return
indicates an invalid transfer. A positive size exceeding the buffer
requests a retry. All Plan loans are from the checked provider.

| Operation | Provider reply |
| --- | --- |
| 1, 2 | Tool names or translation spans in provider order |
| 3 | Locale names and application root for xcli_admit_locale |
| 4 | Start of a node |
| 5, 6 | Style or property span and node start |
| 7 | Handler span and node start |
| 8 | Resource span |
| 9 | Command or send span by action and PC |

xcli_admit_ranges resolves the preferred or fallback location and
emits five words for each valid span. The source ID selects the original
path for xcli_admit_display. The remaining words are start, end, line
and column. The two file identities in the source map keep the original
path separate from the winning text on a duplicate key.

## Module commands

xcli_module validates the operation and selects creation or the
inspection host. For creation, retain the package, slug and directory
until the result is final. xcli_module_files prepares five pairs of
relative names and contents. Loan the manifest length followed by
the five body lengths to xcli_admission_step. Begin with eight zero
words. Reply with 0 for success, 1 for failure, 2 for a false predicate,
3 for interrupted writes or 4 for a parse error. Only a successful
write returns a count. The caller keeps the original error alive
through cleanup.

| Operations | Host work |
|---|---|
| 1–4 | Check regular metadata, open read/write, lock, read the original |
| 5 | Call xcli_module_manifest and retain the new bytes and length |
| 6–8 | Test for modules, create if absent, check directory metadata |
| 9–11 | Create the sibling, transfer permissions, write the manifest |
| 12 | Reserve the module directory exclusively |
| 13–16 | Create parents, open a new file, write and close, once per entry |
| 17–18 | Read the current manifest, then replace only if K requests it |
| 19–21 | Remove the owned directory on failure, drop any temporary, release the lock |
| 0 | Finish with xcli_module_created or xcli_module_failure |

For inspection the host loans the manifest, compact typed release,
artifact name, ordered entry and command names, routes and grants.
xcli_module_inspect constructs links, display, result and receipt.
xcli_inspection_receipt checks the selected local links, release slot
and optional output before authorizing publication. xcli_module_syntax
recovers the parser message and position. xcli_manifest_error maps
that failure to inspection or the locked create protocol.
If a receipt is due, xcli_module_receipt requests temporary creation,
writes, publication without clobbering and cleanup as operations 1–4.
Start with three zero words. Report interruption as 2 and errors as
1. Publish the saved outcome on terminal success only.

The provider declarations in admission/vendor/schema are unchanged
copies from modules/schema, including its vendor/base/codec.lsrk.
The join selects the dependencies of five functions without copying
the provider's unrelated handlers. Rust still supplies Contract
compilation, provider inspection, release projection,
temporary file primitives and conversion to the foreign outcome type.

## Check reports

xcli_check_platform chooses the target after the first compilation.
It distinguishes a strict hostless request from an explicitly named
preview host. xcli_check_issue borrows compiler id, message, relative
file, source, expected type and compact hole metadata. The six words
are line, column, end column, warning, source present and edits present.
A successful packet contains the finding id index, message, optional
actual and expected values, located hole, optional range, repair
selection and display line. K requests the existing edit records or
supplies the explanation command. A missing source produces no range.

xcli_admission_plan selects the collection provider, link operation,
style column and host callback. xcli_diagnostic_edit projects v1 file
and replacement lists into declaration order, retaining 64-bit ranges.
xcli_accumulate freezes previous findings before the first host callback.
xcli_refuse suppresses a duplicate or adds one finding and one error.
xcli_check_target returns an error increment followed by a line.
xcli_check_report accepts the ordered holes and lines as two lists
of length-prefixed strings and returns a length-prefixed JSON result
followed by the text. A short result stays private. The adapter keeps
the foreign diagnostic list live through publication. Contract supplies
compilation, typed repairs and initial hole metadata. Platform providers
still supply target findings. Rust resolves filenames and transfers
the records to the foreign operation type.

## Source locations and wire names

xcli_admit_display starts in phase 0 with the original file and cwd.
A nonnegative result is a complete label, even when it has zero bytes.
On −3 canonicalize the file. On success use phase 1, where −4 requests
the canonical base. Use phase 2 for the two resolved paths or phase 3
for either lookup failure. Preserve all loans until the label is complete.
On −1 grow the result and retry that phase. The canonical paths stay
raw Unix bytes through prefix removal. K makes the result valid UTF-8.

xcli_admit_lookup scans the kernel schema records in declaration order.
The three files in vendor/keys are unchanged copies of common.lsrk,
rom.lsrk and build/rows.lsrk from kernel/schema. A missing spelling
returns the reserved all-ones word. The host converts a style bit to
the Rust enum. xcli_admit_span converts the compiler coordinates to
byte offsets, line and display column. The host exposes foreign map accessors
for the operations requested by K.

## Contract session loans

The vendor/session directory copies contract/cli/shared.lsrk,
paths/root.lsrk, the session K sources and session/oracle/adapter
keys.rs and views.rs. The join selects whole declarations. The adapter
uses the owner's key driver and the overlay portion of its views,
rebinding the generated library import. The staged rows and bytes
live until the last pair is transferred. Do not publish a rejected
set. Run ./admission/check.sh k for the request and storage checks,
and ./admission/check.sh for the public differential and its two
controls. See [the study](research.md).


## Admission interface and ownership

| Rust item | K implementation | Lifetime |
|---|---|---|
| check::run | xcli_check, xcli_check_platform, xcli_check_issue, xcli_check_target, xcli_check_report | Each check borrows the compiler report through publication. The link callback supplies keys and typed site IDs to xcli_site_add. |
| check_overlays::read | xcli_check_read, xcli_check_buffers, xcli_check_overlay, xcli_session_buffer | One unpublished Contract store per input. |
| check_admit::AdmissionContext | XcliAdmissionContext, xcli_context | The provider lends plan, map, cwd, target and host through the query. |
| check_admit::Sites | xcli_site_add, xcli_admit_next | The check invocation owns collected key and site rows. Release lends its existing ordered rows. |
| check_admit::push_admission_missing | xcli_admit_next, xcli_admit_requests, xcli_admit_ranges, xcli_admit_guidance, xcli_admit | Each call consumes borrowed missing counts and produces findings in key order. |
| check_admit::host_finding | xcli_admit_finding | K orders the borrowed ranges and produces the lines and notes. |
| check_admit::refusal_ranges | xcli_admit_requests, xcli_admit_ranges, xcli_admit_locale | One provider query owns its span scratch. |
| check_admit::reported_host_style | xcli_admit_previous, xcli_admit_duplicate | Read-only loans of the previous findings. |
| check_admit::rel_display | xcli_admit_display | The host retains path loans until the last lookup. |
| fmt::run | xcli_fmt, xcli_fmt_write | One formatting completion and one optional write transaction per invocation. |
| module::run | xcli_module, xcli_module_manifest, xcli_module_files, xcli_admission_step, xcli_module_created, xcli_module_inspect, xcli_module_receipt, xcli_module_failure | Each invocation owns its staged files through publication or cleanup. |

## Admission site collections

The link callback lends one site at a time. K owns the key bytes,
stable key ordinals, ordering of each set, duplicate suppression and
selection. The Rust adapter only converts the provider's seven
variants, sizes backing buffers and passes the K result to the range
consumer. The original release refusal signature still accepts an
immutable provider set. See site_map-comparison.json.

## Guidance callback

The preview callback yields no platform hint. Other targets use the
mac_guidance function re-exported by the macOS host. The vendored
bytes.lsrk and admit.lsrk match host/macos exactly. K selects the
provider and slices its reply. The adapter supplies an owned string
only when K found a hint. Generic callback probes still observe
whether a hint was requested and whether a supplied hint was empty.

## Focused admission checks

Set RUST_TREE to the pinned workspace and use the compiler and Cargo
environment documented in PORTING.md. Run ./check.sh collector for
the event replay and ./check.sh seams for the joined native differential.
The latter runs the installed check.rs callbacks and the pinned Rust style, guidance and range bodies.
The map fixture projects the five ID newtypes to u32 wrappers. The full
./check.sh links the real provider types and also runs the generated
text and span comparisons. Run ./check.sh integration for the two
stock and adapted Cargo suites. See seams-comparison.json for the
focused run. It does not certify the whole group.

The Rust adapter has 1,391 lines. Top-level Rust, Python and JavaScript
oracle sources have 5,100 lines.
These exclude generated bindings, K fixtures and vendored dependencies.

Run ./check.sh bench sites to repeat the projected site map benchmark.
The full ./check.sh bench includes the Cargo provider types.

The site adapter lends key bytes, four-word rows and ID output
separately. K returns the capacity to supply on retry through
xcli_admission_capacity. A positive request returning zero exceeds
the single-loan interface. The adapter cannot represent that case
and the row remains partial.

Run python3 -B admission/oracle/growth.py from the CLI directory
to check the mutation record. The script checks the compiler pin,
standalone K file, tests, script, equivalence reasons and result
digest. It reruns the isolated sweep on any change.

Run ./check.sh sample to build the full group Wasm replay and rerun
the three focused K tests without Cargo. It records the actual Laser
version and checks the capacity sweep digest. See sample-comparison.json.
The focused evidence covers only the named calls. The full group check
writes evidence.json when all stages finish.

To reproduce the focused evidence.json run ./check.sh seams and
./check.sh sample, then python3 -B oracle/focused.py. This file labels
its scope explicitly. It excludes the full Rust suites. The previous
group evidence at 335a4d45 remains available in the parent revision.
