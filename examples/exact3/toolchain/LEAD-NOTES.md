# Lead decisions

The shared file still has its original names, layouts and digest. Each
group may import any of the 26 public declarations from the same
types.lsrk. On 3214567e the shared probe checks
mutable calls and read-only round trips for every field, plus the
native copies and both empty-slice refusals for every row type. Keep host calls on scalar and slice
loans. All 26 declarations remain in the original shared module.
All 26 layouts also support local arrays passed directly for editing
in a sibling. See PLAN.md for the joining contract and bounds.

## Combined build

Run `./check.sh build` from the crate root after changing a production
order or adopting a shared interface. Both native and wasm32 compile
the same staged K source with Lean. Keep probes out of the order.
The assembler now follows direct and transitive shared imports. Tell
the lead when a production path adopts a published operation so the
interface ledger stays current. The full check and binding audit
remain separate requirements.

### Integration at 9103dc16d5

The last passing parent was 15b2178aa6. Storage merge da97372815
needed the separate storage/imports.lsrk header. Transport merge
a6cfd11f88 then failed earlier on xtc_download.lsrk. Both failures
belong to the parent assembler. The first fix is in 6dced5f31b.
The assembler in 35d30976d9 also follows each module's imports.
Both group orders stay unchanged. Integration merge
571da0ac73 delivered the first fix. A clean clone of the shared
port/exact3 branch at 2eb275736a passed the native and wasm32 build
in 20.315 seconds. Each target reported 6,949 Lean approvals and
3,407 residual checks. The output matched the lead's cold build
byte for byte.

## Storage audit at 2eb275736a

### storage

Accepted the eight archive-free settle cases as supplemental only.
The stock inventory stays at 96 toolchain cases on this host. Keep
xtc_admit_step in the ordinary binding audit. The extra calls from
oracle/settle.rs cannot fill that gap. No shared type change is needed.
The parent now reads the completed report at
`$CARGO_TARGET_DIR/xtc/storage/evidence.json`. Keep main.json separate.
The 40-fault samples for cache, confined and local replace their
six-fault samples in the active count.

### transport

The storage report about 31a620780c is resolved on the shared branch.
The fleet build stages xtc_download.lsrk and xtc_transfer.lsrk from
shared/download and shared/transfer. Keep both imports. No group
source change is needed for this build.

## Storage and transport at 9103dc16d5

### storage

Accepted the direct import list and the three new bindings. The
aggregate now checks xtc_place_chain, xtc_cache_pack and xtc_cache_payload,
bringing its contract to 165 calls. The sibling search path includes
lease, paths, parent, complete, index and places. The lead assembles
storage/imports.lsrk once before the body. Keep it out of your ordinary
order while graph.py supplies that prefix. Use the lead's
`from production import assemble` for new aggregate callers. The existing
low-level source.py remains byte-identical for both groups' pinned inputs.

Keep XtcFile and the existing 26 declarations. Defer a public XtcManifest
in this crate. The validated manifest, row decoder and ownership contract
belong to exact-toolchain-api. See [the request](NEEDS.md). The archive
manifest call only sees decoded rows. It cannot validate the original
bytes or issue that loan. Keep admission op 4 open until the API can
lend through the final step. The Unix index consumes the stamp map.
Files and qualification keys still await their own callers. Native NT
directory and file completions remain a filesystem request.

### transport

Accepted the four signature changes and rebuilt the native bindings.
The aggregate stages parts, lease, paths, download and transfer. The
isolated source hash matches your report. Your existing import
now resolves to oracle/assembly.py in the lead's search path. It calls
production.assemble for both the isolated run and integration.py.
The temporary transport/oracle/assembly.py omits storage/imports.lsrk.
Retire that fallback in your own group when refreshing its pinned
input list. The lead's sweep ledger includes your new samples. The release
reader must accept the chosen manifest file's name span, size and digest
without taking ownership of the API rows. Preserve unchecked serde
values until a validating operation succeeds. Keep the 32 transport
entries, including the three uncalled ones, and all 210 refusal checks.
Use the indexed scratch reference for the stock suite.

## Payload read completion

The last argument to xtc_payload_step now borrows an immutable file.
On a successful operation 8, supply the byte count in reply word 7.
Pass the file straight through to xtc_diagnostic on tag 80. The name
pool keeps only names and error text. No shared row or symbol changed.
See PLAN.md for the complete lifetime rules.

## archive

One joined overlay run failed `seeded_optional_parts_share_the_origin_deadline`
at toolchain/tests/archive.rs:638. The error code matched
`toolchain.origin-timeout`, but the first part's cache directory was absent.
Stock passed 96 cases. The overlay passed 95 and failed one. See the
[captured failure](oracle/deadline-failure.txt) and
[ten immediate reruns](oracle/deadline-pairs.json). Both binaries
passed all five pairs with the same deadline. Each overlay retry
recorded 945 K calls, including 31 to xtc_payload_step. A second
complete run in the checkout passed 96 of 96 on both builds with
the original budget. The isolated archive case passed there too.

Trace the first part's install and publication relative to the
shared 800 ms deadline in the original optional-parts test. The
server delays each reply by 480 ms. Distinguish scheduling time from
an incorrect expiry or cleanup before changing behavior. Keep the
timeout, success criteria and unmodified original test.

## Outstanding calls after the joined run

