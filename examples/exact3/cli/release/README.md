# Release command ownership

The group uses the frozen shared records and the manual's grammar.
Its entry points borrow one validated request per call. The caller
keeps the original session or build loan live until publication. A
short buffer stays private. Retrying a pure conversion must never
repeat an external effect.

| Rust boundary | K entry points | Owner and transfer |
|---|---|---|
| verify::verify and wait | xcli_session_step and xcli_session_next for typed callers, xcli_verify and xcli_wait for JSON | The session provider owns its result. K owns the replay list and publishes each counterexample only after validating all its inputs. |
| build_why::revision and why | xcli_revision, xcli_why, xcli_lookup, xcli_receipt_field, xcli_record_append and xcli_why_result | K selects archive, source or executable digest and routes the subject. The host supplies environment, executable bytes and file tests. |
| update::run | xcli_update, xcli_release_step, xcli_update_success, xcli_catalog_append and xcli_provider_commit | K validates flags and selects the anchor, catalog or update request, refusal and warning. Toolchain owns the actual update. |
| release::setup and signing_unavailable | xcli_setup and xcli_signing_unavailable | K owns setup selection, repair text and the result. |
| release::build and push | xcli_build, xcli_ios_build, xcli_macos and xcli_push | K owns platform and profile choice, staging order and cleanup. Platform providers retain the plan and file handles until completion. |
| release::symbolicate and migrate | xcli_symbolicate and xcli_migrate | K selects the operation, coordinates foreign results and owns publication. |

Each source file is partial. The [group ledger](coverage.csv) records
the evidence for the seven assigned files. The [report](REPORT.md)
lists the provider and integration work still needed.

## Replay interface

The provider retains the session result. xcli_session_step requests
borrowed fields by collection, claim and input ordinal. It visits
claims before properties and accepts a counterexample only if every
command can be issued. XcliSessionReplays holds the committed and
pending extents, fact offset and validity. A bad input rolls the
cursor back to the committed boundary. After each successful claim,
xcli_session_next reads the committed count, validates the argument
lengths and returns half-open offsets for one command and the shared
explanation. The explanation starts at byte 4. A two-word cursor holds
the next offset and remaining count. K clears that cursor and the
record on the last command. The caller can reuse the bytes immediately
after copying the last Next. Only one claim has to fit in the buffer.

The compact JSON entries xcli_verify and xcli_wait remain available
for serialized documents. A packet is a sequence of length-prefixed explanations, each
followed by a count and a list of argument vectors. Counts and byte
lengths are little-endian u32. A negative length of −1 requests space.
Zero means no commands. The caller drops all bytes on a short result.

Run `./check.sh` from this directory for the Rust comparisons, K tests,
mutations and stock and adapted Cargo suites. Use `./check.sh k` for
the committed inputs and `./check.sh bench` for paired samples. The full
Cargo overlay preserves the original embedded tests and both session
providers. See the [study](research.md) for the limits of this adapter.

## Update interface

The initial call accepts nine u32 words. The first six carry check,
releases, all-pages, explicit root presence and the lengths of the
environment root and origin. The last three carry completion, age
warning and remedy presence. A completion is zero before the request,
one on success or two for an error. The provider retains its result.
K asks for a check or update with tags 5 and 6. Catalog tags 7 through
9 select cwd, environment or explicit root. Tags 10 through 12 select
the same anchors with all pages requested. Tag 0 carries a refusal,
13 publishes the result and 14 adds an age finding. The host can
grow the buffer on −1 without repeating an external operation.

K scans the immutable diagnostic table. Toolchain API supplies the
default remedy through unchanged sources in vendor/toolchain. The
release and update providers still run in Rust. The comparison
includes provider requests and the original local integration inputs.

## Revision and build explanation

On Unix, xcli_revision selects an installed path component before a
compiled revision, then requests executable bytes if both are absent.
A read completion carries bytes or the host error. K hashes bytes with
the toolchain storage provider. xcli_why sends explicit paths without
host or property to the build provider. All other queries go to the
session provider. xcli_why_result publishes either the build text and
structured result together or one diagnostic.

