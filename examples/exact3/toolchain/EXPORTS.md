# Stable K interfaces

Copy the listed sibling modules unchanged. The defining file owns each
record layout. Import a record directly from that file in every module
that names it. A replacement layout will have a new name.

## shared/lease.lsrk

`XtcFileLease` is a Copy row with `slot`, `generation` and `role`, in that
order, all u32. It identifies one initialized backing slot. Role zero
means free. A caller assigns nonzero roles within its own job. The row
does not contain an OS file descriptor.

| Operation | Caller contract and result |
|---|---|
| `xtc_lease_new(slot)` | A nonzero slot yields an empty row at generation zero. |
| `xtc_lease_acquire(edit lease, role)` | The slot and role must be nonzero. Returns the next generation, or zero without an edit if busy or exhausted. |
| `xtc_lease_find(lease, slot, generation, role)` | Requires a nonzero row slot and role argument. Checks all three values and rejects generation zero. |
| `xtc_lease_release(edit lease, slot, generation, role)` | Same requirements. Only a live match clears the role. The generation survives release. |

Retain the row with the operation. Use one generation per acquisition
and preserve the last generation when the slot is free. A completion
must also match the operation's outstanding ticket. On exhaustion
retire the slot. A descriptor remains in host storage while K decides
whether to read, close, transfer or discard it.

The publication example is in [stage.lsrk](publish/stage.lsrk).
Run `./shared/check.sh` for native, sanitizer, Pilot and Wasm checks.
The probe and its ABI entries are test code.

## shared/paths/paths.lsrk

`XtcPathBuffer` stores one u32 field, `used`. Keep it with its initialized
byte loan. This is the Unix byte representation. It does not normalize,
validate or authorize a path.

| Operation | Caller contract and result |
|---|---|
| `xtc_path_new()` | Start with no used bytes. |
| `xtc_path_equal(path, bytes, value)` | Compare the entire used prefix with value, byte for byte. |
| `xtc_path_append(edit path, edit bytes, part)` | Append raw bytes without a separator. |
| `xtc_path_push(edit path, edit bytes, part)` | Push a Unix path. Absolute parts replace the old value. A relative empty part can add a slash. |

The last three calls require `path.used <= bytes.len`. Both edits return
the required u64 length. A value larger than the loan leaves the row and
bytes unchanged. Retain the original prefix on growth and retry.
Run `./shared/paths/check.sh` to exercise the K interface on both targets.

## shared/checkpoint/xtc_checkpoint.lsrk

Use the existing `XtcCheckpoint` declaration from the crate's
`types.lsrk` directly. The shared module adds these operations.

| Operation | Caller contract and result |
|---|---|
| `xtc_checkpoint_new()` | Return zero counters and no timestamp hash. |
| `xtc_checkpoint_bind(edit row, domain, channel, values, hashes)` | Require four u64 values and 64 or 96 digest bytes. Replace the identifiers, counters and offsets, clearing a previously present timestamp on a two-digest bind. |
| `xtc_checkpoint_sequence(row, index)` | Indices 0 through 3 select root version, targets sequence, timestamp floor and time floor. |
| `xtc_checkpoint_digest(row, index)` | Indices 0 through 2 select the root, targets and timestamp byte offsets. An absent timestamp yields 0xffffffff. |

The caller retains the byte loan and the domain and channel name table.
Keep the row with those loans. Check for the absence sentinel before a
slice access. Run `./shared/checkpoint/check.sh` for both targets.

## shared/prepared/xtc_prepared.lsrk

Import the existing `XtcPrepared` from `types.lsrk`. This interface
manages the lease fields during staging and disposal. The caller keeps
the backing files and byte blocks for the lifetime of the job.

| Operation | Caller contract and result |
|---|---|
| `xtc_prepared_open(flags, held)` | Require flags below 8 and a held mask below 16. Flags encode an already open directory, an existing root and a supplied timestamp. The held mask is authoritative for live slots. Other metadata starts at zero. |
| `xtc_prepared_held(row)` | Return the directory, root, targets and timestamp ownership bits in that order, starting at bit zero. |
| `xtc_prepared_take(edit row, op)` | Require op 2 through 5 for the directory, root, targets or timestamp. Return the new mask. Return 255 without changing the row on an unavailable or duplicate acquisition. |
| `xtc_prepared_discard(edit row)` | Remove the next stage held under a directory. Return 1 for root, 2 for targets, 3 for timestamp or 0 for no work. |

