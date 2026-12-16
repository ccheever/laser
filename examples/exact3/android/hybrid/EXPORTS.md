# Stable Android hybrid K interfaces

Copy the named siblings unchanged and import each type from its
defining file. Keep the existing root types.lsrk layouts. A later
layout will get a new name. No interface retains a borrowed pointer.

## Ordered node membership

The module [shared/nodes.lsrk](shared/nodes.lsrk) defines
`AhNodeSet(count: u32)`. Retain one word bank per set, with room for
the count followed by that many strictly increasing IDs. All u32
keys are valid. K owns the header, order, indexing and membership.
Grow a loan by preserving its words. Only the returned prefix of
a draft is readable. Never lend the same bytes as input and output.

| Function | Contract |
|---|---|
| `ah_nodes_create` | Lend at least one writable word. Clear the set and return the new header. |
| `ah_nodes_find` | Pass the returned header and bank. A hit returns its one-based slot. Zero means absent. |
| `ah_nodes_merge` | Supply the permutation from base_sort32 over event keys. Merge live and event IDs into a new sorted unique draft followed by the old IDs. Returns the union length or u32::MAX. Reserve keys.len + 2 × count words. |
| `ah_nodes_commit` | Edit the header and bank together. Pass strictly increasing IDs and one flag per ID. Bit zero keeps a member. A false result leaves the previous set unchanged. |

[shared/nodes_api.lsrk](shared/nodes_api.lsrk) imports this module
and the unchanged [order.lsrk](vendor/base/order.lsrk) from base 006.
The ABI exposes `ah_live_reset`, `ah_live_has`, `ah_live_index` and
`ah_live_publish`. The index takes a permutation loan of keys.len
words and packs union count above old count in a u64. All ones
indicates rejection. Initialize the bank before first use. Discard
scratch on refusal and retry with larger loans. Release the bank
with its session.

Run `./shared/check.sh` to check the sibling calls in optimized,
sanitized and Pilot execution and on wasm32, compare native results
with Rust and review the recorded mutations. The combined check
embeds the report in evidence.json under combined.seams.

## Frame bytes

[shared/frame_store.lsrk](shared/frame_store.lsrk) defines
`AhFrameStore(used: u32, limit: u32, pending: u32)`. Retain one header
and a distinct byte bank per session. A pending extent prevents a
second reservation and hides the frame from readers. No pointer
survives a call. Grow only in response to a request and preserve
the published prefix.

| Function | Contract |
|---|---|
| `ah_frame_create` | Start an empty draft. Both lengths and the pending bit start at zero. |
| `ah_frame_find` | Check a start and length against the committed prefix. Only expose the prefix when pending is zero. |
| `ah_frame_request` | Lend at least used bytes. A low word gives the write offset. A nonzero high word requests total capacity and a retry. All ones refuses overflow or a second outstanding writer. |
| `ah_frame_complete` | Report the number written within the reserved extent. Success commits exactly that count. A valid cancellation leaves the old prefix intact. Excess length leaves the reservation pending. |
| `ah_frame_copy` | Copy an independent byte slice into the reservation and commit its exact length. Supply a destination through limit. |

[shared/frame_api.lsrk](shared/frame_api.lsrk) exports the same
operations on three words in field order. Call `ah_buffer_begin`,
then `ah_buffer_reserve` and either `ah_buffer_finish` for direct
writes or `ah_buffer_write` for a separate section. The readable
suffix length comes from `ah_buffer_view`. All ones rejects an
invalid offset, a short loan or an unfinished frame. Release both
loans on session drop.

## Session diagnostics

[shared/error.lsrk](shared/error.lsrk) exports
`AhDiagnostic(source: u32, code: u32, used: u32)`. Create with
`ah_diagnostic_create`, publish a completed message with
`ah_diagnostic_publish` and get its readable length with
`ah_diagnostic_find`. Keep one byte loan for the session.

[shared/error_api.lsrk](shared/error_api.lsrk) supplies
`ah_message_write` and `ah_message_view` on three words in field
order. Join the model and location providers with the writer using
[the label selector](shared/oracle/labels.py). Write returns the
required length. On a short loan, grow and retry. A bad source,
unknown provider code or overflow returns all ones. Either failure
leaves the previous message untouched. Lend UTF-8 bytes for text
and repair. Only pass the scheme description produced by
`ah_window_url_named` for a refused URL.