The display is from the session API and host modules under
vendor/providers. The build refusal is from web/records. These are
unchanged source files. The isolated join selects their referenced
declarations. Rust still resolves the receipt and supplies the typed
record from the web library. Session routing outside the build path
still calls the session library. The application retains provider
ownership until the display and structured result have both succeeded.

## Setup and signing

xcli_setup_probe advances six u32 words. Two identify the outstanding
operation and the selected developer root. Four return iOS, macOS,
Android and remote availability. Tags 1 through 7 request an Xcode
path check, remote variable presence, developer variable lookup,
symlink check, primary or secondary SDK directory check and the
Android SDK provider. Tag 8 completes the probe. The host holds any
developer directory as an OS string. A short output loan returns −1
and preserves the outstanding request and all four answers.

xcli_setup calls the toolchain API planner for each target. It writes
a length-prefixed UTF-8 result and then the display text. A short
result or scratch loan stays private. xcli_signing_unavailable
returns a length-prefixed message, loss, title and argument list.
The adapter constructs the typed diagnostic with the original ID.

## Push and receipt admission

The adapter loans seven u32 words to xcli_push. The first four
indicate an explicit profile, check mode and the two path arguments.
Each of the next two is zero for unread, one for failure, two for a
typed evolution manifest or three for a typed native release. The
last word indicates that the requested pair has been packed.

Requests 1 and 2 read recovery and candidate in order. The host
retains both completions, including any error. Requests 3 and 4
make private delivery and module schema loans respectively. The
adapter supplies independent typed projections of the first JSON
value and the syntax and trailing errors. xcli_push_receipt chooses
the tagged completion and xcli_push_pair constructs only the pair
K requested. See [the shared interface](../EXPORTS.md). K validates the evolution extents and
calls the unchanged del_evolution or ms_release_check. The module
rows are private typed values, never arbitrary file bytes. Output 0
is a diagnostic, 5 a successful local check and 6 a refusal carrying
a structured result as well as a diagnostic. There is no upload
operation. The adapter can retry a short output with identical loans
without rereading files.

The release-only check also uses the schema modules under
admission/vendor/schema. The joined build selects those declarations
once. The delivery source uses two spaces per level. The temporary
join expands those levels with tabs. All copies under vendor remain
byte-identical to their providers. The CLI supplies one private
Unicode predicate for the pinned formatter as described in the study.

## Offline symbols

xcli_symbolicate accepts the fault path as typed, the resolved archive
path and a file completion. Phase 0 starts the command, 1 reports a
fault read failure, 2 reports a decoded fault and 3 reports an archive
failure. Output 1 requests the fault and 2 requests the archive.
The Rust host reads and deserializes each requested type. A failed
read passes only its message. K chooses the diagnostic and path.

xcli_symbols borrows the same decoded records until it returns a
refusal (0) or JSON and display text (3). Its five control words
are kind, module, rollback reason, exits and outstanding table.
Only matching digests can request a site table. Requests 11 to 14
select plan, bytecode, Rust or game sites through the Delivery
adapter. Rollback needs no table. Each location is a framed filename,
line, column, presence word and framed symbol. K validates both
columns, checks site order through Delivery, renders frames and
publishes once. A short loan returns −1 for a pure retry. Malformed
typed extents return −2. Only Rust strings supply unframed text.

## Migration checklist

xcli_migrate uses eight private words for phase, checklist prefix
length, next file index, file count, truncation, file byte limit,
depth limit and final output length. Start at zero. Return 1 opens
a Contract workspace, 2 requests authored manifest diagnostics,
3 lists files, 4 reads the selected file and 5 migrates it through
the same compile session. Return 0 publishes the packet once.
The host supplies the resolved path, retains the policy, ordered
filenames and session and drops them after completion. Its adapter
never writes a migrated source. The typed provider is still Rust.

Completion 0 supplies the requested value. Completion 1 supplies an
I/O error and 2 supplies location diagnostics from migration. The
manifest packet repeats two framed strings, pointer and remedy.
A migration problem has line and column words and a framed message.
A successful migration lends both byte strings to K for comparison.
All unframed text is borrowed from Rust strings. Only committed
checklist bytes survive a retry. Grow both output loans on −1 and
repeat the same completion. Invalid states or packets return −2.