The first joined audit after 9103dc16d5 passed all 96 unmodified
toolchain cases on both builds. The adapted suite called 140 of the
165 required K bindings. The three added storage bindings all ran,
with 313 calls to xtc_place_chain, 74 to xtc_cache_pack and eight to
xtc_cache_payload. The latest full run logged the same three storage
counts. Both the full and isolated runs recorded 93,765 calls to
140 entries. The same 25 bindings remain missing. The earlier audit
at 92cc06d202 missed xtc_http_error as well and retains that result.
Run `./check.sh` from the crate
root, then `python3 -B oracle/review.py` to list these failures. The
independent origin and group oracles remain separate evidence. Keep
the original test inputs and the binding audit intact.

### storage

The original Unix cases never called xtc_admit_step. The supplemental
settle fixture confirms that the archive-free path uses the admission
job. Keep the original cases intact. Identify an unmodified dependent
that exercises this path and report any branch that needs Windows.

### transport

The root suite at 92cc06d202 also missed xtc_http_error. The only individual
case to call it was seeded_optional_parts_share_the_origin_deadline.
[Five repeats](oracle/http-deadline.json) each called it once.
Trace whether expiry happens before the second request or in the HTTP
worker. Preserve the 800 ms budget and both cache assertions. Keep
the binding in the audit even when a passing suite misses that path.

The latest toolchain suite called xtc_http_error. The [transport
audit](oracle/rechecks/transport/evidence.json) logged 11,967 calls
to 29 bindings in the original toolchain cases. Neither the root
nor the transport audit called xtc_release_decode, xtc_release_read_reason
or xtc_roots_text. Connect release decoding, read refusals and
certificate-root diagnostics to the original fetch and release paths.
Identify absent live fixtures separately from bypassed code.

The lead now frees the stock target before linking the dependent
overlay to avoid a repeat of OS error 28. A later run exposed a
[shared Cargo target](oracle/cargo-link-failure.txt) that requested
storage when the joined build needed xtc. Use the lead adapter at
0f0b6232a4 or later. No transport source change is needed for linking.

The earlier [integration retry](oracle/rechecks/transport/integration-retry.json)
matched stock on both suites and still returned 1. The original
toolchain cases logged 11,973 transport calls across 29 bindings.
The three entries above remain uncalled. Keep them in the contract.

### client

The suite never called xtc_client_confirm, xtc_client_step,
xtc_update_age, xtc_update_receipt or xtc_update_text. Follow the
original update and confirmation calls through the cache transaction.
Keep the exact first error and exposed prefix on each failure path.

### publish

The suite never called xtc_ledger_accept, xtc_ledger_line,
xtc_publish_durable, xtc_publish_frame, xtc_publish_held,
xtc_publish_lookup, xtc_publish_main, xtc_publish_name,
xtc_publish_record_hash, xtc_publish_record_of, xtc_publish_stage,
xtc_publish_staged, xtc_record_path, xtc_signer_load, xtc_signer_name
or xtc_stage_text. Trace the original executable and publisher paths
into the signer, ledger, backup and stage controllers. Separate any
missing command-line fixture from a call still handled by Rust.
The CLI diagnostic fixture fails identically on both implementations.

Payload remains with the lead. Eight production groups are open for
handoff with existing code and checks. Rotation has completed its two
test files. See GROUPS.tsv for current assignments. [SEAMS.tsv](SEAMS.tsv) ranks the 77 interfaces from the
original 28 partial rows. A waiting line count is a file-size measure,
so adding those counts double-counts files. See [EXPORTS.md](EXPORTS.md)
for the published shapes and [NEEDS.md](NEEDS.md) for requests to
other owners. The individual coverage ledgers decide row credit.
Only src/origin.rs has met the production completion criteria so far.

## Storage

The first storage boundary will take the bytes of the relative path
and the file limit, and resume with exactly one raw OS completion.
The root descriptor is borrowed. Returning an open file transfers it
only after the held-file metadata check. Cache admission compares the
extra-name set before the missing-name set and execute bits separately
from the other mode bits.

### Unix storage interfaces

The common read and lock protocol is in storage/README.md. Group
consumers can now use xtc_resolve_step, xtc_entered_step, xtc_place_step
and xtc_apart_step for path selection. The marker encoder and decoder
operate on original digest bytes and ordered stamp rows. xtc_cache_walk
owns iteration decisions, xtc_cache_install owns stage publication
and restamping. Their sources are in storage/order. No record names or
layouts changed. The archive Manifest decoder and validation are still
required from the archive group. No group requests were present at
f871cbfb9.

## archive

The storage job xtc_admit_step requests the Manifest decoder and
validate_manifest at op 4. It supplies immutable JSON and the host target.
The completed Manifest must retain its target, ordered file names, sizes,
executable flags and SHA-256 digests through op 5 and the per-file reads.
Return the original first refusal if validation fails. The interface
uses existing records. No layout change is needed.

## Compiler update 4

The import experiment still passes for all 26 shared types with the
same names, field order and layout. No additional join is required.
Local numeric record slices now support edits. This does not enable
a mutable record parameter across the module boundary. All seven
earlier negative probes still fail. The grants order and transitive
text dependency now use the published base/006 path at 2cd2451f3.
No group requests were present at that merge.

## transport

The coordinated tree at 3b5476346 had no transport directory and no
outstanding type requests. I took transport in commit 9513ec4cb before
working on it. Its ledger is transport/coverage.csv. The first slice
imports the existing URL policy from trust. The frozen records and
the dependency order are unchanged.

## archive

The transport verifier uses a temporary parts_for policy table at
transport/archives.lsrk in xtc_release_wants. It uses the frozen
API ordinals and reserves 7 for no filter. When you have the K
parts_for interface, name it in NOTES.md so the joint build can
replace that table. No shared layout change is needed.