Keep observer state outside the four bits. Do not initialize a new row
over retained metadata. Run `./shared/prepared/check.sh` for the native
and Wasm checks.

## shared/commit/xtc_commit.lsrk

Import XtcCommit from types.lsrk. Its fields index the decoded u64
table produced by xtc_release_parse_record. Preserve both that table
and the corresponding unquoted byte loan. Offsets are word indices.
An absent optional field or component has index 0xffffffff.

| Operation | Caller contract and result |
|---|---|
| `xtc_commit_new()` | Create an unbound view with both optional strings absent. |
| `xtc_commit_span(words, at, used)` | Require two words at the index. Check that the span fits within the used bytes without adding two untrusted lengths. |
| `xtc_commit_bind(edit row, words, capacity)` | Require at least 70 words. Check the flags, used length and every span before replacing the view. A failed bind preserves the old row. |
| `xtc_commit_part(row, words, id)` | Require the bound core and parts indices, at least 70 words and an ID below 12. Return the five-word slot index, or absence. ID zero is the mandatory core. |

A string occupies start and length words. Each archive occupies a name
span, hash span and byte count. Decode and validate the final occurrence
of each part before lending the view. The bind operation checks storage
bounds only. Run `./shared/commit/check.sh` for both targets.

## shared/sync/xtc_sync.lsrk

XtcSync holds the site, pending operation, u64 ticket, observer flag and
failed operation. The caller retains the directory and object name.
Use `xtc_sync_open(site, ticket, observed)` for a site below 5.
Pass the returned pending operation to the host, then call
`xtc_sync_complete(edit row, op, ticket, ok)`. Completion requires the
original valid site. A duplicate, mismatched operation or stale ticket
returns 255 without consuming the request. Failure records the operation
and returns zero. The host cannot choose the success continuation.

| Site | Directory and name | Request | On observed success | On ordinary success |
|---|---|---:|---:|---:|
| 0 or 1 | Trust directory and renamed targets or timestamp | 4 | 5 | 0 |
| 2 | Origin directory and trust subdirectory | 6 | 7 | 8 |
| 3 | Trust directory and checkpoint witness | 13 | 14 | 0 |
| 4 | Trust directory and immutable root | 15 | 16 | 0 |

Zero ends the step and 8 starts stale cleanup. Other success results
are observer requests. Witness and root routes are available for use
when the corresponding installation drivers move to K. Exercise all
routes with `./shared/sync/check.sh`.

## shared/deadline/xtc_deadline.lsrk

XtcDeadline holds u64 seconds, normalized u32 nanoseconds and a flag
for an instant before the clock origin. Use the same monotonic origin
for both instants. The current sample must be at or after that origin.

| Operation | Caller contract and result |
|---|---|
| `xtc_deadline_new(seconds, nanos, before)` | Construct a cutoff. Nanoseconds must be below one billion. |
| `xtc_deadline_set(edit end, seconds, nanos, before)` | Replace the cutoff under the same normalization rule. |
| `xtc_deadline_remaining(end, now, sub, edit left)` | Require normalized fractions and two result words. Return seconds and nanoseconds. Equality succeeds with zero time left. Expiration returns false and preserves both words. |

Run `./shared/deadline/check.sh` for native and Wasm.

## shared/origin/xtc_origin.lsrk

Import XtcOrigin from types.lsrk. The caller lends a directory or URL
slot and a deadline slot for the duration of the request. IDs are local
to the job. The low two policy bits mean loopback and development CA
permission. Neither bit grants access on its own.

