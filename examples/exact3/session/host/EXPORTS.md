# Session host K exports

Copy the listed files from shared/ unchanged into a single directory.
Import each record directly from its defining module, including the
nested record types in function signatures. Run python3 -B shared/check.py
with LASER, LASER_LEAN_CHECK, K_PIN and CARGO_TARGET_DIR set to exercise
the interfaces from a separate K consumer. The checker verifies that
host_codec.lsrk is the K dependency closure of the existing host codecs.
It needs no Rust tree.

## Development and selection

Vendor host_codec.lsrk, host_development.lsrk and host_identity.lsrk.
The module declarations fix the field order. The request covers
session/src/authored.rs, edit.rs and provenance.rs.

| Rust type | K record | File | Operations |
|---|---|---|---|
| Place | HostPlace | host_development.lsrk | host_same_place compares file and half-open byte range |
| SourcePosition | HostSourcePosition | host_development.lsrk | host_position_resolve preserves explicit columns, otherwise reads the first nonblank byte column |
| Located | HostLocated | host_development.lsrk | host_mounted_at, host_located_site, host_located_node |
| Selected | HostSelected | host_development.lsrk | host_select, then host_selected_valid from host_identity.lsrk |
| SourceIdentity | HostSourceIdentity | host_identity.lsrk | host_file_revision, host_source_identity, host_expansion_add, host_enclosing |
| Identity | HostIdentity | host_identity.lsrk | host_identity_bind, host_identity_resolve into HostResolution |

Use nonzero content tickets for file names, revisions, literals, kinds,
slices and ordered key vectors. Preserve the interner across captures.
Zero means absent. An empty key vector has its own nonzero ticket.
Use u64 zero for no component use, otherwise the original u32 ID plus
one, including use ID zero. Node and site numbers are unmodified.
Arena tickets are one-based. Byte offsets and chain starts are zero-based.

1. Give each immutable HostDevelopment publication a distinct nonzero
   capture, graph revision, optional plan digest ticket and presentation.
   Set complete only if all contract literal scans succeeded. Fill a
   fresh site arena in ascending site order with host_declare. Fill a
   fresh scene arena in tree order with host_mount. A declaration ticket
   points into that site arena. A parent ticket points into the earlier
   scene prefix or is zero. Retain the engine's full Mounted payload by
   scene row. K borrows the fields needed for lookup and revalidation.
2. Resolve the column using the same file text. host_mounted_at appends
   the narrowest match and counts. Filter the original sites and scene
   with the two predicates to enumerate the ties and nodes in order.
   The first tied site supplies the public position and range. Zero
   means no match, -1 inconsistent capture or ticket, -2 short storage.
3. Append HostAuthored rows for each file including builtins (tag 0,
   key = revision), literal test IDs including unmounted declarations
   (1, key = id, kind = tag spelling), and parsed nonempty use ranges
   (2, key = exact text). host_source_identity records a slice only for
   a unique use of that spelling in the file. Append the outer callers
   in the source map's order to the sources arena. Add a HostExpansion
   for each use with host_expansion_add. known distinguishes an empty
   chain from a missing proof. host_enclosing returns its ticket or zero.
   Keep facts, calls and sources append-only across captures.
4. host_select chooses the sole top-level match of place, keys and
   instance. Supply an empty ancestry arena per invocation. It returns
   a selected ticket, zero for absence, -1 for malformed input, -2 for
   capacity, -3 for ambiguity or -4 for a missing node number.
5. Bind that result with host_identity_bind. On a new capture pass the
   held identity to host_identity_resolve. It rechecks the caller first,
   then the declaration. Only an unchanged graph and plan allow direct
   reuse of the same use ID at the same extent. Otherwise a single use
   and matching enclosing chain must be proved. A declaration can move
   only via a unique literal of unchanged kind. Use the resulting place
   and instance with the held keys in host_select. host_selected_valid
   checks the result against that capture. Bind and resolve return a
   ticket or -1 for a foreign selection or missing keys, -2 for a stale
   declaration, -3 for a stale caller, -4 for a short result arena.

The parser, development map and engine snapshot remain caller inputs.
No wire encoder or user-supplied success flag decides a selection.

## Host edits and compilation

Vendor shared/host_edits.lsrk. It is standalone. Retain one append-only
HostRecord arena per host and a HostCompiledStyle arena per compiler
owner. Locations in these arenas are one-based. Use the same nonzero
canonical path and text tickets as Session's compile_request module.

| Rust type | K operation |
|---|---|
| StyleChange | host_set takes a literal ticket including empty text. host_remove carries no text. |
| Record | host_style_record, host_token_record and host_read_style build tags 21, 20 and 22 respectively. host_edit_store validates the variant and returns its request ticket or zero. host_latest_edit finds the last proposed edit for a target. |
| CompiledStyle | host_compile_style records a pending mapped compilation. host_compile_reply settles it. host_checked_plan borrows a checked plan. host_style_claim tests for supersession. host_take_plan transfers the plan once. |

