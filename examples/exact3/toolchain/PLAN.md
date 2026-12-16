# Parallel port of exact-toolchain

[GROUPS.tsv](GROUPS.tsv) assigns the 46 Rust files (25,967 physical lines
at fa6a2bcc). One writer owns each named subdirectory, its own order file,
oracle, coverage rows and reports. The lead owns the directories marked
lead, the aggregate files here, oracle/, vendor/ and the integration build. Leave api/ to
exact-toolchain-api. Merge group coverage by Rust path only after rerunning
the checks. No credit for an interface, a vendor copy or an overlay.

## Frozen declarations and calling convention

[types.lsrk](types.lsrk), SHA-256
`0cff4257244216019660fb3ee9b1ca1f90f4122d4e640c8b0f0dd3315179b225`,
owns the frozen 26 cross-group declarations. Additional job-specific
records each have one definition in a named sibling under shared/.
See EXPORTS.md for the direct imports and sentinel rules for each job.
Only the lead may extend the shared definitions. Each shared alternative uses a checked u32
tag with integer payload fields. Status Current, Available, Updated uses
0, 1, 2. Origin directory and URL use 0 and 1. Booleans use 0 and 1.
The API's component and target ordinals follow vendor/api/names.lsrk.
IDs reference the creating job's table, with 0xffffffff for missing.
XtcSpan indexes immutable bytes, with u32 indices and lengths. Store file
sizes, stream positions, limits and times in u64. Never store a loan in a
job or serialize an address. Only checked constructors can admit a row to
an owner. Public field access alone conveys no authority.

With compiler 3214567e, stage the shared file next to each consumer
and import the declarations it uses directly. The executable probe
in oracle/records.py initializes all 145 fields in two consumers,
passes all 26 records by value, edits every field in the sibling and
checks each result. The three test builds and Wasm agree. The check
also passes separate read-only and mutable slices through generated
Rust bindings and two K modules. It checks a native copy, an untouched
neighbor and both empty-slice refusals for all 26 row types. These signatures require numeric fields. Passing
an individual public record also works with bool or nested fields.

Keep the public host ABI on scalars and slices. Cross-file edits no
longer force a join. Private helpers, sums, owner methods and private
vendor records still require a single module. For all 26 shared layouts a local
`var rows:FixedArray[Row,N]=fixed_new()` can now lend its storage
directly to a sibling as `edit dst:rows.as_mut_slice()`. The probe
copies one row and checks an untouched neighbor for each layout on
all three test builds and Wasm. Keep the aggregate local record arrays
within 4,096 padded bytes and 8,192 values per function. Use caller
storage for larger tables. Borrowed arenas can cross
sibling boundaries within a Wasm invocation. Their internal calls
cannot be exported directly as host functions. Import the shared file once
per assembled consumer. Do not splice copies of declarations into group
files. Use the vendor's own order for joined API, trust, filesystem and
grants modules and isolate duplicate private and base symbols. Prefix
functions xtc_ plus the module, constants XTC_ and tests test_xtc_.
See LLP 0040.001.000 and LLP 0041.004.

### Job interface

A job lends immutable input bytes and exclusive initialized work storage
to K. Each effectful group exports
`xtc_GROUP_step(action: u32, input: Slice[u8], edit job: Slice[u64], edit bytes: Slice[u8], reply: Slice[u64]) -> u32`.
Use action 0 to start a zeroed job, 1 to resume and 2 to cancel.
The first ten job words are XtcRequest in declaration order. A reply
uses the eight XtcCompletion words in order, signed result as bits.
Zero op finishes with XtcProgress in words 10..14 and XtcRefusal in
15..17. Status 0 succeeds, 1 refuses, 2 cancels, 3 needs capacity.
Return the requested op, or zero on finish. Words 18 onward are private.
Byte IDs on this boundary are offsets to little-endian length-prefixed
byte strings. Validate ranges by subtraction and UTF-8 on text admission.
Grow initialized storage on op 1 preserving the existing contents.
Use ops 2..20 for the corresponding filesystem requests, 21..29 for
clock, entropy, environment, process, stream connect, read, write, close
and lock. Keep group-local subrequests above 29 inside K. A Rust shim
performs one primitive and returns observations, never retries by policy,
sorts, picks a path, interprets metadata or publishes its own candidate.