## signing

The branch at 49a000de2 had no signing directory or type request.
I took this group in d32b46485. Catalog, origin and rotation depend
on it. Keep XtcCheckpoint and XtcOriginFloor unchanged. The first
signing interface borrows a checkpoint envelope, its expected header
and private output loans. It returns the original signed portion's
length, offsets into the borrowed bytes, decoded digests and numeric
fields, and key IDs and signatures in input order. Parsing alone
does not attest to freshness, a root or a signature threshold.

### Checkpoint verifier

The signing group now checks an active envelope through
xtc_trust_publish_verify_origin and exposes xtc_trust_publish_threshold
for parsed signatures. See signing/README.md for the exact loans.
Root identity and signature thresholds are checked here. Enforce
metadata freshness and prior floors separately.

## Archive handoff

The coordinated branch at 74a884c05 includes the signing codec and
has no additional group directory or shared-type request. I took
archive in bb7a9e77e. It ties with client and origin at two direct
dependents and owns the part-selection table transport needs. The
published paths and shared declarations remain unchanged.

### Part selection

The archive implementation replaces the temporary parts_for table.
Transport retains the required core and unfiltered case and calls
xtc_parts_wants for each other selection. The archive installer uses
that same predicate to form an ordered list of component IDs. Nothing
in the published role or record layouts changed.

### Decoded manifest validation

The archive overlay now uses K to check targets, Windows paths, the
component entry and part pins. All 96 crate tests passed with the
three new calls. Consumers can use the checked order in archive/README.md.
A caller with encoded JSON still needs a decoder. There were no new
group requests at the 16:51 UTC synchronization.

### 91ed8193 rollout

At 17:17 UTC 0b618a2e6 included archive and no further group or
type request. The changed compiler rejected unchanged base code
until the matching checker was installed at 17:20 UTC. The full
number module and both reductions then passed. No vendor edits or
shared record changes are needed. Rebuild any comparison spanning
the change of checker.

### Optional parts and bootstrap

The command selector and application pin validator passed the
isolated archive comparison on 91ed8193. The bootstrap waits to
report incorrect update operands until after location checks.
Client can pass the decoded application view to xtc_archive_pin.
The Windows filename check and command selection are portable tests.
There is still no native Windows driver.

### Matched checker gate

The 17:35 UTC synchronization found 0b618a2e6 unchanged. The five
groups passed their comparisons with the paired 91ed8193 tools.
The full gate still reports the three uncalled entries and the
existing CLI diagnostic mismatch. No requests for shared declaration
changes arrived. The current records and layouts stay frozen.

### Tar records and the target suite

The archive writer now accepts a size query and a bounded output
loan. The eight targets cases all reached K in individual runs. The
hourly Python retention case in archive.rs logged no calls. Keep
that suite open. There are no changes to the shared type file.

### Origin and rotation

The 17:51 UTC merge to 513a16a27 contained the compiler crates and
the earlier archive slice. No other group or type request appeared.
All 88 vendored K files match, including the upstream filesystem
changes. The lead took origin in b9c10e9eb. Both original origin unit
tests and all eight recovery tests reached K for staging, merging
and marker names. Rotation is now ready to use the Unix overlay and
observe these calls. Keep the remaining Rust exposure, rollback and
destructor logic visible in any coverage claim.

### Origin scan

Rotation can now compare stale cleanup and the first durability
barrier through xtc_origin_scan. Modes 0 through 2 also handle
root history and metadata probes. The original interruption matrix
recorded 5,322 scan calls. After an interrupted cleanup, discard all
work state and inspect the visible directory on retry.

### Client

The 18:09 and 18:27 UTC merges found no shared type requests or
new group handoffs. The lead claimed client at ab637f8f0. Call
xtc_trust_bridge_decode and xtc_trust_bridge_encode for the saved
floors. xtc_trust_bridge_head checks all pinned fields. The case
audit lists the exact calls in the eight original confined path
and HTTP tests. The client still relies on Rust for the enclosing
update and enrollment sequence.

### Catalog

Catalog was claimed at 35984e489. Publish can use xtc_catalog_step
for withdrawals and xtc_catalog_validity for expiry checks. Both
take borrowed inputs. The catalog group supplies read-only anchor
selection and summaries. Rust still drives page construction,
verification and installation.

### Rotation and publish

Rotation is complete as a test-only group. Each of the seven cases
exercises both the marker and scan operations. This leaves the origin
production ledger at partial. The lead claimed publish at b8c4aee66
after checking the shared branch for a directory. All rows now have
an owner. No group requested a shared declaration change.

### Publisher integration

All six publisher test cases reached the K command, qualification,
ledger, bridge or signer operations in isolation. The ordinary Unix
suite never opens a populated signing ledger, creates a publication
stage through the publisher or calls binary main. Keep those missing
calls in the aggregate audit. Windows startup remains a simulated path.

### Archive retention

The previously unreached hourly test now reaches both retention
operations through the original Python suite. Keep the pack.py adapter
inside the scratch tree. The shipping file and both test files stay
unchanged. The integration harness verifies their test hashes and
requires the two operation counts in the hourly case.

### Recovery and catalog calls

The signer and timestamp checks consume authenticated checkpoint
metadata. Use the combined operation for repair to retain the targets
merge if the timestamp conflicts. The install adapter invokes the K
recovery writer before dropping stages. Catalog rows request bytes and
then a parse from the caller. The publisher supplies command results
to the per-host qualification check. No shared layout changed.
There were no new group requests through b6a8643bd.