Record covers the style and token subset used by edit.rs and
paint_requests.rs. Name means property for style and token name for
token. Test ID zero represents selection in a session proposal. A token
step requires bounds. A missing range differs from a range without a step.
Use host_verb from host_codec.lsrk for the original record verb.

Pass an immutable nonzero capture, original entry, edited path, optional
design, preimage and replacement handles, half-open splice, preimage
length and expected plan type to host_compile_style. Zero means invalid
request or capacity. Send that job to the mapped compiler using Session's
ses_compile_mapped. Return the ticket, capture, request, path and type
with exactly one nonzero result, plan or first diagnostic. State 0 is
pending, 1 checked, 2 refused and 3 handed off. Stale and repeated
completions leave the job unchanged. Check host_style_claim at publication
against the current capture. Read the authoritative row from the arena
again after taking the plan. The compiler owns plan storage, the concrete
type registry and literal validation. Only the ticket changes hands.

## Registry, claim, stage and source permissions

Vendor shared/host_effects.lsrk and shared/host_codec.lsrk together.
The first module owns the typed requests. The second publishes the
existing K codecs and decisions, including the host's vendored base
dependencies. Run python3 -B oracle/export_codec.py to verify the frozen
copy against the host implementation. The explicit --write mode
regenerates it from K.

| Rust type | K form and operations |
|---|---|
| lease::Holder | HostHolder holds session, app, raw pid and process identity. host_process checks the host's process lookup and trims its response. |
| lease::Registry | HostRegistry from host_registry_at. host_lease_begin, host_lease_ack and host_lease_compare drive the lock and file requests. |
| lease::Claim | HostClaim from host_claim_new. Read active, reclaimed, released, taken, expires and token after acknowledgement. |
| stage::Stage | HostStage in HostStageOp. host_stage_begin, host_stage_ack and host_stage_elapsed handle named stage snapshots. |
| Source staging | HostEditStage, host_edit_begin, host_edit_ack and host_edit_release carry permission and claim tickets across the write. |

Registry root, resource and holder strings use nonzero tickets. A claim
belongs to one registry. Serialize operations per registry. Start with
release=false to claim or true to release. Use the returned registry
serial and request on every acknowledgement. A false result rejects
the completion. Request zero finishes, 90 retains the OS or codec error,
91 reports a key collision and 92 requests host_contention. Keep the
same lock until a terminal request. A failed release remains retryable.
A second successful release is a no-op.

| Request | Caller operation |
|---:|---|
| 1–3 | Create the registry directory, open lock for read and write with create and no truncation, then lock it. |
| 4 | Test the file keyed by host_lease_key. Supply code 1 if present, 0 if absent. |
| 5–6 | Read and decode with host_load. Use host_repair for the wrapper on failure. Check liveness with host_process and host_alive on claim. |
| 7 | Call host_lease_compare with decoded and requested resource bytes on claim, decoded and held token bytes on release. Pass expiry and liveness from that read. |
| 8 | Return the nonzero new token ticket and clock. K saturates the expiry. |
| 9–10 | Encode with host_store, write the temporary file and rename. Only successful rename publishes an active claim. |
| 11 | Unlink only the matching ownership token. Acknowledge success before discarding the claim. |

Listing uses host_registry op 2, host_lease_entry and host_lease_order.
For open-handle stages choose op 0 write, 1 read, 2 remove or 3 advance.
Use a fresh serial. Requests 1–6 ask for existence, parent creation,
temporary write, rename, read and best-effort removal. Request 8 samples
the clock. Use host_stage_path, host_stage_json, host_stage_read and
host_stage_issue. Pass the decoded name ticket and time at 5. Request
7 returns the retained failure. Elapsed time saturates at zero.

For edit_stage.rs the edit operation starts with a regular-file metadata
read. Pass its retained permissions ticket at 1. Probe write access at
2, canonicalize at 3 and acquire the edit resource claim at 4. Remove a
leftover temporary file at 5 (absence succeeds), create exclusively at
6, apply the saved permissions at 7, write at 8 and sync at 9. Verify
the preimage at 10. At 11 decide whether to commit, then recheck at
12 and rename at 13. On cancellation or failure after creation remove
the temporary file at 14. At 15 release the retained claim and pass
its ticket, row and release error to host_edit_release. An unconfirmed
release keeps the ticket. The initial error and moved status survive
cleanup. Zero completes. Supply nonzero error handles for failed OS,
preimage or codec operations. The caller performs all OS effects.