Keep one monotonically numbered ticket outstanding. Reject stale or
duplicate completions before mutation. Keep a handle generation alive
until K requests close or transfers it. Charge each attempted operation
once and retain progress and the first refusal across cleanup. Cancel
drains owned handles and private stages. A crash skips cleanup and reopens
visible names, including a rename whose directory sync failed. A trap
loses the unpublished attempt and exact charge. Never resume its cursor.
Reserve every fallible slot before replacing a live reference.

## Owners, group interfaces and integration order

The needs column orders integration. A ready group can start its pure
functions and replay recorded input or completion traces while its
prerequisites land. A trace is only an oracle fixture. Join the real K
calls before claiming integration. The arrows below pass immutable views
or transfer completed rows, never borrowed memory across suspension.

| Group | Lines | K operations and state lifecycle |
|---|---:|---|
| payload | 1,726 | xtc_payload verifies borrowed bytes by kind and returns the first problem. xtc_payload_step owns sorted directory frames, file loans and mobile count. It releases each file before advancing and publishes acceptance only after the last frame. |
| storage | 1,694 | xtc_storage_step, xtc_local_* and xtc_cache_* resolve paths, retain Places identities, hold locks and compare complete stamps. The cache writer syncs files before the marker, transfers the admitted directory and drops all other handles. Keep NT primitives platform-specific. |
| transport | 1,349 | xtc_transport_step, xtc_http_*, xtc_release_* own origins, deadlines, CA and body buffers, head and commit parsing, signed message and archive bounds. Pass a checked XtcArchive to the archive consumer for unpack, receive a files ID. Release socket and temporary bytes on timeout. |
| signing | 1,487 | xtc_signing_step and xtc_trust_publish_* take key, root, checkpoint and head bytes and return self-verified envelope ranges. Own canonical formatting, threshold, signature, predecessor and freshness checks. Erase private signing material on release. No origin writes. |
| archive | 2,642 | xtc_archive_step, xtc_unpack, xtc_pack*, xtc_parts_*, xtc_bootstrap own compression, manifest, file map, pin, part selection and process arguments. Supply unpack as a pure callback to transport to avoid a module cycle. Publish cache entries after admission and release staging on failure. Bootstrap composes client and catalog jobs at final linkage. |
| client | 3,335 | xtc_client_step, xtc_update*, xtc_trust_bridge_* own enrollment, app lock, root prefix, receipt, exchange and cache transaction. Persist the verified root prefix before later checks. Confirm identity and bytes before exchange. Preserve evidence after a committed exchange and unwind only unpublished stages. |
| catalog | 1,901 | xtc_catalog_step and xtc_catalog_* own ordered pins, withdrawal derivation, immutable page chain, read-only anchor and listing. Transfer checked rows or prepared bytes. Install immutable history before replacing the head. Drop temporary pages on refusal. |
| origin | 5,203 | xtc_origin_step and xtc_origin_* own validated root chain, authenticated floors, marker scan, prepared metadata and install. Hold the trust lock through installation. Preparation cannot expose bytes. After root exposure or checkpoint advancement preserve synced stages for forward recovery. |
| rotation | 2,751 | Oracle only. Drive xtc_origin_step with every rotation and crash cut, compare visible files, refusal and retry against Rust, and publish trace evidence. No second origin implementation. Wait for the origin driver. |
| publish | 3,879 | xtc_publish_step, xtc_qualify, xtc_ledger_* and xtc_publish_main own CLI parsing, required legs, signer lock, ledger, signer floor, backup, stage and repair. Commit signer state and backup before origin installation and head exposure. Release pending files and locks in reverse order. |

For payload the binary kind is Linux x64 0, Linux arm64 1, macOS arm64 2,
Windows executable 3, Windows DLL 4, Android 5, iOS object 6, iOS archive
7, unsigned device 8 or unsigned simulator 9. The binary facade
`xtc_payload(kind: u32, data: Slice[u8], edit detail: Slice[u64]) -> u32`
returns zero on success or an XtcProblem tag. The four detail words are
index, value, start and length. The caller owns and releases input and
detail storage. Never infer success from an empty payload.