| Operation | Caller contract and result |
|---|---|
| `xtc_origin_new()` | Create an idle origin. |
| `xtc_origin_bind(edit row, remote, location, deadline, policy)` | Require a nonzero location and a policy below 4. Reject rebinding or a zero deadline ID without edits. |
| `xtc_origin_route_op(row, object)` | Object 0 selects the head, 3 and 4 optional metadata, 5 a record and 6 a blob. Return the local request 1 through 4 or remote request 5 or 6. Unknown or idle inputs return 255. |
| `xtc_origin_release(edit row, location, deadline)` | Require a positive location. Reset only the matching binding. |

Run `./shared/origin/check.sh` for native and Wasm.

## shared/archive/xtc_archive.lsrk

Import XtcArchive from types.lsrk. A pin holds the byte offset of a
64-byte textual SHA-256 digest and a u64 size. Data and file IDs
are zero until an unpacked archive is attached.

| Operation | Caller contract and result |
|---|---|
| `xtc_archive_new()` | Create an empty pin. |
| `xtc_archive_bind(edit row, bytes, offset, width, length)` | Reject an attached pin, a hash span outside the bytes, a width other than 64 or a size outside 1 through 536,870,912 bytes. A refusal leaves the row intact. |
| `xtc_archive_matches(row, bytes, hash, length)` | Check the declared size and all digest bytes against the borrowed block. |
| `xtc_archive_attach(edit row, data, files)` | Require positive IDs. Attach once to a bound pin. |
| `xtc_archive_release(edit row, data, files)` | Require positive IDs. Clear only a matching pair and preserve the pin. |

The decoder checks the lowercase hex alphabet. Pin comparison alone
does not authenticate the record. Run `./shared/archive/check.sh` for
both targets.

## shared/parts/xtc_parts.lsrk

XtcPartIndex holds a count and a presence mask. Keep it together
with a twelve-word u32 loan. Keys are the eleven non-core component
ordinals returned by the API. Convert validated names with
xtc_component_id. Use positive row IDs for values. Zero means absent.

| Operation | Caller contract and result |
|---|---|
| `xtc_part_index(edit slots)` | Clear the twelve words and return an empty index. |
| `xtc_part_find(row, slots, component)` | Return the value for a key in 1 through 11, or zero. |
| `xtc_part_put(edit row, edit slots, component, value)` | Insert or replace a positive ID and return the previous one. Replacement preserves the count. |
| `xtc_part_remove(edit row, edit slots, component)` | Remove the key and return its former ID. Removing a missing key does nothing. |

Do not reorder the borrowed table while IDs remain live. The index
does not determine lexicographic serialization order. Run
`./shared/parts/check.sh` for both targets.

## shared/floor/xtc_floor.lsrk

Import XtcOriginFloor from types.lsrk. Use `xtc_floor_new()` to
initialize an empty result and `xtc_floor_recover(edit row, head,
now, prior, time_floor, present, live)` after authenticating the
inputs. A missing sequence contributes no increment. A live sequence
of zero advances to one. On overflow the call returns false without
changing the previous row. `xtc_floor_read(row, edit state)` requires
three words and writes the next timestamp sequence, prior floor and
effective time in that order. Run `./shared/floor/check.sh`.

## shared/chain/xtc_chain.lsrk

XtcRootChain borrows the trust owner's active and predecessor metadata
slots and a contiguous, authenticated digest list. It records the count
and whether the active root already exists. Initialize with
`xtc_chain_new()`. Use `xtc_chain_bind(edit row, active, previous,
exists, digests)` with a positive active ID. Each version contributes
32 bytes. A single root has no predecessor. Larger chains require a
distinct, nonzero predecessor. Bad input preserves the previous binding.

`xtc_chain_digest(row, digests, version, edit dst)` requires a 32-byte
output. It checks the whole u64 version and the borrowed list size
before copying. Invalid versions leave the output unchanged. The
caller must authenticate the input chain. Run `./shared/chain/check.sh`.

## shared/signatures/xtc_signatures.lsrk

XtcSignatureIndex holds a count. Keep it with the sorted u32 ID loan
and the concatenated 64-byte public key identifiers. The index neither
contains private keys nor performs cryptography.