| Source | Code | Text | Repair |
|---|---|---|---|
| 0 | 0 | Engine message or empty to clear | Unused |
| 1 | Model verdict ordinal | Pre-wake refusal, no input | Unused |
| 2 | Model verdict ordinal | Post refusal, no input | Unused |
| 3 | Model verdict ordinal | Wake refusal, no input | Unused |
| 4 | 0 | Missing colour support, no input | Unused |
| 5 | One-based location reason | Scheme description | Provider fix |

## Node values

[shared/rows_store.lsrk](shared/rows_store.lsrk) defines
`AhNodeRows(count: u32, used: u32)` and
`AhNodeRange(rank: u32, first: u32, after: u32, found: bool)`.
Retain a directory containing a count followed by sorted
(key, cumulative end) pairs and a second bank of packed value words.
Keep the directory private. Reallocation preserves both prefixes.
An empty value is present and occupies no words.

| Function | Contract |
|---|---|
| `ah_rows_create` | Lend at least a count word. Reset both lengths and return the header. |
| `ah_rows_find` | Lend the matching directory. Return the lower-bound rank, the half-open value range and a hit bit. |
| `ah_rows_need`, `ah_rows_fits` | Compute and test packed directory and body lengths. All ones is reserved for refusal. |
| `ah_rows_edit` | Supply both retained banks and an independent replacement slice. Erase ignores the slice. Zero means committed. Otherwise preserve both banks and retry with the requested lengths, unless all ones signals refusal. |

[shared/rows_api.lsrk](shared/rows_api.lsrk) exports
`ah_index_reset`, `ah_index_count`, `ah_index_key`,
`ah_index_get` and `ah_index_set`. Key lookup takes a zero-based
rank. Value lookup returns offset above length, with all ones for
absence or an invalid range. The growth result places directory
words above body words. Release both banks with the session.

## Ordered dialog stack

[shared/modal.lsrk](shared/modal.lsrk) exports
`AhDialogStack(count: u32)`. Retain one session word bank for
(node, generation) pairs in bottom-to-top order. No sort is allowed.

| Function | Contract |
|---|---|
| `ah_stack_create` | Begin with no open dialogs. |
| `ah_stack_find` | Return the one-based position of a node in the live prefix or zero for a miss. |
| `ah_stack_publish` | Lend a draft of complete pairs ending in retired events. Pass the retired length in words. The resulting low word is the start of the events. Grow to the returned high word and retry if nonzero. All ones refuses odd lengths, excess retirement or repeated IDs in the live prefix. |

[shared/modal_api.lsrk](shared/modal_api.lsrk) exposes
`ah_modal_publish` on a count word, bank, draft and retired length.
`ah_modal_view` returns the number of readable words or all ones
for an invalid count. The K helper `ah_modal_rank` accepts a
count and a borrowed pair bank. Release the bank at session drop.

## Dynamic colour ancestors

[shared/accent.lsrk](shared/accent.lsrk) supplies
`AhAccentIndex(edges: u32)`. `ah_accent_create` starts an empty
reverse index. `ah_accent_find` selects the rank and length of a
range of subscribers. `ah_accent_edge` adds or removes one edge.
The reverse bank stores an edge count and ordered pairs of
ancestor and text node. The forward bank is an `AhNodeRows`
directory with a variable-length ancestor chain for each text node.

[shared/accent_api.lsrk](shared/accent_api.lsrk) exports
`ah_accent_reset`, `ah_accent_members` and `ah_accent_change`.
Use the last operation to replace or erase a chain in both
directions together. Return 1 commits, 2 requests three word
capacities for the directory, chain data and reverse bank, and
0 rejects the input. Preserve both banks across a retry. The high
word of a members result is the starting pair rank, the low word
the pair count. All ones signals an invalid header.

## Session handle admission

[shared/handle.lsrk](shared/handle.lsrk) defines
`AhHandleCall(handle: u64, mode: u32, first: u64, second: u64,
third: u64)`. Construct with `ah_handle_create`, bind an operation
with `ah_handle_bind` and ask `ah_handle_find` for an admitted
handle or zero. The [ABI](shared/handle_api.lsrk) exposes
`ah_handle_dispatch` as a boolean. Pass signed values as their
sign-extended bits. Every mode requires a nonzero handle.

| Mode | Additional condition |
|---|---|
| 0 | None |
| 1 | Positive sequence, nonnegative revision and generation |
| 2 | Nonnegative first argument |
| 3 | First reference present |
| 4 | Both references present |

## Paragraph callback

[shared/paragraph.lsrk](shared/paragraph.lsrk) defines
`AhParagraphCall(phase: u32, style: u32, width: u32, spans: u32,
length: u32, capacity: u32)`. `ah_paragraph_create` takes the
selected style and the complete cache key. The key must contain
a 32-byte header. `ah_paragraph_find` reads the pending operation.
`ah_paragraph_reply` accepts its completion and returns the next
operation. A stale completion returns zero without changing the
pending request.