The default overlay runs unmodified exact-toolchain and its direct
dependent exact-cli. The supplementary exact-static-web run with
packed-toolchain enabled exposed missing tools and separate publication
failures. Preserve these results in the study. Check actual calls through the adapter and
report every residual Rust body. The target for each group is differential
evidence before that overlay, including host errors, cancellation, retry
and seeded mutations. Shipping Rust stays in place.

### Implemented payload driver

Call with a two-byte component and strictness header followed by the
target UTF-8 bytes. Begin with 32 zero words and an empty name record
(four zero bytes) at byte offset zero. Preserve the input across calls.
The final argument of `xtc_payload_step` is an independent read-only
`file: Slice[u8]`. It is empty on entry, on errors and after a new
request. Operation numbers are local to this group.

| Op | Request | Completion |
|---|---|---|
| 1 | Grow job to word 3 slots without changing live slots | errno or a loan of at least the requested size |
| 2 | Open directory for relative path ID in word 4 | handle as result |
| 12 | Read one name through handle in word 2 | result 1 and relative name at data ID, or 0 at end |
| 3 | Close handle in word 2 | completion releases the slot |
| 4 | Stat word 4 without following links | raw Unix mode and size |
| 8 | Read the entire named file | lend the bytes as file, set reply word 7 to the length |
| 0 | Finish | inspect status and publication before consuming output |
| 255 | Invalid call or stale completion | discard malformed completion, preserve outstanding ticket |

Append the host error text to the loan on error. Keep bytes through
word 7 before executing each new operation. An op 8 success with a
length different from the file loan leaves the read outstanding and
returns 255. The name pool stays live independently of the file. Words
15..17 carry a diagnostic tag and two input IDs (name and detail).
For tag 80 the current file supplies the detail directly. Keep it
through both calls to xtc_diagnostic. Release it on the next request
or after rendering the refusal. The private header holds component, target, policy,
mobile count, stack height, sibling boundary, cleanup tag and binary kind.
Words 32 onward are the K stack. Requesting close while canceled keeps
the handle live until its completion. Drop the whole job after finish.

## Group build contract

Run `./check.sh build` from the crate root for the fleet check. It
compares the group paths with the pinned inventory and requires every
production group to supply source. It assembles one xtc.lsrk, verifies
it with Lean and builds both the native archive and the wasm32 module
with Lean. The build uses no Rust workspace, test fixtures or test runs.

Use [production.assemble](oracle/production.py) for the complete group
graph. It follows each selected group's shared imports, including
imports made by another shared module. A sibling named xtc_name.lsrk
comes from shared/name/xtc_name.lsrk. The two older names resolve to
shared/lease.lsrk and shared/paths/paths.lsrk. Only the build's
temporary search path gets those copies. The assembler reads
storage/imports.lsrk once before the group bodies. The underlying
source.py and the groups' isolated replay recipes retain their pinned
bytes. [assembly.py](oracle/assembly.py) exposes this same entry to
transport's existing import. Its integrated audit must see the storage
imports too.

The [whole-crate assembler](oracle/joined.py) also joins the 13 modules
that still lack callers. It combines their imports because K rejects
unused imports. A shared module already imported directly or through
another shared module stays a sibling, even when another operation
in it awaits adoption. In particular the
stamp index is live, while the Files and qualification users of that
index are still pending. The normal adapter uses the production graph.
Rotation links the whole archive. The full check also runs the probes
for parent and complete because the storage check runs only places.

The lead stages one unedited types.lsrk beside all consumers. Put
production source stems in a whitespace-separated group order file,
relative to the group directory, dependencies first. A separate
`join.order` overrides `order` for the combined build when an individual
group joins tests or stand-ins. Use an empty join.order for a group with
no production code. Do not include a second types file. Retain sibling
imports for public type declarations and base functions. Private
helpers are joined within their consumer. The root check follows the
rows of GROUPS.tsv, executes every available group check, and builds
the combined K graph. The full test of the payload driver then links
this graph in a disposable copy of the Rust workspace. Each group supplies its own check.sh,
evidence.json and coverage.csv. The root check requires exactly one row
per Rust path in the ledger named by GROUPS.tsv, even for untested files.
It records the hashes of the ten ledgers and reports separately. The
standalone payload build shares the root oracle and its frozen vectors
with the linked check. It imports its test helpers explicitly.


