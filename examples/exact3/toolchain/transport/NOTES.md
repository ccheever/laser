# Transport integration

The group order is unchanged. The isolated check stages the unchanged
part index, file lease and Unix path siblings from shared/. The joined
graph already stages them for archive and publish. Use one copy in the
joined build. No shared record declaration changed.

The commit parser keeps its 70-word ABI for existing consumers.
With 82 words it also returns the count and sorted table offsets.
The archive callback borrows the backing bytes until it has returned.
The public commit string remains independent because the Rust field
can be modified by the caller. Direct serde construction retains its
separate unchecked semantics.

The worker ABI now uses the five PLAN.md arguments. Do not feed the old
five-word private job to the public function. The shared lease names a
receiver slot for one job. It is distinct from the OS handle cloned
into the thread, which Rust drops when the worker finishes. A deadline
does not cancel a kernel operation already in progress.

## For the lead

Extend the independent binding contract with xtc_place_chain,
xtc_cache_pack and xtc_cache_payload as requested by storage/NOTES.md.
The joined adapter here adds those three required calls for the
current graph. No previous entry was removed.

The aggregate at 31a620780c also omits storage/imports.lsrk. Include
its three import lines and stage shared/{parent,complete,index}/xtc_*.lsrk
as in storage/oracle/graph.py. Without them the joined verify reports
unknown XtcStampNanos, XtcComplete and twelve operations. The group
uses the published modules and storage import lines in scratch only.

Regenerate the native bindings before linking. In this audit pass,
xtc_http_error gained the boolean queried after linux. When it returns
22, read the two keys in reason and remedy, then call again with
queried set. The driver and replay use this protocol. No other group
calls this entry. The Rust adapter still supplies the actual OS values.

The export set is unchanged.
xtc_pem_certificates takes an extra editable XtcSpan slice declared in
types.lsrk. xtc_release_archives_step takes two more byte slices for
the expected and observed part names. xtc_transport_route takes a
seven-byte label destination and a twelve-word job. xtc_transport_ca
takes a 26-byte key destination. The production driver and Wasm replay
both use these signatures. Other groups do not call these four exports.


Keep the existing shared types. When staging the transport-only graph
in oracle/source.py, copy shared/parts/xtc_parts.lsrk, shared/lease.lsrk
and shared/paths/paths.lsrk next to xtc.lsrk. The group check already
does this. The aggregate graph has all three. Refresh all rows listed in transport/oracle/sweep-pins.tsv in the
lead's oracle/sweep-pins.tsv. The group mutation results are in
transport/oracle/mutation-sweep.tsv.
Remove the duplicate transport/head.lsrk:28 explanation from the
parent mutation-survivors.tsv when merging. The group now records
the explanation next to the head sample as requested by the audit.

The group runs the joined Cargo audit as its final check. A failed
dependent keeps the group below rung 3. Inspect the individual entries
under rungs in evidence.json for the successful differential and the
failing test output. The lead's existing exact-static-web attempt and
stock CLI control remain in the parent research notes.

After the aa4e82d684 merge, shared/download and shared/transfer are
available as separate probes. In the transport branch of oracle/source.py
stage shared/download/xtc_download.lsrk and shared/transfer/xtc_transfer.lsrk
under their basenames, and add both basenames to the import allowlist.
Currently assemble rejects these modules before invoking the compiler.
The group check stages both original siblings on the assembler search
path in scratch. Remove oracle/assembly.py once source.py handles all
five sibling paths. The lead's aggregate invocation needs this change
before it can read the new imports.

For http.rs the CA job needs eight words and four reply words, with
the generation echoed last. The TLS roots job needs seven words.
XtcTlsConfig stores the root slot and provider. Certificate validation,
wire framing and network connections need implementations beyond this
record. XtcDeadline is shared through the monotonic clock adapter.

For release.rs the temporary job takes eight words and the generation
is the fourth reply word. The archive job takes fourteen words and
requests the pin at op 7 before each selected fetch. Store hashes in
immutable rank order for the duration of the job. The archive table
needs a separately specified representation for unvalidated records
admitted by public serde construction. A checked XtcArchive cannot
represent an arbitrary digest length or an out-of-range size. The
transfer can still refer to the caller's unchecked slot. Neither the
transfer nor XtcVerifiedArchive supplies the actual unpacked file owner
or an implementation of a client-provided callback.

For fetch.rs the deadline job now needs 25 words including the read
ticket and state. An eight-word binding retains each directory, worker
clone and download. Each clone releases its own file reference before
retiring its own lease even if the receiver timed out. The shared policy
record has two fields. Download points to the one policy and clock for
the loan. Input 4 on xtc_transport_step operates on a binding. Input 5
copies raw path bytes. These are synchronous group operations.

The shared directory read row settles the ticket. It cannot store a
caller-supplied Send closure. The host still needs thread, channel, clock
and kernel operations, Rust Arc and URL backing, and the public Instant
representation used by callers and unmodified tests.

The stock toolchain suite requires a Git index for pack_test.py:616.
The lead's adapter now indexes both scratch workspaces and gives
stock a fresh Cargo target to avoid a stale CARGO_MANIFEST_DIR in
the archive test. The group uses that driver directly.

The original Unix crate suite hit 29 of 32 transport host entries.
xtc_release_decode, xtc_release_read_reason and xtc_roots_text remain
unreached. Keep them in the contract. The separate controls caught
skips, changed answers and separately linked stock returns for all 32. Set the expected
transport seed count to 210 when rechecking this group. Rebuild shared
receipts on the same host as the group check. The copies tracked here
in the parent directory record a different macOS version.