[shared/paragraph_api.lsrk](shared/paragraph_api.lsrk) exposes
`ah_measure_start` and `ah_measure_continue` on six words in field
order. Keep one header per outstanding call and release the cache
loan before calling a platform function. Never reuse the outer
request for a nested operation.

| Result | Required action |
|---|---|
| 0 | Reject invalid or failed completion. |
| 1 | Lookup. Return 1 on a hit, 0 on a miss, or a negative status on failure. |
| 2 | Measure using the style slot, width bits and span offset. Return 1 with the current cache byte end on success. |
| 3 | Lend capacity bytes and insert the three metric words. Report 1 on success. |
| 4 | Publish the metrics and release the invocation. |

## Test names

[shared/names.lsrk](shared/names.lsrk) exports
`AhTestNames(count: u32, bytes: u32)`. Build a fresh directory
with `ah_names_create`, insert the exact UTF-8 bytes with
`ah_names_put` and use `ah_names_find` for the offset and length.
Duplicate node IDs select the last name. Superseded bytes live
only for the duration of this snapshot. Use a separate draft
for the next scan.

[shared/names_api.lsrk](shared/names_api.lsrk) supplies
`ah_label_reset`, `ah_label_put` and `ah_label_find` on a two-word
header, a row directory, location pairs and a byte bank. Put
returns 0 on rejection, 1 on success and 2 when it needs a larger
loan. Grow to at least the three reported sizes in directory
words, location words and bytes. A find result stores the offset
in the high word and length in the low word. All ones means
missing. A zero length with a valid offset is present.

## Tier 2 face cursor

[shared/faces.lsrk](shared/faces.lsrk) exports
`AhFaceCursor(sent: u32, pending: bool)`, `ah_faces_create`,
`ah_faces_find`, `ah_faces_request` and `ah_faces_reply`.
The [ABI](shared/faces_api.lsrk) uses two words with pending
encoded as zero or one. Initialize with `ah_face_reset`. Call
`ah_face_start` once before the shaper loan. The returned starting
index is zero for a whole frame. All ones in the 64-bit result
means rejected. `ah_face_commit` takes the proposed next count
from the encoder and the signed number of bytes written. A
negative completion abandons the request and preserves the
published cursor.

## Native view path flags

[shared/flags.lsrk](shared/flags.lsrk) defines
`AhPathFlags(rows: AhNodeRows)`. Use `ah_flags_create`,
`ah_flags_find` and `ah_flags_replace` with a directory and
one word per retained node. Replace takes strictly increasing
IDs and matching path marks. The presence bit is 8 in the input.
Bits 16 and 32 indicate inert and covered. The lookup result is
zero for absence or 4 plus inert and twice covered.

[shared/flags_api.lsrk](shared/flags_api.lsrk) exposes
`ah_path_reset`, `ah_path_mark`, `ah_path_publish` and
`ah_path_live`. Publish returns zero on success, all ones on
invalid input and otherwise the required directory length in
the high word and data length in the low word. Both lengths
count words. Preserve the previous state for retry. Live reads
a separate node membership bank and returns its size.

## Dialog projection bytes

A second `AhFrameStore` owns the cached projection. It uses
the existing frame byte ABI. Only `ah_buffer_view` bytes belong
to the cache. On encoder action 0 preserve the store. On action
1 call `ah_buffer_begin`. On action 2 begin, reserve and write
the exact tail returned by the dialog encoder. Keep the two
frame loans separate so clearing a projection cannot alter a
published session delta.

## Compare before replacing a node row

[shared/retained_api.lsrk](shared/retained_api.lsrk) adds
`ah_retained_update` to the published `AhNodeRows` operations.
Lend a directory and data bank as for `ah_index_set`. Pass an
ID and a slice of new words. Zero reports an identical previous
value. One reports a successful change. A larger result is
the required directory and data capacity packed as for
`ah_index_set`. All ones rejects the input. An empty value is
present. Use `ah_index_set` with erase for removal.

The root snapshot is a separate one-row directory with key zero.
The word sequence is the original reading order. A new session
exposes an empty slice until its first publication.

The sent child directory uses parent IDs as keys. Child order
and multiplicity are significant. A missing parent differs from
a parent with a zero-length value.

The sent generation directory uses node IDs and one word per
value. Generation zero and the maximum u32 are both valid.
Read the number of retained IDs with `ah_index_count`.