| Operation | Caller contract and result |
|---|---|
| `xtc_signatures_new()` | Create an empty index. |
| `xtc_signature_find(row, order, keys, key)` | Require space for the current count and an identifier of 64 bytes. Return a one-based row or zero for absence. |
| `xtc_signature_put(edit row, edit order, keys, id, replace)` | Require space for the current count and a positive source ID. Return the previous row or zero for a fresh insert. On duplicates keep the first row unless replacement was requested. |

0xffffffff means a bad input or insufficient capacity. Only mutate
the sorted loan through the index. Run `./shared/signatures/check.sh`.

## shared/pages/xtc_pages.lsrk

Import XtcPreparedCatalog from types.lsrk. XtcPageInstall holds
the page count, zero-based cursor and pending operation. Retain the
borrowed head and ordered history unchanged for the whole job.

| Operation | Caller contract and result |
|---|---|
| `xtc_pages_new()` | Return an unbound catalog. |
| `xtc_pages_bind(edit row, count)` | Require two unbound slots. Bind head slot 1, history slot 2 if nonempty, and return the first request. |
| `xtc_pages_find(row, job)` | Require cursor at most count. Return the requested data slot or zero for no data. |
| `xtc_pages_finish(edit job, op, index, ok)` | Require cursor at most count. Return 255 for a stale completion. Failure stops the job. |
| `xtc_pages_name(hash, edit dst)` | Return the u64 byte length including .txt. Short loans stay unchanged. |

Requests 1 and 2 open the catalog directory and install a single
immutable page. Requests 3 and 4 open trust and atomically replace
its head. Codes 5 and 6 are terminal success and failure. Preserve
the first host error. Run `./shared/pages/check.sh`.

## shared/reader/xtc_reader.lsrk

XtcRecordReader holds the selected source for one catalog callback.
`xtc_reader_new()` returns the empty reader. Call
`xtc_reader_bind(edit row, want, current)` only on an empty reader
with a 64-byte current digest. The operation compares the entire
requested digest, including its length. `xtc_reader_take(edit row)`
consumes tag 1 for the pending bytes or 2 for the stored read.
An empty reader returns 0. Other tags violate the contract. Do not
retry a failed read with a different source. Run `./shared/reader/check.sh`.

## shared/places/xtc_places.lsrk

XtcPlaces holds the published row count and byte count. Retain the
raw path bytes, exclusive u32 ends and u64 identity triples together.
Import XtcPlace from types.lsrk. A published path has no ancestor walk
or held file. Its table slot is one-based.

| Operation | Caller contract and result |
|---|---|
| `xtc_places_new()` | Create an empty table. |
| `xtc_places_add(edit row, edit bytes, edit ends, edit seen, path, present, dev, ino)` | Require the current bytes and row ends to fit their loans. Append one path and a presence bit, device and inode. A missing identity has three zero words. Short capacity leaves every loan intact. |
| `xtc_places_find(row, ends, seen, index, edit span)` | Require space for the published ends and two output words. Check the entire u64 ordinal before narrowing. Return a zero path on failure. Otherwise write start and exclusive end. The identity slot is zero for a missing directory. |

Use only the K append operation to extend the loans. Run
`./shared/places/check.sh` for native and Wasm checks.

## shared/signer/xtc_signer.lsrk

Use XtcSigner from types.lsrk. The record stores only opaque slots
for the directory, signing key, ledger, trust ledger and backup in
that order. The signing owner retains the private key throughout.

| Operation | Caller contract and result |
|---|---|
| `xtc_signer_new()` | Create an empty signer. |
| `xtc_signer_find(row, kind)` | Kinds 1 through 5 return a slot or zero for absence. |
| `xtc_signer_hold(edit row, kind, slot)` | Require a positive slot and kind 1 through 5. Require the previous resource before binding a new one. Never overwrite a live slot. |
| `xtc_signer_next(edit row, op, ok, public, pin)` | Start at zero and return each outstanding completion in order. Only requests 1 through 8 can complete. The public key and pin must agree on all 32 bytes before either ledger is requested. |

Result 9 publishes the signer. Code 10 forwards a host error. Codes
11 through 13 refuse an unnamed file, invalid key or wrong public key.
On failure release the host slots. Run `./shared/signer/check.sh`.

## shared/app/xtc_app.lsrk