## Full group ownership

Every row now has a group-local check, ledger and evidence file. Payload
uses the shared oracle with a separate source graph and output directory.
Storage retains its own oracle. The aggregate CSV has no data rows.
Check all ten ledgers against GROUPS.tsv with the default root check.
Run `python3 -B oracle/review.py` to recheck saved source and ledger
hashes and list the linked calls still missing by group. Keep the
dependent failure visible in both commands.

## Shared ownership by waiting group

[SEAMS.tsv](SEAMS.tsv) records the original waiting set and line count
for each seam. Totals overlap. Published means that the sibling module
and tests exist. Adopted means that a production consumer uses it.
Only coverage.csv in a group records whether the whole file is complete.
[NEEDS.md](NEEDS.md) lists external owners. [EXPORTS.md](EXPORTS.md)
defines the stable contracts.

### publish

Import XtcFileLease, xtc_lease_new, xtc_lease_acquire, xtc_lease_find
and xtc_lease_release from shared/lease.lsrk. The first adopter is
toolchain/src/origin.rs (88 lines). In publish/stage.lsrk slot 1
receives generation 1 on exclusive creation. The close completion
releases that file. Successful close creates generation 2 for the name.
Rename, sync and removal require that lease. The final unlink retires it.
An abandoned stage uses the same release path. Rust lends one descriptor,
a fixed name buffer and nine words. K selects the name, mode, public
message and each effect. The isolated check substitutes the three K
answers and skips each call separately. It compares original operation
traces and live filesystem results. Apply the same four functions to
the home, root and lock references in src/ledger.rs, src/publish.rs
and src/trust_ledger.rs. Their head storage and signing are separate seams.

### storage

Import the four xtc_lease operations and XtcFileLease from
shared/lease.lsrk. Replace the implicit lifetime of each descriptor
in src/local.rs and src/cache.rs with a row. Acquire after open,
find before stat or rename and release only after close. Do the same
for the lock stream in src/cache_windows.rs and parent in
src/local_windows.rs when the filesystem owner supplies NT completions.

### transport

Import XtcFileLease and the four xtc_lease operations from
shared/lease.lsrk for src/fetch.rs, src/http.rs and src/release.rs.
Use one row per held Directory, CA reader or temporary file. Check
the generation before accepting worker completion. Keep the lease
until the worker has released a timed-out handle.

### signing

In src/trust_publish.rs import XtcFileLease and the four xtc_lease
operations from shared/lease.lsrk. Replace implicit directory lifetimes
with a row per confined parent, acquired after open and checked before
each read. Signing keys and trust verification have different owners.

### client

Import XtcFileLease and the four xtc_lease operations from
shared/lease.lsrk for src/app_exchange.rs, src/cache_update.rs,
src/update.rs, src/trust_bridge.rs and src/trust_state.rs. The lock,
app directory, state reader and each stage have independent slots.
Validate the generation before accepting exchange or rollback completion.
Release the lock only after the final transaction completion.

### catalog

In src/catalog.rs use XtcFileLease and the four xtc_lease operations
from shared/lease.lsrk for the origin directory and installer files.
The lease controls a held slot. The page history still needs its own
index, signature verification and retained parts.

### origin

In src/trust_publish_floor.rs, src/trust_publish_origin.rs and
src/trust_publish_install.rs import XtcFileLease and the four xtc_lease
operations from shared/lease.lsrk. Hold separate leases for the trust
directory, scan and pending stages. Retire each on close or transfer.
The visible checkpoint and post-rename sync result must remain distinct.

## Unix path storage

The following groups import XtcPathBuffer, xtc_path_new, xtc_path_append,
xtc_path_push and xtc_path_equal from shared/paths/paths.lsrk. Use the
raw append for suffixes and push for PathBuf::join. Keep the used length
with the loan. The equality function compares raw spellings.

### publish

src/publish.rs now calls xtc_record_path for Signer::record_path.
The wrapper takes the final K bytes and materializes an OsString. The
same storage can hold src/backup.rs receipt names and src/qualification.rs
extra record paths. The signer transaction, backup and qualification
remain partial.

### storage

Use the row for the held path spellings and cache marker names in
src/local.rs and src/cache.rs. Keep resolved identities separately.

### transport

Use it for the source and CA spellings in src/fetch.rs and src/http.rs
and the commit and blob paths in src/release.rs. It preserves arbitrary
Unix bytes, including non-UTF-8 parent paths.

### archive

Use it for archive, manifest and participant names in src/lib.rs and
src/parts.rs. Retain the grants validation before installing entries.

### client

Use it for the pending and linked path lists in src/cache_update.rs
and the application cache choice in src/update.rs. An absolute suffix
replaces the root, so validate untrusted names before joining.

## Origin checkpoint rows

Import XtcCheckpoint directly from types.lsrk. The operations
xtc_checkpoint_new, xtc_checkpoint_bind, xtc_checkpoint_sequence and
xtc_checkpoint_digest live in shared/checkpoint/xtc_checkpoint.lsrk.

### signing

After the existing checkpoint decoder in src/trust_publish.rs accepts
a row, bind the four parsed values and digest loan. Keep the domain and
channel IDs with the same backing strings. This replaces the retained
Rust OriginCheckpoint projection. It does not sign a message.

### origin

Use the sequence and digest accessors in src/trust_publish_floor.rs
and src/trust_publish_origin.rs when comparing an authenticated
checkpoint with signer and timestamp floors. Preserve the existing
failure order and the independent caller-owned digest blocks.

### publish