## Host selection

host_pack_client.lsrk replays the provider completions against the
shared selector. The join imports whole definitions from unchanged
apple/stamp sources under vendor/stamp. The fixture runs both original
functions on deterministic environment, file and installation services.
It compares the returned fields and the effect trace, normalizing the
elapsed milliseconds. No tools are installed. See host-comparison.json.

## Build admission and web

build.lsrk uses shared/build_options.lsrk and the vendored
toolchain API. See oracle/builds.py for the deterministic platform
completions, shipping web and Windows checks and SDK and publication
tests. The test driver strips only the test attribute and calls
the original functions directly in its standalone binary. The
Cargo comparison retains the original Rust tests.

## Progress writer

step.lsrk borrows the StepEvent fields and uses the stamp phase
selector and the base JSON and number writers. The original and
adapted functions are compared on a recording writer with successful
and failing operations. Run python3 -B release/oracle/step_sample.py
from the CLI root for a focused three-arm replay. This includes the
same K functions and the provider declarations they call.

## Signing callback

The Apple stamp owner supplies the signer interface and ast_step.
sign.lsrk selects the signer, the executable, arguments and two OS
path slots and maps completion to a stamp result. The comparison
replaces only the actual process launch with a recorder. It never
executes codesign. Run the focused sweep with
python3 -B release/oracle/sign_sample.py from the CLI root.

## Android staging

android.lsrk requests the app check, toolchain root, script check,
output directory, private stage, builder, APK read and rename in
order. K accepts an APK with the same four prefix bytes as the
shipping handler. This is a signature check on the file format.
Only a completed rename allows a digest and result. Android tests
record the effects, including temporary directory release, without
requiring an installed SDK. The normal adapter invokes the host.

## Builder stderr

The Android completion uses the last eighteen lines. K borrows the
original bytes, locates the selected suffix, applies the same UTF-8
repair used by catalog and removes CR only when followed by LF.
stderr_cases.py extracts the shipping Rust expression verbatim apart
from its byte argument. The generated run includes malformed UTF-8.

## Migration file list

files.lsrk stores the policy's ordered names in one byte buffer
with a column of exclusive ends. Retry short appends before the
directory reader releases the incoming path. The policy retains
filesystem authority. K owns the names after the listing ends.
migration_session.lsrk uses the Contract CliCompileSession record
to select a new provider session only after a nonempty listing.
Slots 1 through 3 pin the policy, cache and overlays. Rust moves the
policy into the owner and borrows it back for each read. The Contract
provider retains the opaque graph for migrate_path_source.
Each walk uses its own buffers. The current ABI has a u32 limit
on the combined path bytes.

## Release lane interface

The table above covers all ten public functions. The inherited private
xcli_release_step selects update actions only. The new iOS boundary
xcli_ios_build drives build_ios after xcli_build admits the host and profile.
K owns request order, refusal precedence, destination selection and the
result packet. The host holds the borrowed SDK, development metadata,
classification, resolved pack and product until the last call. Apple
stamp owns its classification and publication. A retry on a short loan
keeps the same completion. No signing or publication runs twice.

The oracle has 7,291 lines of Rust, Python and JS outside adapter/,
681 lines of K test helpers and 2,173 lines of Rust adapters. These
are scaffolding. The ledger counts only the original Rust paths.
Run from this directory with RUST_TREE set to the pinned workspace and
the compiler and scratch variables described in PORTING.md.

### iOS requests

The eight words in xcli_ios_build carry the previous operation (initially 0),
release, plan, unsigned, Apple host, explicit output, explicit SDK and
allow-unpinned. The other loans carry SDK, admitted profile, destination,
error code and text, classification and stamped product. A failed
completion is distinct from an empty message. Return −1 requests more
private space and −2 rejects an invalid transfer.

The first result word requests SDK parsing (1), host facts (2),
development metadata (3), classification (4), pack resolution (5)
or stamping (6). The host performs each requested service once. Action
6 supplies the signer choice, pin policy and destination. Terminal 0
is a diagnostic, 7 selects the existing signing refusal and 8 supplies
a framed JSON result followed by text. The host still serializes the
provider types and converts diagnostic fields to the exact-op types.