XtcApp retains source length, the closing brace and quoted pin
offsets, and the migration bit. Keep its original bytes immutable.
The module imports pull and json from the unmodified base snapshot.

| Operation | Caller contract and result |
|---|---|
| `xtc_app_new()` | Create an empty index. |
| `xtc_app_read(edit row, s)` | Read all bytes, keeping the last decoded occurrence of each key. Zero publishes a valid row. Codes 1, 2 and 3 mean malformed JSON, bad pin and nonboolean migration respectively. Keep the previous row on refusal. |
| `xtc_app_pin(row, s, edit hash)` | Supply exactly 64 bytes of output. Copy the validated lowercase hex digest. |
| `xtc_app_stamp(row, s, edit raw, edit tape, edit dst)` | Provide the same source and valid closing offset. Allow source length plus 32 scratch bytes and as many tape words. Return the pretty length including newline, −1 for short storage or −2 for invalid input. Discard provisional output on failure. |

Run `./shared/app/check.sh` on the native and Wasm targets.

## shared/backup/xtc_backup.lsrk

XtcBackup keeps ledger and optional trust receipt slots, the pending
operation and the first failure. Start `xtc_backup_new(trusted)`
only after the command has succeeded and any required trust acknowledgement
has been checked. `xtc_backup_slot(row)` returns the receipt to lend
or zero. `xtc_backup_finish(edit row, op, ok)` consumes its reply.
Both operations require a pending code between 1 and 8. Mismatched
or repeated terminal replies return 255. Run `./shared/backup/check.sh`.

| Codes | Meaning |
|---|---|
| 1 and 2 | Stage and persist the ledger receipt. |
| 3 and 4 | Stage and persist the optional trust receipt. |
| 5 and 6 | Sync the home directory, then observe completion. |
| 7 and 8 | Success or failure. A later failure leaves earlier writes visible. |

## shared/authenticated/xtc_authenticated.lsrk

XtcAuthenticatedFloor stores authenticated sequence kinds and values,
the monotonic clock, migration bit and optional snapshot slot.
`xtc_authenticated_new()` creates an empty floor.
`xtc_authenticated_bind(edit row, migrated, live, snapshot)`
takes exactly five u64 words. The target kind is absent or hashed.
A timestamp may also have a sequence alone. Invalid kinds leave the
old binding unchanged.

`xtc_authenticated_behind(row, mode, version, pin, target_hash, stamp_hash, targets, stamp)`
requires a mode from 0 through 2, four signer counters, three 32-byte
hashes and an optional 32-byte timestamp pin. Only mode 1 rejects
a stale floor. Header checks and both ordered merge checks remain the
caller's responsibility. Run `./shared/authenticated/check.sh`.

## shared/verified/xtc_verified.lsrk

Use the frozen XtcVerifiedCatalog from types.lsrk.
`xtc_verified_new()` returns an empty result.
`xtc_verified_bind(edit row, root, head, issued, expires, older)`
borrows one link flag per fetched page, newest first, from 1 to 1,024
pages. Invalid flags leave the result untouched. Slots 1 through 5
refer to the domain, channel, target, head digest and release order.

`xtc_verified_order(row, ends, seq, edit order, edit tmp)` takes
cumulative page ends and a flat sequence loan in fetch order. Supply
two disjoint u32 buffers of the same length as seq. A valid page has
1 to 64 rows. The output indexes the original pins in descending
sequence order. Ties preserve oldest page first and original order
within a page. Run `./shared/verified/check.sh`.

## shared/trustledger/xtc_trustledger.lsrk

`xtc_trustledger_new(commit, present)` creates an XtcTrustLedger for
an optional load or a commit with or without a prior pair. Slots 1
and 2 retain the loaded floor and raw bytes. Slots 3 and 4 become
current together after a successful directory sync.

`xtc_trustledger_arg(row)` supplies the read bound or stage mode.
`xtc_trustledger_finish(edit row, op, reply)` consumes the outstanding
operation only. Both calls require a pending code from 1 through 11.
Reply 1 succeeds, 2 means an absent file on read and 3 fails. A
protocol error returns 255 without modifying the row. Operations
1 through 8 read, verify, compare, sign, locate the parent, stage,
persist and sync. Results 9, 10 and 11 mean success, invalid ledger
and commit failure. Run `./shared/trustledger/check.sh`.