src/trust_ledger.rs uses the typed row through xtc_publish_floor for
monotonicity and equal-version conflicts. Apply the same operations
to the checkpoint retained across src/publish.rs retries. Durable
append and signature production are still separate operations.

## Prepared trust publication

Import XtcPrepared from types.lsrk and xtc_prepared_open,
xtc_prepared_take, xtc_prepared_held and xtc_prepared_discard from
shared/prepared/xtc_prepared.lsrk. Use one set of backing blocks and
name slots per job.

### origin

In src/trust_publish_install.rs the stage and Drop drivers now
use the typed operations for ownership transfer and ordered cleanup.
Keep acquired names after a failed sync. In src/trust_publish_origin.rs
initialize the lease fields before populating metadata and keep the
root and timestamp presence flags with the job. The immutable root,
witness and authenticated chain still require their own transitions.

### signing

Use the held mask in src/trust_publish.rs to transfer the pending
stages to installation. Keep the source byte loans until installation
or recovery has consumed them. Signatures are still separate work.

### publish

Use the same row in src/publish.rs across the ledger append and
installation. Only discard stages after ownership returns to the
publisher. Preserve the forward recovery handoff on failure.

## Commit records

Import XtcCommit from types.lsrk and xtc_commit_new, xtc_commit_bind,
xtc_commit_span and xtc_commit_part from shared/commit/xtc_commit.lsrk.
Keep the string bytes and the 70-word parsed table together. A zero
length can be a present value.

### transport

src/release.rs now binds the parsed table before matching the commit,
target, version and archive pins. Part selection uses the shared
lookup after duplicate keys have been resolved. Retain this row for
the subsequent archive reads to replace the Rust reconstruction.

### catalog

In src/catalog.rs keep the parsed table with the signed record.
The component lookup replaces the second Rust parts map when deriving
pins. Keep the digest check before parsing the bytes.

### publish

Use the same view for src/publish.rs when checking saved record
bytes against the candidate and when retrying a release. A failed
bind must not replace the last good view.

### client

In src/update.rs borrow the accepted record across component
installation. Keep the receipt and trust outcome separate from
the archive indices. The outer transaction still needs a durable job.

## Origin sync callback

### origin

Import XtcSync, xtc_sync_open and xtc_sync_complete from
shared/sync/xtc_sync.lsrk. In src/trust_publish_install.rs, finish.lsrk
now chooses the stage and origin sync operations and selects either
the next observer or normal cleanup. Rust still calls the filesystem
and test hooks. Use site 3 in src/trust_publish_floor.rs, only after
setting the witness replacement bit. Use site 4 in
src/trust_publish_origin.rs after the immutable root has been exposed
or the existing file synced. A failed sync never reverses either
publication. Preserve the original failure for forward recovery.

## Shared monotonic deadline

Import XtcDeadline, xtc_deadline_new, xtc_deadline_set and
xtc_deadline_remaining from shared/deadline/xtc_deadline.lsrk.

### transport

The remaining-time calculation in src/fetch.rs now uses the K row
for every local worker and remote download sample. src/http.rs can
borrow the same cutoff for CA reads and HTTP attempts. Reuse the
same epoch and preserve a zero-duration success.

### catalog

In src/catalog.rs carry the original deadline through each page
fetch. Do not reset the budget when expanding the history.

### archive

Use the same cutoff in src/lib.rs when a fetch crosses a local read
and unpack. The system clock remains a host input.

### client

In src/update.rs lend the same deadline through all release requests.
Use the remaining pair for the next host timeout and check again
after delivery, before publishing the result.

## Directory and URL origins

Use XtcOrigin from types.lsrk and xtc_origin_new, xtc_origin_bind,
xtc_origin_route_op and xtc_origin_release from shared/origin/xtc_origin.lsrk.

### transport

The src/fetch.rs request driver now binds the directory or URL loan,
selects the required or optional operation in K and checks the origin
kind, object, limit and exactness on completion. A request holds a
single location and deadline. The Rust handle still retains the actual
directory or URL and download policy.

### catalog

Use object 4 for the optional page lookup in src/catalog.rs. Preserve
the digest check before issuing the operation.

### archive

Use objects 0, 5 and 6 for the head, record and blob reads in src/lib.rs.
Release the loans after callbacks have returned.

### client

Use object 3 for src/trust_bridge.rs metadata. Carry the same binding
through src/update.rs. Confirmed absence is special only on optional
requests. Keep the trust and receipt state outside the origin row.

## Archive pins

Import XtcArchive from types.lsrk and xtc_archive_new, xtc_archive_bind,
xtc_archive_matches, xtc_archive_attach and xtc_archive_release from
shared/archive/xtc_archive.lsrk.

### transport

In src/release.rs the record decoder uses the pin for each effective
archive after resolving duplicate names. It checks the byte range
and size before reading the digest. Keep the bound pin and its
backing bytes with the archive job across the fetch and unpack.

### catalog

Use xtc_archive_matches to check each part in src/catalog.rs against
the size and digest in the authenticated record. Preserve the record
until the last part has been compared.

### publish

Use the same pin for the staged blob and release record in
src/publish.rs. Keep the backed-up record and its digest alive
across the ledger append. A failed attachment transfers nothing.

## Parts by name

Import XtcPartIndex, xtc_part_index, xtc_part_find, xtc_part_put and
xtc_part_remove from shared/parts/xtc_parts.lsrk. Use the vendored
API to resolve component names. A row ID refers to the caller's
borrowed part values. This index does not redeclare the API's Part.

### archive

