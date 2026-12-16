## For the lead

Please publish a jobs adapter seam for the pinned
`ColdContext::bookmark_overlays -> Option<&BTreeSet<usize>>`.
The earlier slice rehearsal changes that public type (audit F4).
Keep the K ordered loan and convert it to a borrowed BTreeSet at
the Rust boundary only. Observe now supplies that conversion in its
private adapter and checks job/cold.rs byte for byte. Please use the
same signature in the aggregate and retire the slice rewrite.
No K type change is required. The old oracle/adapter/bookmark.py
rehearsal targets the previous adapter.

For a join that calls la_obs_saved_read or la_obs_saved_change, use
observe/oracle/saved.py's link_saved on the assembled body containing
the files in SOURCES order. It stages shared/pages.lsrk and
shared/bookmarks.lsrk beside the entry file, prepends the imports from
saved.lsrk and appends its body and oracle/storage/bookmarks.lsrk once.
It makes the LaOverlayCursor annotation explicit as in the rehearsal.
The standalone gate and producer join both do this. The plain SOURCES
manifest stays usable by the aggregate, which concatenates bodies and
checks names before compiling. Its loader would need the same module
step to call the new wrappers in the combined session. No change to
the shared declarations is needed.

Lend zeroed arrays of eight u64 words per directory leaf and two header
words plus seven u64 words per bookmark. Preserve them across calls.
Only K interprets the page image. The directory maps each packed key
to a stable one-based handle. A page contains up to eight slots. Each
occupied slot stores the key, live flag and five payload words for
fragment, serial, first, end and overlay token. A free slot links to
the previous free head. Reserve before inserting a new key. Retire
the displaced token on replacement or take. Token zero is empty.

la_obs_saved_change operations 1 through 5 keep, union a dirty range,
take, attach an overlay and take the lowest key for retirement. Results
0 through 4 mean absent, installed, displaced, grow and retry, and
invalid input. la_obs_saved_read returns a five-word snapshot with
no transfer. Use la_obs_put with value 1 for overlay membership and
la_saved_view with one output word per live key. Invalidate the output
loan after a new insertion. A full-width maximum key is valid.

Use la_obs_begin for the nine-word u64 placement cursor, then
la_obs_poll. Results 0 through 3 mean done, yield, resolve child
cursor[5] - 1, and short cursor. Discard an unfinished list on a
refused resolution. Resume a yield with the unchanged cursor.

## Job and transaction integration

Use shared.lsrk once, then PLAN.md order and the module step above. There
is no group-local vendor. The core unit and base libraries already appear
in the lead's join. Copy no versions into the observation group.

### Observations

Lend a zeroed 74-word u64 draft on insertion. On update, copy the old
row first. Words 0–13 are parent presence, packed parent, parent epoch,
parent run, own run, pending epoch, pending run, pending matched count,
ineligible, patched descendant, question count, standing count, lost,
accepted fragment. NodeKey packs generation above index. An optional
fragment sets bit 32, including for ID zero. Absent payloads are zero.
Slots 14–73 are six ten-word entries. Each is solver, question kind,
seven input words and payload. A box input is a space then six zeros.
An intrinsic uses graph's seven-word format, then min above max.

Pass a 28-word input to la_layout_job_record_observation_inner. The
first ten words are the question. Follow with node, caller presence,
parent, parent solver, epoch and run, node-run presence and value,
force flag, display, position, bookmark ID and serial, isolated ID and
serial, pass serial, transaction flags, and answer tag.
Transaction bits 0, 1 and 2 mean active, inserted and already saved.
Style word zero holds the leaf sizing tag above the display tag.
Use la_layout_job_record_observation for an unforced input. Supply a
separate 19-word ops loan. A false return rejects the draft. Word 0 of
ops requests no save (0), save_observed_for_txn (1), or header undo
with the old epoch and parent run (2). Word 1 is the new pass serial.
Word 2 counts the following graph requests. High words 1–4 mean retain
space, retain fragment, release space and release fragment. Reserve
the complete batch and journal first. Commit in order, then install
the row and serial. On refusal discard the drafts and retry from the
held originals. Never infer holds from a copied row.