## Popped visits

[shared/visits.lsrk](shared/visits.lsrk) defines
`AhPoppedVisits(count: u32)`. `ah_visits_create` initializes a
new snapshot, `ah_visits_replace` publishes an ordered sequence
of u64 visits and `ah_visits_find` returns the number of visits
from an offset to the end. The bits belong to the route provider.

The [ABI](shared/visits_api.lsrk) exposes `ah_popped_publish` on
one header word and a separate u64 bank. Pass the empty sequence
to clear. Zero reports success. A positive size requests that
many u64 entries. `ah_popped_view` returns the remaining count
for a start index. Both operations return all ones on a bad
header. Growth leaves the original prefix intact.

## JNI transfers

[shared/loans.lsrk](shared/loans.lsrk) exports
`AhVmLoan(kind: u32, step: u32, size: u32, expected: u32,
index: u32)`. `ah_loan_create` starts a request,
`ah_loan_find` reads its current operation and `ah_loan_reply`
accepts the result of that operation. Use one header per outstanding
operation. References and the memory they point at stay in the VM.

[shared/loans_api.lsrk](shared/loans_api.lsrk) uses five words in
field order with `ah_transfer_start` and `ah_transfer_complete`.
Tag 0 reads a required Java string and 1 accepts null as empty.
Tag 2 reads bytes and 3 reads an exact word count. Tags 4 through
6 create a string, byte array and string array. Supply the expected
word count or the outbound size. Length results are signed and
exception queries return one on exception. Other operations that
acquire a reference return one on success. A stale completion is
rejected without advancing the header.

| Operation | Requested action |
|---|---|
| 0, 1, 2 | Finish with failure, empty value or success |
| 3, 4, 5 | Report size overflow, null int array or wrong length |
| 6, 7 | Read length, check for a pending exception |
| 8 | Read UTF-16 region |
| 9, 10 | Acquire bytes, then copy and release with JNI_ABORT |
| 11, 12 | Read int region, check for a pending exception |
| 13 | Make a Java string |
| 14, 15 | Allocate byte array, then set region |
| 16, 17 | Find String class, allocate array and release class |
| 18, 19 | Create current element, then check for exception |
| 20, 21 | Write element and release it, then check for exception |
| 22, 23 | Release element and array, or array alone |

## Local call payloads

[shared/pending.lsrk](shared/pending.lsrk) exposes
`AhPendingFrames(count: u32, used: u32)`, `ah_pending_create`,
`ah_pending_find` and `ah_pending_extend`. The table has five
u64 header words and eight per active call. Each pending frame
stores its ID, grant, two length-prefixed names and argument bytes.

[shared/pending_api.lsrk](shared/pending_api.lsrk) supplies
`ah_call_reserve` before `ah_local_issue` and `ah_call_output`
before `ah_local_calls_take_local_calls`. Reserve returns the
number of u64 table words above the number of frame bytes.
Output returns the exact byte count for the admitted list.
All ones rejects malformed or oversized input. Neither call
changes the serial number or grant.

## Deadline arms

[shared/arm.lsrk](shared/arm.lsrk) exposes
`AhArmSlot(occupied: bool, owner: u64)`, `ah_arm_create`,
`ah_arm_find`, `ah_arm_install` and `ah_arm_take`.
Take consumes a matching owner once. The engine retains the
opaque Construction. Keep its exact value for post.

[shared/arm_api.lsrk](shared/arm_api.lsrk) uses five u64 words
for presence, owner, engine now, due and tolerance. The last
three are the original f64 bit patterns. `ah_alarm_stage` stores
a new projection. `ah_alarm_read` returns the three scheduling
words using the provider's EaDeadline declaration.
`ah_alarm_post` validates the token and returns the owner and
three original time words. `ah_alarm_release` directs the caller
to end the construction loan when the schedule is no longer live.

## Clock samples

[shared/clock.lsrk](shared/clock.lsrk) exports
`AhClockSample(seconds: u64, nanos: u32)`, `ah_clock_create`,
`ah_clock_observe`, `ah_clock_find` and `ah_clock_ms`. Observe
accepts a subsecond value below one billion. Find returns the
elapsed nanoseconds truncated to u64 as in the pause path.

The [ABI](shared/clock_api.lsrk) exposes `ah_clock_sample` on
a raw duration. The two output words hold milliseconds as f64
bits and the elapsed nanoseconds. `ah_clock_verdict` maps
exact-model verdict ordinals to the deadline continuation's
response classes. Sample each raw duration once.

## Pending HTTP requests