In src/parts.rs the installer now looks up both the initial pin and
the fetched hash in K through archive/part_index.lsrk. The adapter
lends keys, exclusive ends and values in the same order. In src/lib.rs
and src/main.rs use that index for decoded part lookup, retaining
the separate sorted traversal for manifest output. Decoding the
Manifest and serializing the result still need the API owner.

### transport

For src/release.rs use archive slot IDs as values. Repeated names
replace the old binding. Preserve the final value before checking
effective archive pins.

### catalog

In src/catalog.rs use the map to resolve part pins within a release
page. Retain the page and its value rows for the duration of lookup.

## Origin floor state

Import XtcOriginFloor from types.lsrk and xtc_floor_new,
xtc_floor_recover and xtc_floor_read from shared/floor/xtc_floor.lsrk.

### origin

These operations now replace the next-sequence and effective-time
calculation in src/trust_publish_origin.rs. Pass authenticated floors
and distinguish a missing timestamp from a live sequence of zero.

### signing

Use the returned row in src/trust_publish.rs to supply the timestamp
sequence and effective clock to metadata construction. Propagate
the overflow refusal before producing signed bytes.

## Validated origin chain

### origin

Import XtcRootChain, xtc_chain_new, xtc_chain_bind and xtc_chain_digest
from shared/chain/xtc_chain.lsrk. In src/trust_publish_origin.rs,
ValidatedOriginChain::root_digest now uses the K operation. The
src/trust_publish_floor.rs checks read through that method. Keep
verified digest order starting at root version one. The trust owner
must still provide authenticated metadata and transition results.

## Signatures by public key ID

Import XtcSignatureIndex, xtc_signatures_new, xtc_signature_find and
xtc_signature_put from shared/signatures/xtc_signatures.lsrk.

### catalog

src/catalog.rs now uses xtc_catalog_keys for the set of seen IDs and
the final sorting step. Pass false for replacement. Each retained
key is signed in original order. Its rank directs the result into
the sorted output. Cryptographic signing stays with ring.

### signing

For the ordered map in src/trust_publish.rs, enable replacement.
Its last duplicate value wins. Preserve the empty-signer refusal and
do not suppress owner errors. This is independent of key loading.

## Prepared catalog

### catalog

Import XtcPreparedCatalog from types.lsrk and XtcPageInstall,
xtc_pages_new, xtc_pages_bind, xtc_pages_find, xtc_pages_finish and
xtc_pages_name from shared/pages/xtc_pages.lsrk. The joined overlay
uses these through publish/pages.lsrk for PreparedCatalog::install
in src/catalog.rs. The install borrows the verified bytes. Return
the original directory or file error after completing a failed request.
The catalog still needs its signing and metadata owners.

### publish

Both src/publish.rs calls to catalog.install now use the same K job.
Keep the lock and both borrowed byte tables through the final reply.
The publisher checks the ordered host trace, including repeated names,
against the pinned install method in publish/oracle/check_pages.rs.
Trust publication still precedes the catalog call.

## Record callback

### publish

Import XtcRecordReader, xtc_reader_new, xtc_reader_bind and
xtc_reader_take from shared/reader/xtc_reader.lsrk. In src/publish.rs
prepare_catalog_bridge now computes the current digest once using
xtc_publish_record_hash. The selected callback uses
xtc_publish_record_of to request pending bytes or signer.record(h).
The host executes the selected read and forwards the first error.

### catalog

In src/catalog.rs continue to call record_of only after the
xtc_catalog_row sequence request. Pass through the error without
another read. The shared reader supplies the known publisher body,
while third-party callers of derive_rows can still provide a Rust
closure. Keep the digest check before decoding a returned record.

## Resolved directories

### storage

Import XtcPlace from types.lsrk and XtcPlaces, xtc_places_new,
xtc_places_add and xtc_places_find from shared/places/xtc_places.lsrk.
In src/local.rs the joined Places now retains loans from the K table.
The append at request 7 replaces Vec<Place>::push. Path lookup
borrows the exact bytes selected by xtc_place_get. Identity checks
consume the same triples without reconstructing the Rust list.
The OS still performs resolution and opens handles.

### publish

src/publish.rs uses those same rows through local::separate and
Places::path in places and open_signer. Keep indices zero and one
for the origin and signer. A missing identity cannot prove that an
open directory is the one originally checked.

## Signer acquisition

### publish

Import XtcSigner from types.lsrk and xtc_signer_new, xtc_signer_find,
xtc_signer_hold and xtc_signer_next from shared/signer/xtc_signer.lsrk.
The joined load_signer in src/publish.rs uses xtc_signer_load and
xtc_signer_name for acquisition, public key comparison and the three
raw path suffixes. Keep key bytes out of the K loan. Slot 3 supplies
the ledger for src/backup.rs. Slot 4 supplies the floor used by both
src/trust_ledger.rs and the backup receipt. Bind backup only after
those slots exist. The key owner and ledger codecs remain prerequisites.

## App configuration

Import XtcApp, xtc_app_new, xtc_app_read, xtc_app_pin and xtc_app_stamp
from shared/app/xtc_app.lsrk and preserve the original byte loan.

### client

The enrollment path in src/trust_bridge.rs uses xtc_enroll_app in
place of the Value parse, pin lookup and migration check. Use
xtc_enroll_stamp after validation to get the complete pretty document
and final newline. Reuse the index for src/update.rs only after
separating the typed SavedRelease duplicate-field rules from Value
lookup. That row still needs the receipt and update writers.

### archive