Signing lists role_support in its order. It begins a separate private
module, trust_role. Resolve the public digest and origin imports to
that module when it is in the graph. Otherwise use the standalone
base and trust files. This keeps one native export per name and gives
the private trust queue access to the original parser and writers.
The Ed25519 verifier remains a sibling module. The signing and joined
evidence pin both modules by digest.

Archive lists parts before layout and size. The pure membership
predicate in archive/parts.lsrk is also included in transport's
isolated build. The joined build reads that source once. It has no
dependency on the archive installer or on transport, so the delivery
and installation calls still run in GROUPS.tsv order.

### Archive structure and name ownership

Archive borrows decoded keys in the original map order, owns their
uppercase forms and the probe table until both validation passes
finish and releases them on any refusal. Use xtc_archive_plan first,
xtc_archive_windows when requested, then xtc_archive_manifest. The
archive-only graph includes payload for its target diagnostics.
The grants path module uses the vendor's SHA-256, text, paths and
codec sources with the shared base text imports. No shared type changed.

### Optional part and bootstrap boundaries

Use xtc_parts_install for the complete preflight and per-part loop.
The Rust interface retains physical child results and the deadline,
and executes the commands in archive/README.md. Run xtc_bootstrap on
the raw arguments before using any decoded flag or operand index.
The app pin selector takes a decoded value view. Host filesystem
operations and JSON input decoding remain open work.

### Extraction

xtc_unpack_step owns the next request, entry count and mode, the
number of checked members, failure order and publication. The caller
retains the byte buffers, decoded manifest and physical map until
the terminal reply. Only a successful finish releases the result to
the caller. Drop all transient storage on error or cancellation.
The nine requests and their fields are in archive/README.md.

### Output records and integrated case audit

xtc_archive_tar measures and writes one record or the two terminal
blocks. The adapter appends only the requested output loan. Keep
the bytes private until the archive is complete. The Unix test
overlay reuses Cargo's exact archive and targets binaries with
one test per process, including child bootstrap calls. Compare
each recorded call with the current source and library fingerprint.
A case with no completed call stays visible in the audit.

### Manifest encoding

Use xtc_archive_json on the ordered map views after validation.
Prepare the uncompressed member from the exact returned byte count.
The live map and its physical storage stay with the caller. The K
writer uses base_quote and base_digits and a private policy bridge
to the original toolchain API component names. No shared row or
vendor source was changed for this operation.

### Origin operations available to rotation and publish

Use xtc_origin_merge for authenticated targets and timestamp rows,
xtc_origin_clock for advancing the timestamp and wall-clock floors
and xtc_origin_marker to render witness names. xtc_origin_stage
orders open, lock, stage creation and the two directory syncs.
Use the bit assignments in origin/README.md. The current adapter
still performs exposure, recovery and cleanup. The rotation tests
can drive the real staging and floor operations and retain their
own crash and retry observations. Shared declarations are unchanged.

### Trust directory and cleanup

Use xtc_origin_scan mode 0 to enumerate canonical roots and modes 1
and 2 to probe metadata. Mode 3 orders stale snapshot removal,
directory sync, superseded checkpoint removal and the final sync.
Retain the names in iteration order for K-selected index access.
A crash discards all work state. A new scan observes the remaining
files. The scanner imports base_integer, base_sort64 and base_validate
from the unmodified base snapshots.

### Client and app exchange

Client imports the existing transport wire helpers for digest
decoding. Use the two independent receipt and age decisions before
displaying an update. The optional state codec keeps an absent key
history distinct from an empty history and returns the first refusal
in the same order as the stored Rust schema. Use the byte and word
loans described in client/README.md.

Drive xtc_client_exchange to completion with the identity, read,
exchange and sync effects requested by K. The host holds errors
until the winning ticket is known. Only the disarm operation releases
the commit guard without calling it. The initial sync can fail before
a change is observed during recheck. Preserve both files if a later
identity check fails. After a crash use a fresh job on the recorded
journal. The outer updater, initial journal construction and trust
activation still require Rust.

### Read-only catalog