[shared/packets.lsrk](shared/packets.lsrk) exports
`ah_packets_fit`, `AhPacketBank(words: u32, bytes: u32)` and
`AhPacketRange(first: u32, after: u32, start: u32, end: u32, found: bool)`.
Use `ah_packets_create`, `ah_packets_find`, `ah_packets_extend` and
`ah_packets_remove` on a u64 descriptor bank and a byte bank.

[shared/packets_api.lsrk](shared/packets_api.lsrk) exposes
`ah_packet_reset`, `ah_packet_start`, `ah_packet_read` and
`ah_packet_retire`. Start takes an outstanding request ID,
method and URL lengths, header count, key and value lengths
in pair order and final body length. Pass the concatenated
bytes in that order. Zero means stored. A size request contains
the word count in the upper half and the byte count below.
All ones means invalid. Read returns two half-open ranges
valid until removal or resizing.

## Abort notifications

[shared/aborted.lsrk](shared/aborted.lsrk) exports
`ah_aborts_room`, `AhAbortQueue(count: u32)`, `ah_aborts_create`, `ah_aborts_find`,
`ah_aborts_push` and `ah_aborts_drain`. IDs are u64 in notification
order. A suppressed notification consumes no space.

[shared/aborted_api.lsrk](shared/aborted_api.lsrk) exposes
`ah_cancel_init`, `ah_cancel_enqueue` and `ah_cancel_take`.
Enqueue returns zero on success or the required bank length.
Take returns the number written. All ones signals a refused
operation. A short destination leaves the queue intact.

## Deferred dialog invokers

[shared/invokers.lsrk](shared/invokers.lsrk) exports
`ah_invokers_room`, `AhInvokerQueue(count: u32)`, `ah_invokers_create`,
`ah_invokers_find`, `ah_invokers_push` and `ah_invokers_take`.
Each event uses two u32 words in target and command order.
Repeated targets remain distinct.

[shared/invokers_api.lsrk](shared/invokers_api.lsrk) exposes
`ah_invoker_defer`, `ah_invoker_view` and `ah_invoker_detach`.
Defer returns zero or a required word count. View returns the
used word count. Detach returns that same count and clears the
queue before any delivery. All ones indicates invalid input.
Keep the detached words alive until all callbacks return.

## JNI measurer lifetime

[shared/measurer.lsrk](shared/measurer.lsrk) defines `AhMeasurer(op:
u32, inline_runs: bool)`. Its operations are `ah_measurer_create`,
`ah_measurer_find`, `ah_measurer_reply`.

[shared/measurer_api.lsrk](shared/measurer_api.lsrk) exposes
`ah_jm_begin`, `ah_jm_complete`, `ah_jm_admit`. Mode 1 constructs the
bridge, mode 2 releases it and mode 3 transfers a measurement. Keep the
inline flag unchanged across replies. Operation zero ends the request.

## VM attachment lifetime

[shared/envguard.lsrk](shared/envguard.lsrk) defines `AhEnvLease(op:
u32)`. Its operations are `ah_env_create`, `ah_env_find`,
`ah_env_reply`, `ah_env_release`.

[shared/envguard_api.lsrk](shared/envguard_api.lsrk) exposes
`ah_vm_query`, `ah_vm_complete`, `ah_vm_release`. Operation 3 borrows an
existing environment. Operation 4 owns a transient attachment. Only the
latter requests detach at release. Zero indicates no usable environment.

## Scope traversal

[shared/traversal.lsrk](shared/traversal.lsrk) exports
`ah_traversal_room`, `AhTraversal(count: u32)`, `ah_traversal_create`,
`ah_traversal_find`, `ah_traversal_push` and `ah_traversal_pop`.
Use a separate bank of u32 IDs per walk or output list.

[shared/traversal_api.lsrk](shared/traversal_api.lsrk) exposes
`ah_walk_append`, `ah_walk_view` and `ah_walk_next`. Append
admits all IDs in order when the supplied action and mask
overlap. Zero means accepted or filtered. Grow to a returned
positive length and retry. Next pops one ID plus one, with
zero for empty. View gives the live length. All ones signals
invalid input.

## Gesture frame callbacks

[shared/drive.lsrk](shared/drive.lsrk) defines `AhGestureDrive(mode:
u32, op: u32)`. Its operations are `ah_drive_create`, `ah_drive_find`,
`ah_drive_reply`.

[shared/drive_api.lsrk](shared/drive_api.lsrk) exposes
`ah_motion_begin`, `ah_motion_complete`. Start with mode 1 for seeding,
2 for scale, 3 for observation or 4 for sampling. Reply to each advance,
transition, observation or frame request. Zero stops and five returns
the frame.