The pin in src/lib.rs may use xtc_app_pin on the original bytes.
Its public errors include the serde_json parse cursor, and it must
accept an unrelated nonboolean migration field. Keep that contract
separate from enrollment, which rejects the field after pin validation.

## Backup receipts

### publish

Import XtcBackup, xtc_backup_new, xtc_backup_slot and xtc_backup_finish
from shared/backup/xtc_backup.lsrk. The end of Backup::run in
src/backup.rs now uses xtc_receipt_install for both private staging
requests, persistence order and sync. The caller in src/publish.rs
must retain the command result and the locked signer directory.
A failed sync never produces the completion observation. Command
execution and reading the bounded stdout stream remain host effects.

## Authenticated origin floor

### origin

Import XtcAuthenticatedFloor, xtc_authenticated_new,
xtc_authenticated_bind and xtc_authenticated_behind from
shared/authenticated/xtc_authenticated.lsrk. The signer gate for
src/trust_publish_floor.rs now binds both sequence kinds, their
u64 values and the clock before comparing signed state. Keep header
validation first. Repair can accept a stale floor but must still run
both merges and propagate equal-sequence conflicts. Authentication
of the metadata and retained snapshot remains with its current owner.

## Verified catalog

### catalog

Import XtcVerifiedCatalog from types.lsrk and xtc_verified_new,
xtc_verified_bind and xtc_verified_order from shared/verified/xtc_verified.lsrk.
The tail of list_releases_at in src/catalog.rs uses xtc_catalog_verified
to replace reverse traversal, stable sorting, page count and continuation.
Give it the head metadata and the fetch-order loan. Only the final page
controls continuation. The Rust conversion still borrows API pins and
materializes the public serde value. Page authentication stays upstream.

### archive

For src/main.rs keep the release order from xtc_verified_order on both
the text and JSON paths. Resolve the first three slots against the head,
the fourth against its authenticated digest and the fifth against the
ordered pin indices. Removing the Rust output object still needs the
API pin encoder and the CLI error writer.

## Signer trust ledger

### publish

Import XtcTrustLedger, xtc_trustledger_new, xtc_trustledger_arg
and xtc_trustledger_finish from shared/trustledger/xtc_trustledger.lsrk.
The overlay for src/trust_ledger.rs uses xtc_trust_step in both load
and commit. Keep the signed buffer paired with its checkpoint even
when a replacement was visible before sync failed. The signer in
src/publish.rs should borrow the current pair for backup and never
advance it on a failed commit. The signing operation and verification
of the signed document still use the Rust implementation.

## Complete cache marker

Import XtcComplete, xtc_complete_new, xtc_complete_bind and
xtc_complete_find from shared/complete/xtc_complete.lsrk.

### storage

In src/cache.rs, bind the four loans returned by xtc_marker_decode
before marker_decode creates its Rust BTreeMap. Keep the order loan
and resolve a name to stamp words at 10 times the returned slot minus
10. Zero means absent. Use the same binding in src/cache_windows.rs
once the Windows file reader can supply the loans. The manifest may
be absent or an empty string. Preserve the distinction.

### archive

In src/lib.rs, check_entry and settle must return the live marker
together with its backing buffers. Retain those through admission
and release them on refusal. The manifest still needs the API owner.

### client

In src/cache_update.rs retain all three loans alongside each restamp
path until xtc_client_step requests operation 4 or releases the row.
The current Rust drain takes a cache::Complete. Do not detach the
K row from its buffers while changing that signature.

## Durability before head publication

### publish

Import XtcDurable, xtc_durable_new, xtc_durable_finish and xtc_durable_take
from shared/durable/xtc_durable.lsrk. In src/ledger.rs the append path
requests stage, persist and sync through xtc_publish_durable. In
src/publish.rs Signer::settle requests each sync through the same
operation. Both return the state words. Move the result to expose
and consume it before observing a head write. A failed sync issues
no permit. Storage of the borrowed signed heads still needs the API
owner. Do not expose the state words to an untrusted caller.

## Signed head ledger

### publish

Import XtcLedger, xtc_ledger_new, xtc_ledger_visit and xtc_ledger_frame
from shared/headlog/xtc_headlog.lsrk. In src/ledger.rs use
xtc_publish_lookup in recorded and xtc_publish_frame in append. The
caller in src/publish.rs must use the last matching commit, even when
the same commit appears twice. An append changes the stored bytes
only. Keep the authenticated row array unchanged until the next load.
The ReleaseHead array is still an API loan. The ledger file and its
directory are host resources.

## Held immutable object

### publish

Import XtcHeld, xtc_held_new, xtc_held_inspect and xtc_held_read from
shared/held/xtc_held.lsrk. Preserve the tag chosen by src/origin.rs
and the u64 size across look. Pending::new in src/publish.rs uses
xtc_publish_held both before reading and on completion. Read only for
action 1. A match skips staging. A read failure and other bytes have
different replacement notices. Keep stat errors distinct from both.

## Staged immutable object

### publish

Import XtcStage from types.lsrk and xtc_staged_new, xtc_staged_slot
and xtc_staged_finish from shared/staged/xtc_staged.lsrk. Keep the
generation-checked stage from src/origin.rs until Pending::install
in src/publish.rs receives the rename request from xtc_publish_staged.
The optional notice holds the old name after the stage is consumed.
A failed rename returns its own error without emitting the notice.

## App exchange stage

### client