## shared/complete/xtc_complete.lsrk

`xtc_complete_new()` returns an empty XtcComplete.
`xtc_complete_bind(edit row, meta, buf, stamps, order)` takes the
eight metadata words, unquoted bytes, ten-word stamp rows and sorted
index from xtc_marker_decode. It checks all referenced spans and strict
key ordering before replacing the old binding. Keep all three buffers
alive and immutable. `xtc_complete_find(row, buf, stamps, order, name)`
returns a one-based stamp slot or zero. The index must contain at
least row.count entries and buf must contain row.used bytes. Run
`./shared/complete/check.sh` including the unchanged base text module.

## shared/durable/xtc_durable.lsrk

`xtc_durable_new(append)` returns an XtcDurable for one of two paths.
Settle syncs the file, records directory and home in order. Append
stages a private file, persists it and syncs home. Feed the outstanding
code and success flag to `xtc_durable_finish(edit row, op, ok)`.
`xtc_durable_take(edit row)` consumes a completed permit once. Both
functions require pending in 1 through 9. Operations 1 to 3 settle,
4 to 6 append, 7 is ready, 8 failed and 9 consumed. Keep the row private
to the locked signer. Run `./shared/durable/check.sh`.

## shared/headlog/xtc_headlog.lsrk

`xtc_ledger_new(count)` starts an XtcLedger at the newest authenticated
ReleaseHead. Keep the API array unchanged. While request is nonzero
lend that one-based slot's commit to
`xtc_ledger_visit(edit row, slot, commit, key)`. Phase 0 is exhausted,
1 is searching and 2 is found. A wrong slot is refused without advancing.
The result is the latest matching one-based slot or zero.
`xtc_ledger_frame(head, edit tail)` returns the required byte count
including the newline, leaving a short loan untouched.
Run `./shared/headlog/check.sh`.

## shared/held/xtc_held.lsrk

`xtc_held_new(kind, size)` converts the inspection result to XtcHeld.
Kinds 4, 5 and 6 mean missing, regular file and other object.
`xtc_held_inspect(edit row, expected)` compares the full u64 sizes.
For action 1 only, call `xtc_held_read(edit row, ok, data, expected)`
with both byte loans. The remaining actions are keep (2), stage a
new name (3), replace other bytes (4) and replace another object (5).
All operations require the same three valid kinds. An unexpected
completion returns 255. Run `./shared/held/check.sh`.

## shared/staged/xtc_staged.lsrk

`xtc_staged_new()` binds one immutable publication to XtcStage from
types.lsrk. Parent, name and stage use slots 1, 2 and 3.
`xtc_staged_slot(row)` identifies the current loan.
`xtc_staged_finish(edit row, op, seen, ok)` advances operations 1
through 3 for observation, rename and an optional notice. States 4
and 5 are success and failure. Both functions require a state from
1 through 5. The rename consumes the stage even on failure.
Run `./shared/staged/check.sh`.

## shared/appstage/xtc_appstage.lsrk

`xtc_appstage_new(mode)` creates an XtcAppStage.
`xtc_appstage_name(id, edit dst)` accepts exactly 16 random bytes and
emits 45 bytes including the .trust-stage- prefix. A short destination
returns zero unchanged. `xtc_appstage_mode(row)` supplies the initial
private mode and the requested final mode.
`xtc_appstage_finish(edit row, op, ok)` requires the outstanding operation.
Pending runs from 1 to 9 for random, open, write, chmod, sync, transfer,
unlink, released and failed. At transfer a false reply means discard.
Unlink preserves the original failure. Run `./shared/appstage/check.sh`.

## shared/committed/xtc_committed.lsrk

XtcCommitted stores an armed bit, a callback tag and a positive
cache slot. `xtc_committed_new(body, slot)` selects no action (0)
or cache commit (1). `xtc_committed_disarm(edit row)` cancels it.
`xtc_committed_drop(edit row)` returns the cache slot to commit or
zero. A second drop returns zero. Both the tag and armed bit are
bounded by one. Run `./shared/committed/check.sh`.