## Gesture registration

[shared/binding.lsrk](shared/binding.lsrk) defines
`AhGestureBinding(named: bool, slot: u32, op: u32, id: u32)`. Its
operations are `ah_binding_create`, `ah_binding_find`,
`ah_binding_seed`, `ah_binding_edit`.

[shared/binding_api.lsrk](shared/binding_api.lsrk) exposes
`ah_registration_start`, `ah_registration_reply`,
`ah_registration_value`. Supply four u32 words for the named flag,
property slot, operation and returned ID. Query the seed value only when
requested. A zero result stops registration. Operation 9 publishes the
handle.

## Gesture commit payloads

[shared/commits.lsrk](shared/commits.lsrk) defines `AhCommitBatch(count:
u32, used: u32)`, `AhCommitSpan(first: u32, after: u32, offset: u32,
found: bool)`. Its operations are `ah_commits_create`,
`ah_commits_find`, `ah_commits_size`, `ah_commits_push`,
`ah_commits_drop`.

[shared/commits_api.lsrk](shared/commits_api.lsrk) exposes
`ah_commit_size`, `ah_commit_keep`, `ah_commit_view`,
`ah_commit_retire`. Use the original MotionGestureCommit declaration
from `motion/vendor/motion/types.lsrk` via
`shared/oracle/motiontype.py`. A commit uses ten u64 words for the ID,
node, variant, six payload words and byte length. Reorder uses four
lengths and a presence bit to distinguish an absent key from an empty
string. A nonzero size packs required words above required bytes. All
ones indicates refusal. Retire only after copying the indicated range.

## Gesture haptic cues

[shared/haptics.lsrk](shared/haptics.lsrk) defines `AhCueRequest(op:
u32, node: u64)`. Its operations are `ah_cue_create`, `ah_cue_find`,
`ah_cue_bind`, `ah_cue_space`.

[shared/haptics_api.lsrk](shared/haptics_api.lsrk) exposes
`ah_event_space`, `ah_cue_post`, `ah_cue_take`. Use MotionHapticCue from
the unchanged motion declarations and `ah_gestures_record` from
`motion/gestures.lsrk`. Request space before adding a three-word event.
A short drain returns minus one and preserves the queue.

## Android app registration

[shared/appslot.lsrk](shared/appslot.lsrk) defines
`AhAppRegistration(op: u32, ready: bool)`. Its operations are
`ah_app_create`, `ah_app_find`, `ah_app_complete`, `ah_app_window`.

[shared/appslot_api.lsrk](shared/appslot_api.lsrk) exposes
`ah_app_begin`, `ah_app_register`, `ah_app_reply`. Begin with plan
decoding, then create the shared application. Operation 3 denotes a
ready ExactApp. Register a borrowed app before requesting boot and the
pre-open hook. Operation 6 completes the window. Zero propagates
refusal.

## JNI wake callbacks

[shared/wakebox.lsrk](shared/wakebox.lsrk) defines `AhWakeJob(op: u32,
stage: u32)`. Its operations are `ah_wake_create`, `ah_wake_find`,
`ah_wake_reply`, `ah_wake_call`.

[shared/wakebox_api.lsrk](shared/wakebox_api.lsrk) exposes
`ah_waker_begin`, `ah_waker_next`, `ah_waker_use`. Keep the class,
method and global reference in VM storage. Pass the entire returned
state to each completion. Operations 11 and 12 request invocation and
release on a live attachment.

## Pre-open hook

[shared/hook.lsrk](shared/hook.lsrk) defines `AhWindowHook(tag: u32,
kept: bool)`. Its operations are `ah_hook_create`, `ah_hook_find`,
`ah_hook_reply`.

[shared/hook_api.lsrk](shared/hook_api.lsrk) exposes
`ah_window_hook_begin`, `ah_window_hook_complete`. Use tag 1 for the
plain path, 2 for the bridge or 3 for JNI. Bit 3 in the request carries
eligibility for retained answers. A nonzero completion admits the open
and bit 1 permits kept answers.

## Active capability slots

[shared/active.lsrk](shared/active.lsrk) defines `AhLoanTable(count:
u32)`, `AhLoanRank(rank: u32, found: bool)`. Its operations are
`ah_slots_create`, `ah_slots_find`, `ah_slots_room`, `ah_slots_change`.

[shared/active_api.lsrk](shared/active_api.lsrk) exposes `ah_slot_find`,
`ah_slot_change`. Keep sorted u64 IDs and a one-word count. A change
returns the one-based rank. A high word of one with a nonzero low word
replaces an occupied slot. Growth returns the required length in the
high word with zero below. Missing removal returns zero.