The deterministic harness compares the original build_ios with the
runtime adapter on the same services. It compares calls, arguments,
findings, text and structured values before recording packet vectors.
The Cargo overlay uses the real services. It retains the stock table,
parser and other CLI handlers outside this group.

### macOS requests

xcli_macos checks the original options before requesting host facts
(1). The trimmed identity and its original presence are separate.
A plan can publish a null mode when no host is available. The provider
runs only on request 5. It borrows a trimmed notary profile and the
export suffix selected by K. K selects the packaged runtime flag if
a disk image exists, handles admission and tool errors, and formats
the terminal result. The admission K consumer maps refusals to
diagnostics using the original plan, map and macOS host. The packager and host hold
paths and product handles until K publishes a result. The harness uses
deterministic packaging services. It never notarizes a bundle.

### Update publication

The K writer in success.lsrk takes the Update fields from the provider
and returns both the result and its text through XcliProviderSuccess.
The provider handle is a packet-local offset, 4, to the framed JSON.
The display text follows with its own length. Only a successful return
publishes the two offsets. The unchanged toolchain client writer
under vendor/client formats statuses and clock warnings. The VerifiedCatalog
writer consumes header, release, part and finish calls in that order.
Rust supplies borrowed rows from exact-toolchain. K tracks unconsumed
counts, writes the optional version only when present and shortens
each displayed hash to twelve Unicode scalar values. It publishes
JSON and display offsets through the same record for steps 7 to 12.
Short calls keep the committed cursors intact for retry.

provider_commit.lsrk checks both length prefixes and the matching
request step. It publishes offsets into the borrowed packet and
sets the completion and warning together. The adapter constructs
the destination Outcome once after the last K decision.

### Borrowed symbol locations

The symbol driver uses the shared XcliFaultAndArchive record. Slots
4 and 8 denote the two path loans, 12 and 16 the typed records, and
20 the read failure. Slot zero is absent. xcli_archive_advance moves
from phase 0 to 1 or 2, then from 2 to 3 or 4. Only phase 4 lends both
typed records to the resolver. The OS reads and the Delivery decoders
remain foreign. The adapter borrows the fault ID list.

xcli_archive_site consumes one borrowed key and its location from
the table selected by K. A three-word loan holds the used key bytes,
location bytes and row count. Status 1 or 2 requests more space for
that column. The host retains the same borrowed row for retry.
K writes both columns and publishes the three counts together on 0.
The host no longer clones the archive's symbol map or the fault IDs.

### Build receipt transfers

xcli_lookup edits XcliReceiptLookup. The directory is slot 4, the
optional app root is 8, the revision response is 12 and the web
provider result is 16. Errors retain the failing slot. Return 1
requests the lookup, 2 selects build projection, 3 selects refusal
and 0 rejects an invalid or repeated completion. The request keeps
the borrowed paths and record alive. On a successful lookup,
xcli_receipt_field borrows the same completed record. It asks for
one of the following fields on each call.

| Operation | Field |
|---|---|
| 0 | Header |
| 1, 2, 3 | Step, input, end of step |
| 4, 5, 6 | Publication, selection entry, publication details |
| 7 | Replaced plan input |
| 8 | End with optional live revision |
| 99 | Missing lookup, failed lookup or invalid phase |

The five cursor words hold phase, zero-based step, inputs consumed,
selection entries consumed and final publication tag. The caller
lends the current step's input count before each call. A step advance
returns its header first. Rust borrows each requested value and
xcli_record_append consumes it, retrying the same event after a
buffer resize. K writes the BuildRecord
JSON used by the unchanged host and session API display providers.

### Focused checks

The earlier fault batches use their original controller dependency
prefix. Each new consumer has a separate fast mutation check against
the staged K helpers and the Rust vectors. Run the full group check
to verify the cached inputs. The command also builds separate Rust
drivers for skip, replacement and Rust-answer bypass tests. See
research.md for the control protocol. The real Cargo comparison
always links the clean generated bindings. Small compiler examples
in repro/ illustrate the remaining limits and intentionally fail
when built on Update 7.