la_obs_lifetime modes 0–3 clone retaining, end run, clear questions and
release all. Modes 4 and 5 act on the entry at offset 14. Replay the
graph requests once per successful operation. The adapter in oracle/
shows the projection. The summary accepts style and the ordered field
planes documented in summary.lsrk, including all outgoing placements.

### Saved runs

The older compact compatibility directory is a live prefix of keys with parallel payloads. Reserve
one spare element before keep and swap-remove the payload returned by
remove. An overwrite or remove transfers the old overlays to graph.
Use a sorted u32 overlay loan per mark. The spare element for insertion
is also required here. No bookmark owns a fragment. Transfer clear to
the release queue with a zeroed pair and the per-mark overlay counts.
A return of 1 retires a mark and 2 an overlay. Stop on zero.

The compatibility cursor uses eight words. The active session retains nine u64 words on yield. Validate the observed
ID and serial before borrowing the old list. Begin selects a full clone
when lengths match or a prefix of cursor[2] otherwise. On a requested
index call resolve with the tree and placed keys and any live patch.
Replace only the fragment at that position. Abort drops the draft.
A waiting entry consumes neither serial nor bookmark. Entry and
abandonment return instructions to the frame owner. Re-resolve keys at
each checkpoint. Ancestry result 2 continues, 3 requests a charge.

### Diagnostics

The comparison cursor holds seven u64 words. Start with zeros, then
feed each isolated answer to the same cursor. Service its release
before interpreting a mismatch. Use la_obs_debug for recorded answers
and optional parents. Its tags are layout, measure, intrinsic, absent
parent and present parent in that order. A Debug caller supplies valid
UTF-8 renderings of foreign types, including IntrinsicInput and MinMaxSizes. state.lsrk sorts the table handles,
counts the held references and returns the complete required length.
The order buffer needs one u32 per table row. Owners needs one u32 per
row, question and external hold plus one. Retry a short destination.
The adapter's Dump::input documents the planes.

For the native dump, pass one-based foreign string handles in place
of packed spans. la_obs_state_plan takes a plan with two header words
and one pair per leaf. Set word zero to the starting literal byte
offset. K returns the total literal length and stores the number of
pairs in word one. Each pair gives a literal offset and the handle
to copy there. Concatenate literal windows, then insert leaves in the
returned order. This keeps both the total output and foreign strings
independent of a single u32 byte loan. The standalone replay still
checks packed spans against the committed Rust bytes.

The comparison cursor returns 2 for mismatch and 3 for refusal.
la_obs_comparison_message takes that status plus the solver, recorded
answer and actual Debug bytes. Pass only the actual (refusal) bytes
for status 3. The return is the required capacity. Zero rejects an
unrecognized status. As with state_text, read UTF-8 only on a full write.

## Checked boundaries

The native path passes full-width endpoints and child keys. It refuses
a missing child or a successor of u64::MAX before changing a mark.
The compatibility cursor still reserves u32::MAX as its unchanged sentinel.

Use la_obs_frame_refusal before taking a frame or downcasting its saved
payload. Codes 1, 2 and 3 mean no entering frame, no waiting frame and
the wrong saved type. Enter and wait errors take priority in that order.
A short retirement cursor returns LA_OBS_NONE. A short compact placement cursor
returns 2 in the high word. The wide cursor returns status 3. A short entry pair returns 4. Discard the
unpublished draft on refusal.

The state renderer checks strictly increasing arena IDs, spans, question ranges, count widths and
scratch capacities before writing. Each supplied UTF-8 span must fit
within the byte loan. A return of zero signals refusal. A positive length
larger than the output capacity requests a retry.