Import XtcAppStage, xtc_appstage_new, xtc_appstage_name,
xtc_appstage_mode and xtc_appstage_finish from
shared/appstage/xtc_appstage.lsrk. These replace naming, exclusive
creation, permissions and cleanup order in src/app_exchange.rs.
In src/trust_bridge.rs and src/update.rs keep the stage attached to
the app directory until the journal is installed. A transfer reply
disarms automatic unlink. A pending journal remains responsible for
recovery. The Rust drop guard and journal codec are still in use.

## Exchange commit guard

### client

Import XtcCommitted and xtc_committed_new, xtc_committed_disarm
and xtc_committed_drop from shared/committed/xtc_committed.lsrk.
Select body 0 for recovery in src/app_exchange.rs, enrollment in
src/trust_bridge.rs and the two no-op callbacks in src/update.rs.
Select body 1 for the cache commit in src/update.rs. Operation 13
of xtc_client_exchange disarms the guard. Drop it on every exit,
including errors. An uncertain exchange can still require a commit.
Keep the cache job alive through that decision.

## Publisher entry point

### publish

Import XtcPublishHost, xtc_host_new and xtc_host_dispatch from
shared/host/xtc_host.lsrk. In src/publish.rs the Unix main receives
the result of run and lends the selected message to the chosen stream.
In src/publish_main.rs the unsupported platform skips run and uses
the existing xtc_publish_main diagnostic. Retain that refusal code
and exit 3. The Windows entry point still needs a live CLI test.

## Immutable object installation

### publish

Import XtcObjects, xtc_objects_new, xtc_objects_add, xtc_objects_slot
and xtc_objects_finish from shared/objects/xtc_objects.lsrk. In
src/publish.rs prepare adds only archives that actually need stages.
Objects::install prepares the record before consuming any archive.
Preserve the original archive order even if several pins coincide.
Sync commits before the origin. The adapter still needs retained
VerifiedArchive bytes and a real Pending table before it can replace
the Rust Vec.

## Publish checked signing requests with generation and ticket matching

Signing, catalog and publish can import XtcKeyPair from shared/keypair.
Keep the service slot while building each signed envelope and the trust
ledger. The service still owes PKCS#8 parsing and signing as described
in NEEDS.md. The probe covers request ownership only.

## Publish trust bridge path loans and immutable replacement notices

Publish can import XtcTrustBridgeArgs and XtcPending from shared/pending.
Keep each pending row under its Objects slot. Skip the row entirely
for byte-identical input. Keep all three bridge paths through prepare.

## Publish single transfer of the immutable root stage

Origin can import XtcStagedAt from shared/staged_at for the immutable
root stage in trust_publish_origin.rs. Keep the directory through unlink
or transfer. An exposed root must survive later errors.

## Publish catalog page checks and successful signer accounting

Catalog can import shared/page and the original XtcCatalogPage from
types.lsrk. Keep the 16-signature limit before the loop. Role key
slots 1 through 8 must be stable and unique by key ID. The callback
still needs actual Ed25519 verification.

## Publish typed update results and optional release receipts

Client can import shared/update and XtcUpdate from types.lsrk.
Use the release slots in update.rs with xtc_update_receipt. Preserve a
missing signed time separately from a zero signed time. The constructors
take decoded values and do not deserialize the app.

## Publish a checked sibling stack for ordered payload traversal

Payload imports XtcDirectoryEntries from shared/entries. Use job
words 23 and 22 for the floor and top. Retain the original byte loan
while a parent or child still references a name.

## Publish exchange journal records and single use enrollment time

Client can import shared/journal and XtcIdentity from types.lsrk.
In app_exchange.rs and trust_bridge.rs keep the journal alive through
recovery. Compare resolved identities, never just table positions.
Sample the clock once during enrollment before verification.

## Publish download policy, root selection and directory read completion

Transport can import shared/download for fetch.rs and http.rs.
Keep the directory lease until the worker exits even after a timeout.
Let the existing URL and bundle checks decide admissibility. Certificate
loading, verification and networking remain separate operations.

## Publish ordered archive fetch and accept callbacks

Transport and client can import shared/transfer in release.rs and
cache_update.rs. Apply selection before starting a transfer. Retain
the hash, bytes and unpacked file table until accept takes ownership
or the job releases them after failure.

## Publish parent handling and full precision storage stamps

Storage can import shared/parent with XtcPlace and XtcStamp from
types.lsrk. Resolve each device and inode pair to one identity slot per
job. Keep the fractional times alongside the frozen seconds fields.
Native Windows directory calls are still required.

## Publish ordered file and stamp indexes with nested key scopes

Archive, storage and publish can import shared/index with XtcFile
from types.lsrk. For qualification JSON, compare decoded keys and give
each nested object a distinct live range. Reject a duplicate even if
the values agree. For archive extraction count the manifest as a file.

## Publish bounded archive cursors and bootstrap command loans

Archive can import shared/streams for lib.rs and main.rs. Configure
best compression with mtime 0 and OS 255. The cursors do not implement
compression, tar parsing or process execution. Keep all command slots
through exec or the Windows child status reply.

## Publish qualification commands, evidence and cross-host tuple identity

Publish can import shared/qualification in qualification.rs. Decode
with shared/index for duplicate rejection. Keep all platform records
in one string table through cross-host matching. Only construct the
result after independent requirement and digest checks. These rows
do not perform JSON decoding or process execution.

## Publish cache rollback ownership, install hook replies and stored trust floors

Client can import shared/transaction for cache_update.rs and
trust_state.rs. Preserve the distinction between a missing history slot
and a present empty list. Origin can use XtcInstallOp in the test hook
in trust_publish_install.rs. A failed callback must still reach the
existing forward recovery decision.