## Local continuations

[shared/continuations.lsrk](shared/continuations.lsrk) defines
`AhContinuation(script: u64, request: u64, pending: bool)`. Its
operations are `ah_continuation_create`, `ah_continuation_find`,
`ah_continuation_take`.

[shared/continuations_api.lsrk](shared/continuations_api.lsrk) exposes
`ah_local_resume`. Pass the three-word release from the ticket table and
a two-word output. The result selects direct data, direct error, resumed
data or resumed error in that order from one to four. Zero refuses the
request.

## Script retirement

[shared/scripts.lsrk](shared/scripts.lsrk) defines `AhScriptCursor(at:
u32, retired: u32)`. Its operations are `ah_scripts_create`,
`ah_scripts_find`, `ah_scripts_edit`.

[shared/scripts_api.lsrk](shared/scripts_api.lsrk) exposes
`ah_script_prune`. Pass the ordered ID bank, the corresponding admission
bytes and an output bank at least as long as the admissions. The result
is the number of retired IDs written in stable order. All ones signals a
short loan.

## Local sample sequencing

[shared/sequences.lsrk](shared/sequences.lsrk) defines
`AhSampleRequest(op: u32)`. Its operations are `ah_sample_create`,
`ah_sample_find`, `ah_sample_reply`.

[shared/sequences_api.lsrk](shared/sequences_api.lsrk) exposes
`ah_sample_next`. Start at operation zero with the result of the ticket
sequence check. One requests decode, two requests publication, three
settles a refusal and four confirms acceptance. Use the actual model
verdict as the publication reply.

## HTTP exchange slots

[shared/exchanges.lsrk](shared/exchanges.lsrk) defines
`AhExchangeBuffer(words: u32, queued: u32)`. Its operations are
`ah_exchanges_create`, `ah_exchanges_space`, `ah_exchanges_find`,
`ah_exchanges_visit`.

[shared/exchanges_api.lsrk](shared/exchanges_api.lsrk) exposes
`ah_exchange_size`, `ah_exchange_pending`. Use the slot directory for
opaque Exchange values. Size the transport in u64 words before enqueue.
The pending count includes a completed request whose start notification
has yet to be delivered. All ones indicates invalid input.

## Tier 2 shaper callbacks

[shared/shaper.lsrk](shared/shaper.lsrk) defines `AhShaperCall(op:
u32)`. Its operations are `ah_shaper_create`, `ah_shaper_find`,
`ah_shaper_edit`.

[shared/shaper_api.lsrk](shared/shaper_api.lsrk) exposes
`ah_tier_request`, `ah_tier_reply`. Request operation zero for
invalidation or one for faces. Supply shaper presence separately. On
each reply advance from reset to revision publication or from entries to
count. Zero from either function ends the call.

## Segmented effects queues

These additions preserve the contiguous APIs. Use disjoint loans.
K owns logical positions and commits a slot only after payload
completion. The host supplies storage for each requested segment.
A descriptor width counts rows. A byte width counts bytes. Keep
each width fixed for a bank's lifetime. Each segment starts at zero
in its own slice. A header is separate from the descriptor pages.

### Byte transfer

Import `shared/chunks_api.lsrk`. Initialize a two-word u64 span
to the half-open range [first, end). `ah_chunk_plan` returns 0 for
invalid input, 1 for done or 2 with [page, offset, minimum capacity].
Grow the requested page to this capacity. Pass the page number and
bank to `ah_chunk_append` or `ah_chunk_read`. These return the byte
count and advance the first word. Zero means complete. A negative
result means the loan cannot make progress. Retry without changing the
span. A short buffer can end inside a page. Keep all pages alive until
their last borrowed span completes.

### Local calls

Import `shared/issue_api.lsrk` and `shared/dispatch_api.lsrk` alongside
the byte transfer API. Keep the existing five-word header and eight-word
rows. Here the count includes tombstones until compaction. Width is
between 1 and 536,870,911 slots. The ordinal determines both the page
by division and the slot within that page by remainder.

1. `ah_call_segment_reserve` returns 0 for invalid ranges, 2 for
   exhausted serial or 1 with [page, required words, ticket, first, end].
   `ah_call_segment_prefix` writes 24 bytes. Append bytes 0 through
   19, package, bytes 20 through 23, name and args. Length fields
   narrow like Rust's wire casts. The actual byte ranges remain u64.