## shared/host/xtc_host.lsrk

XtcPublishHost retains the platform, output stream and exit status.
`xtc_host_new(platform)` accepts 1 for Unix and 0 for unsupported.
`xtc_host_dispatch(edit row, success)` accepts a zero or one result
and dispatches once to stdout (1), stderr (2) or the unsupported-host
diagnostic (3). A repeat returns zero. Run `./shared/host/check.sh`.

## shared/objects/xtc_objects.lsrk

XtcObjects references the pending archives by a compact list of
positive stage slots. Start with `xtc_objects_new()` and append with
`xtc_objects_add(edit row, edit slots, slot)` before installation.
`xtc_objects_slot(row, slots)` selects the current archive or record.
`xtc_objects_finish(edit row, op, record, ok)` advances operations 1
through 5 for record preparation, archive and record installation,
commits directory sync and origin sync. Supply the optional record
slot on the first completion. States 6 and 7 are success and failure. Run `./shared/objects/check.sh`.

## shared/keypair/xtc_keypair.lsrk

Use `xtc_pair_new` with a live service slot and generation after
the public pin check. `xtc_pair_begin` borrows a nonzero message slot.
Zero means busy, exhausted or released. `xtc_pair_finish` checks the
identity and ticket. It returns 0 for an unrelated reply, 1 for a
failed operation or wrong length, and 2 for a completed 64-byte loan.
`xtc_pair_release` hands the slot back once when idle. Retire the
generation before reuse. No private key bytes cross this interface.

## shared/pending/xtc_pending.lsrk

Use `xtc_trust_bridge_args_make` for three retained path slots.
`xtc_bridge_path` maps 1 through 3 to root, targets and timestamp.
`xtc_pending_make` keeps a path, stage, full byte count and the
inspection result. Use 0 for absence, 1 for other bytes and 2 for
another object. `xtc_pending_installed` consumes the matching stage
on either outcome. Only success returns a notice. A stale completion
returns 255 without consuming anything.

## shared/staged_at/xtc_staged_at.lsrk

`xtc_staged_at_make` pairs a borrowed directory with a retained temporary
name. Pass active 1 after successful creation. `xtc_staged_at_take`
disarms once and yields the name slot. On drop, unlink only a nonzero
result. During install, transfer the name before calling the linker.
An install failure leaves cleanup with that operation.

## shared/page/xtc_page.lsrk

Build the frozen XtcCatalogPage with `xtc_catalog_page_make`.
Use zero for both absent head fields on history pages. After checking
each sequence, call `xtc_page_ready` with the decoded row count.
It checks page width, predecessor presence and head consistency.
Start `xtc_catalog_verifier_make` with zero seen and valid. For each
signature in order, `xtc_catalog_request` returns 0 for an unknown
key, 1 to verify, 2 for a duplicate or 255 for an invalid role slot.
Feed the verification result to `xtc_catalog_reply` only on 1.
Call `xtc_catalog_pass` after all signatures.

## shared/update/xtc_update.lsrk

Build XtcUpdate with `xtc_update_make`. Status 0 means current,
1 available and 2 updated. `xtc_update_time` replaces both unsigned
differences and the three-day warning. `xtc_update_applied` moves
available to updated once. For `xtc_saved_release_make`, zero denotes
an absent receipt. `xtc_saved_slot` selects applied or verified.
`xtc_saved_receipt_make` retains the original hash slot and separate
presence flag for signed time. Validate the saved hash before use.

## shared/entries/xtc_entries.lsrk

`xtc_directory_entries_make` takes a nonzero stack floor and top
for one directory. `xtc_entries_push` checks the incoming length and
each inspected descriptor before shifting anything. Offsets identify
length-prefixed byte names. The comparison uses raw bytes including
non-UTF-8. The greatest offset in the active stack by position holds
the next name in ascending order. Pop before entering a child frame.

## shared/journal/xtc_journal.lsrk