Use xtc_catalog_step to derive withdrawal flags in ascending ledger
order. Start xtc_catalog_row with a new job for each head. Read only
on request, then supply the requested parse result before publishing
the pin. The catalog title and line builders have sizing calls. Switch
from directory to root-file verification only on the initial file
observation. The directory route keeps its exact persisted floors,
including absent key history. The root-file route uses the smaller
of its issue time and the current time. Neither route requests a
write. See catalog/README.md for the operation and completion loans.
Catalog imports the transport wire helpers in isolation and uses the
existing definitions in the joined build. Shared layouts are unchanged.

### Rotation replay

The rotation group links the native archive from `./check.sh build`. It contributes no
second implementation of origin state. The scratch observer copies
borrowed inputs before the call returns. The Rust tests own key creation,
crash injection, file assertions and cleanup. See [rotation](rotation/README.md)
for how fixed and newly generated inputs are compared.

### Publisher command and signer ledger

The Unix binary shares the generated K library with the crate. Pass UTF-8
argument bytes and exclusive u32 ends to xtc_publish_step. Zero refuses.
The other tags select a command, optional freshness, a repair pack and
a trust bridge as described in [publish](publish/README.md). The binary
borrows the resulting inputs until the selected effect returns.
xtc_publish_clock selects the earlier bound for origin recovery.
xtc_publish_floor checks the previous signer checkpoint against a
candidate. Success permits signing. The old file stays authoritative
until the rename and directory sync complete. A signer operation keeps
exclusive access throughout. No record layout changed.

### Local archive retention

xtc_archive_retention takes an integer type tag, a signed limit and
a row count. It refuses a bad limit before any record access and gives
the exact length of the retained prefix after validation. Original
records arrive sorted by descending sequence and name. xtc_archive_live
borrows the retained hashes and one raw archive name. Zero requests
removal, one keeps the archive and two refuses a malformed hash loan.
The driver owns the paths and performs each requested unlink once.

### Gzip input

When linking archive, join vendor/asset-bake types, message, inflate
and deflate before the archive sources. The private AbBits record and
Huffman functions stay together. No shared toolchain declaration
changes. xtc_archive_gzip owns input position, growth requests and the
verified output length in a three-word job. The driver resubmits the
same immutable input after growth, releases unverified output on any
failure and publishes only on zero. See [archive](archive/README.md).

### Signer backups

xtc_backup_receipt writes the ledger length and digest. xtc_backup_check
owns legacy signature iteration, prefix bounds and hash comparison in
a two-word job. xtc_backup_ack validates the complete captured stdout
and the trust digest. The driver invokes the backup executable and
retains the signed files until both receipts have been published and
the directory sync completes. See [publish](publish/README.md).

### Saved trust state

xtc_state_load requests a bounded confined read from storage, then
selects absence, passthrough failure or decoding. xtc_state_reason
delivers the original refusal text. The client adapter materializes
the TrustState required by the trust crate from the decoded spans.

### Catalog history storage on 335a4d45

Stage catalog/history.lsrk as catalog_history.lsrk, a sibling that
imports XtcSpan from the frozen file. The validated offsets go to
xtc_history_link. Its arenas own commit spans, probe slots and links to
the nearest prior occurrence. Only the resulting flags cross back to
the catalog caller. Every call starts from an empty table. No address
or arena is retained after return.

### Hourly commands and legs

Pass the ordered command results from xtc_qualify_command to
xtc_qualify_legs. Its temporary index is the supplied u32 order loan.
Only success makes those ordinals visible. One record has a single
OS and architecture, so compare the unit then the capability scope.
Preserve the entire tuple when returning the set to the cross-platform
requirements check.

### Signer and timestamp inputs

After authentication, supply the chain hash at the signer version
to xtc_origin_signer. Use the signer checkpoint as the read-only
input and the two live floors and time as exclusive loans. A conflict
on the second merge preserves the result of the first. Use
xtc_origin_bound on retained timestamp markers before considering any
later marker. Do not publish a timestamp above a signed bound.

### Post-commit stage handling

Use xtc_origin_finish for both mutable stage renames, the final sync
and stale cleanup, and the destructor. On a post-commit error pass
the failed rename source and the remaining names to xtc_origin_forward
before releasing the prepared object. On success clear only the
indicated live slots. Never undo an exposed root or committed checkpoint.