2. `ah_call_segment_publish` requires the completed span and original
   reservation. A short bank or stale ticket leaves the header intact.
   `ah_call_segment_take` returns [capability, script, request] once,
   clears the ticket and continuation, and leaves a tombstone. Pass
   that release to `ah_local_resume` exactly once.
3. `ah_dispatch_begin` captures the count and payload end. Its six
   words are [width, count, end, phase, ordinal, last ticket]. In
   phase 0, call `ah_dispatch_freeze` once per slot, in order, with
   the engine's admission result. Use four frozen words per slot.
   Ticket zero skips consumed calls. Hold the dispatch fence while
   collecting admissions. Retain the immutable snapshot for both
   passes. A subsequent release cannot change a frozen decision.
4. Initialize a completed span [0, 0]. For phases 1 and 2, call
   `ah_dispatch_next` with the frozen page for ordinal / width. Code
   12 emits one revocation. Code 4 emits a frame length and opens
   a byte span to read before the next call. Code 2 skips the slot.
   Code 1 ends the batch. Code 0 leaves the cursor in place for a
   retry. Wait for the last span even if phase has reached 3.
   An empty queue starts in phase 3. The next batch may retain only
   admitted, still active tickets, with pending ranges cleared.
   Keep the original active loan ranks until that compaction.

### Started requests and IDs

Add `shared/outbound_api.lsrk` and `shared/rollover_api.lsrk`.
The latter uses the existing sibling `active.lsrk`. Keep the initial
exchange header [1, 0] separate from the packet header [0, 0].
`ah_exchange_issue` takes the build's checked-overflow setting and
returns 0 for invalid, 1 to insert, 2 to replace, 3 to grow and retry,
or 4 to signal checked overflow. The reply holds the original ID
and one-based rank or required capacity. ID zero has no special
meaning. Only a successful insert or replacement advances the ID.
Prepare packet storage before committing the exchange.

Pass [method length, URL length, header count, alternating key and
value lengths, body length] to `ah_outbound_reserve`. Its six words
are [page, required words, ID, first, payload, end]. Append the little
endian lengths from `ah_outbound_prefix` in chunks using an offset
relative to first. Append the actual fields in order. Supply the
completed span to `ah_outbound_publish`. Each descriptor occupies
five words. The maximum width is 858,993,459 descriptors.

`ah_outbound_begin` takes modes 0 read all, 1 find by original ID,
2 retire by original ID or 3 drain. Its seven words are [ordinal,
limit, end, width, mode, ID, hits]. Call `ah_outbound_scan` with
the page for ordinal / width. Code 0 leaves the cursor unchanged.
Code 1 completes the scan, 2 skips a slot and 3 returns [ID, first,
payload, end]. Read either subrange with the byte cursor. Retirement
and drain mark descriptors dead without rebasing outstanding ranges.
Scan to completion on abort, including duplicate IDs. Queue an abort
for Kotlin only when hits is zero after removing the live exchange.
Release retired storage once readers finish. A fresh empty bank can
replace a drained one.

## Engine and plan providers

[Shared K](shared/published/) borrows the engine and plan providers
listed in [the assembly](oracle/published.py). The parent composes
them once.

* `ah_core_setup(first, guarded, native, views, edit calls)` fills up
  to eight words. Zero signals a short destination. Calls 1 and 2
  install button sizing and portable symbols. Calls 3 and 4 disable
  and enable Back to the first tab. Call 5 selects guards and must
  propagate refusal before 6 and 7 install field policy and submit,
  and 8 and 9 install key and hover receivers.
* `ah_core_shell(edit bank, id, op, a, b)` uses twelve u64 words in
  the order owner, plan, links, admission, host, session, URL, closed
  layout, retired, data enabled, selection mask and submit enabled.
  Scope slot numbers to one bank. On successful projection use 1
  with nonzero session and URL slots. Use 2 to exchange the closed
  layout with a, 3 to retire, and 4 to detach with a as the release
  queue. Return the previous slot to its owner. A negative result
  rejects a malformed or stale call. Operation 5 uses a as the
  DataPath ordinal and b as the same-session bit. The return is
  the [engine action](../../engine/core-engine/EXPORTS.md#sharedserviceslsrk).
* `ah_plan_read(data, op, target, source, activation, edit scratch,
  edit result)` accepts four u64 output words. On a zero status,
  operation 0 resolves the module index plus one (zero if absent),
  activation grant, module count and mutation count. Operation 1
  returns launch row and refusal counts. Operation 2 also validates
  the opened plan before lookup. For a capacity result of 36 with
  x greater than y in the first two words, grow the u32 workspace
  to x and retry. Discard partial work on any refusal.