Use `xtc_identity_make` for widened device and inode numbers.
`xtc_recorded_make` retains identity and digest slots. After a regular
file read, `xtc_recorded_matches` compares held and named identities,
mode, declared and actual byte counts and both raw digests.
`xtc_app_checkpoint_make` binds the directory identity to recorded
state. `xtc_app_pending_make` attaches that optional checkpoint to
the original and staged rows. `xtc_trust_update_make` retains an
optional timestamp, targets and verified outcome. Zero means absent.
Start `xtc_enrollment_clock_make` at state 0. `xtc_clock_complete`
accepts one reply, state 1 for a time or 2 to forward the clock error.

## shared/download/xtc_download.lsrk

`xtc_transport_policy_make` separates debug loopback and development
CA permission. `xtc_download_make` and `xtc_directory_make` borrow a
deadline slot. `xtc_download_config` selects exact, curl, macOS file
or platform roots in that order. Empty environment values must retain
a slot for the downstream error. `xtc_directory_read_make` starts at
state 0. `xtc_read_resolve` consumes a matching ticket once, marking
1 for completion and 2 for timeout.

## shared/transfer/xtc_transfer.lsrk

`xtc_archive_transfer_make` starts at phase 1 with empty data and
file slots. `xtc_transfer_finish` consumes fetch, unpack, manifest
check and accept in order. It returns 0 on progress, 1 to prefix a
failure with the archive name, 2 to forward it and 255 on misuse.
`xtc_transfer_view` authorizes `xtc_verified_archive_make` only for
the expected hash during accept. Zero files denotes Windows.

## shared/parent/xtc_parent.lsrk

Use `xtc_parent_make` with kind and slot both zero for WorkingDirectory.
Kind 1 requires a held slot. Reserve 0xffffffff for an invalid reply from
`xtc_parent_held`. `xtc_place_confirm` distinguishes path checks from
handle checks when no original identity exists. Keep XtcStamp with its
XtcStampNanos row. `xtc_stamp_equal` compares values under the same
path using canonical identity slots, signed seconds and nanoseconds.

## shared/index/xtc_index.lsrk

Use `xtc_file_make` with retained name and data slots. For
`xtc_path_index_make`, kind 1 indexes archive files, 2 cache stamps,
3 decoded keys in one JSON object. Start with count zero and a free
stack offset. `xtc_index_put` takes one-based IDs, bytes and exclusive
ends in original row order. It maintains ascending byte order and
returns zero on insertion, the prior ID on duplicate or 0xffffffff
on bad input, full storage or the archive entry limit. Only kind 2
replaces an existing value. Reserve the sentinel ID.

## shared/streams/xtc_streams.lsrk

Start `xtc_gzip_writer_make` at phase 1. `xtc_gzip_advance`
accepts bounded writes then one finish, returning 3 for completion,
4 for failure and 255 for misuse. `xtc_tar_reader_make` retains the
raw archive. After header validation, `xtc_tar_next` advances over the
header and padded payload only if both fit. `xtc_bootstrap_command_make`
borrows argument and environment slots. A zero result from
`xtc_command_airgap` requests removal of the inherited variable.

## shared/qualification/xtc_qualification.lsrk

Use the `xtc_*_make` constructors for decoded commands, hourly
evidence, requirements and results. Execution values 1 through 5 are
artifacts, declared build, undeclared, shell and previous Cargo.
`xtc_command_execution` checks exit and digest presence using the
digest validator result. Gate evidence (1) takes precedence over
hourly (2) in `xtc_evidence_hourly`. `xtc_leg_matches` compares all
four canonical string IDs. Keep the empty scope interned.

## shared/transaction/xtc_transaction.lsrk

Use `xtc_cache_update_make` to keep all rollback lists and the optional
lock together. `xtc_cache_rollback` authorizes cleanup before commit
only if unlocked or confirmed. `xtc_install_op_make` uses kinds 1 to 10
in Rust declaration order from StageAll to CleanupStale. Start result at
zero. `xtc_on_op` matches kind, object and ticket, then records success
(1) or failure (2) once. `xtc_stored_trust_state_make` keeps the two
optional timestamp slots separate. `xtc_stored_history` checks history
presence, count and the result of decoding all keys.
