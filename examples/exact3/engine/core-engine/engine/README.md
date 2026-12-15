# Engine and lifecycle

The [group table](../GROUPS.tsv) assigns this directory to the lead.
See the [public interface](../README.md), [coverage](coverage.csv) and
[study](../research.md). Tests stay in the source tree at the Exact3 pin.
Run `./check.sh` from this directory to regenerate observations and
compare them with [the trace](oracle/cases.jsonl). Use `./check.sh vectors`
to run the three native arms with the committed data, or `./check.sh bench`
to time the posted event ring.

## Ownership

* The engine retains one zeroed pair of u32 words per input ring. K
  assigns and releases slots. The Rust bridge owns the typed event in
  each occupied slot. Grant zero indicates full on push and empty on
  pop. The u32 maximum indicates invalid storage. A grant from 1 to 16
  must be filled before the next operation. Read a live grant by offset
  with ce_queue_at. On teardown drain in FIFO order.
* A lifecycle wrapper retains 68 u64 words. The first four contain the
  suspended and presented flags, number of viewport samples and count
  of pending events ahead of them. Each of the sixteen four-word rows
  stores three raw f32 payloads and its own earlier event count. K
  reconciles direct drains and transfers the next eligible sample
  before any later event. The wrapper releases the loan on drop.
* The spent-wake set is independent of the viewport loan. Pass an empty
  u64 slice at first and grow it to the requested word count. Retry the
  same insertion with all words preserved. A zero response commits.
  Owner zero is valid. The wrapper retains the set across suspension.
* Each wrapper owns one append-only session log. ce_session_append
  returns the requested u64 capacity on shortage and commits on zero.
  Keep the live words and retry after growth. ce_session_next takes
  a cursor starting at zero and a ten-word output loan. It returns the
  next cursor, zero at the end or SC_NONE for an invalid loan. Use only
  cursors from the same log. Release the log with the wrapper. The Rust
  projection caches typed SessionRecord rows so that session_records
  can lend a contiguous slice and preserve each opaque reply stamp.
* A launch requests decoding, a seeded attempt or a cold attempt.
  ce_open_kept returns the next action after each completion. Publish
  a decoded or fresh account image only on actions 6 and 7. A refusal
  on the seeded attempt falls back to cold boot. The image owner
  retains encoded state across reads. ce_take_kept clears a dirty bit
  once per publication.

## Turn contract

Start ce_run with previous and facts zero. Complete each action once.
The implementation in [run.lsrk](run.lsrk) selects the next request.
The [bridge](../oracle/adapter/run.rs) converts Rust payloads to facts.
A failed call invalidates unpublished state. The synchronous path uses
ce_sync to request runs through the first idle verdict before reading
a session.

| Request | Operation and completion bits, least significant first |
| --- | --- |
| 1 | Synchronize authentication and pop. Return event present and wake present. |
| 2 | Fire the queued deadline. Retain the returned verdict. |
| 3 | Admit captured input. Return accepted, clock event, session present, timed arrival, timers enabled and live sample present. |
| 4, 5 | Settle timed arrival and advance live work respectively. Preserve flags and retain the due verdict. |
| 6 | Process clock work. Set bit 6 if it returned a verdict. |
| 7, 9 | Finish uncommitted arrival after a clock decision or drop. |
| 8 | Resolve the shown target. Return shown, valid target and fence present. |
| 10 | Check the back fence and return whether to drop. |
| 11 | Dispatch. Return accepted, secure and prior due refusal. |
| 12, 13 | Finish arrival with or without commitment. |
| 14, 15 | Redact secure values and record the event respectively. |
| 16 to 21 | Stop with idle, saved verdict, ended, dropped, due verdict or dispatch verdict. |
| 0 | Invalid previous action. |

The current check covers default Cargo features. Native platform callbacks,
reader lookups, clock sampling and settlement, effect execution, the actual
session, typed records and publication remain Rust. Private ordering tests
supplement public vectors. No whole test file has been replayed.

## Revision handoff

ce_engine_revision issues one operation at a time. Start at zero. An
unheld host reveal runs first, then a fresh read of session and view
readiness. A pending dialog can justify a walk only if the view is free.
The blocked walk is the test seed. Expire a route inspector before the
native walk or delta. The latter freezes even an absent revision before
returning. A failed operation ends the call immediately. The publisher
owns the scene and its revision and the adapter transports the loans.

## Posted viewport admission

ce_lifecycle_admit_viewport checks raw sample words before asking the
wrapped engine for its pending count. A refusal leaves the queue
unchanged. ce_lifecycle_post_viewport rechecks the loan at insertion.
Dimensions use the windows group's binary32 point check. The body font
must be positive and no larger than 3,355,443 points. The pinned core's
range includes subnormal positive values. Invalid input wins even when
sixteen accepted samples already occupy the queue.

## Construction

ce_product checks dimension representability before choosing the font
error. The bridge constructs the opaque Rust constraints for accepted
samples. For ce_plan_tabs lend 26 zeroed u32 words followed by the
plan's route flags in declaration order. K writes the sites header and
calls cp_tabs from core-plan. The loan expires after this query. The shell
asks ce_product_tabs whether to inspect the plan, then whether to refuse
a product missing its tab links. ce_product_loans selects the location
check, delta folding, original viewport and reply retention. The session,
generation, plan admission and scene constructors still run in Rust.

## Opening a session

Use the result of ce_open once. Reject an unknown route on 1, use the
root on 2 and return the installed URL on 3. On 4 and 5, resolve the
canonical URL before requesting any side effects. An error here ends
the operation without a turn. Feed 2, 4 or 5 to ce_launch_next with
prior zero. Carry the returned action to the next call.

| Action | Completion |
| --- | --- |
| 1 | Find the root's nearest navigation handler. Return presence. |
| 2, 3 | Dispatch the handler or route directly. Retain the verdict and writes. |
| 4 | Record the navigation turn. Return whether accepted. |
| 5, 6 | Return its refusal or the installed URL. |
| 7, 8 | Boot normally or rooted. Retain the result and return success. |
| 9 | Record commit refusal and return the boot error. |
| 10 | Project the session onto the route table. Return presence. |
| 11, 12 | Transfer refused layout retirement to the closing queue, then record and return failure. |
| 13, 14 | Prepare initial writes and entries. Clear covered sites on 14. |
| 15, 16 | Install the session and clock, then publish the projected URL and update the window target. |
| 17 | Record acceptance with initial writes and return the projected URL. |

All loans belong to one open. A failed operation never retries a side
effect. A saved-image fallback starts another open with fresh loans.

## Pending event reads

Check suspension before asking the wrapped engine for any event count.
After a publisher call, ce_lifecycle_recount indicates whether a queued
viewport makes a second count necessary. For a direct sync or resize,
start ce_lifecycle_drain with a zero token, a zero count and a mutable
loan of two u64 words. Keep the same loan and return the token on the
next call. The token requests a run on 1, an event
count on 2 and a stalled return on 3. Execute the direct operation only
on 0. A viewport prefix uses its own progress measure. A scoped input
drain reuses the last count and requires a strict decrease. The two
words hold the previous viewport and event counts. Both survive a
suspension of the drain without consuming any bits of the counts.
This also supports a custom CoreLifecycle reporting a posted length
above the u32 range on a native64 host.

## Native widget measurements

Check the receiver's borrowed, sorted refused revisions with
ce_measure_lookup before requesting a displayed target. For every
snapshot the target owner presents, check the revision first and
then pass the item's kind and generation to ce_measure_item. Use the
original binary32 words in ce_measure_next, even for an invalid size.
On 3, set the intrinsic dimension once and return the layout result
with applied true. On 4, mark the view changed. The other results
report dropped (0), refused (1) or ended (2) without publication.
The native-specific fixture is isolated from the default product.

## Posting one event

Pass the last ce_post_step request as the next cursor. Start at zero.
On 1 synchronize the auth fence and return the updated capture state.
On 2 query the clock policy and return its boolean result. On 4 retain
the refusal and report whether it is present. Request 3 transfers the
event to the queue once. Requests 5, 6 and 8 return AppRefused, the
retained refusal or WrongSession. The event stays with this call until
the transfer or refusal. No clock query runs after an early refusal.

## Clock suffix

For a single publisher operation, start ce_clock_next at zero with
the clock selection bit. Request 1 reads the current turn index.
Requests 2 and 3 invoke the publisher exactly once, retaining its
result. Request 4 borrows the suffix beginning at the saved index.
For token t at least 5, present suffix entry t - 5 to ce_clock_turn.
If it requests more storage, grow the spent-owner index and retry
that entry before advancing. Return the retained result at zero.

## Recording, forgetting and clock installation

Start ce_turn_next at zero. Return its previous action and the same
build and verdict tags on each step. Take work events on 1, read the
next index on 2 and count writes on 3. Action 4 transfers the owned
cause, writes and work events to the journal. Save developer detail
on 5. On 6 commit the arrival, then retire the clock arm on 7. Action
0 completes the operation. The state group supplies the journal and
clock-arm implementations.

Start ce_forget_next at zero. Forget the log prefix on 1 and retain
the returned index for developer detail removal on 2. On 3 notify the
live session to release outcomes. Finish on 0. A live clock offer goes
through ce_install_clock. On 0 reject with Ended, on 1 lend it to the
hosted arm and on 2 transfer it to the freestanding clock slot.

## Saved-image resource scan

Before decoding an image start ce_kept_scan with token zero. Token 2
asks for the resource count. Even tokens from 4 read the resource at
(token minus 4) divided by two. Keep the row's flags, each length and
source ID. An odd token from 5 requests the fetch lookup for that row.
The shared core-data predicate decides eligibility. Finish on 0 or 1
and pass that answer to ce_open_kept. Token 3 rejects an invalid cursor.
Session presence, the data flag, account key and empty ordinary image
can settle the initial request without reading the plan.

For action 3, call ce_image_room with the original byte count and
discard on CD_NONE. The returned number of u32 words backs a private
index. Lend the image and account bytes, account presence and the
admitted plan's type, field, resource and name tables to ce_image_decode.
Each resource row contains counted name offset, type ID, flags and
each length. Flags encode keep, transient, fetch and secret in bits
0 through 3. Fold every fetch header value with ce_image_header.

Discard the candidate on CD_NONE. Otherwise the returned count selects
nine-word rows in wire order. Each row gives name offset and length,
the offset of a 32-byte key, then three offset and length pairs for
ETag, last modified and the validated plan value. Zero-length validators
are absent. Copy the typed entries before releasing the bytes and index.
For each admitted value use plan_values_decode_abi with exact set
and both credits at u64::MAX. Rebuild the Rust session's typed values
from the postorder events. Reuse a held object on a repeated identity
within this value. Release the identity table before the next value.
The session still holds a sorted Rust map.

A dirty take uses ce_image_begin to size the header. The
high word locates the count and the low word gives the header length.
Zero means the account cannot be represented, returning an empty
result. Write the header with cd_kept_begin. Visit the map in key
order. Send the typed value over the plan postorder transport to
ce_image_value. It returns CD_NONE on failure or the canonical size.
A short output loan stays untouched. Resize and repeat if needed.
Give ce_image_reserve the four wide field lengths and written
length. On no growth skip the entry. Otherwise grow the buffer and
call cd_kept_append with the original count offset. The Rust bridge
lends the plan transport bytes and provides the output storage.

## Product links and refusal text

Pass the ordinal of the schema's host Column to ce_product_selection.
Values 0 through 5 mean Web, Ios, Mac, Neutral, Material and Terminal.
Other values return SC_NONE. The low bit requests the host column
for styling. Otherwise retain the explicit style column. The second bit
requests checked route links. Keep routing absent when it is clear.
The remaining bits give the measurement column from sc_column_index.
It always uses the host, including when styling uses a different column.

ce_configure borrows four bytes in order for native button sizing,
rooted launch, back guards and portable symbols. Each byte must be
zero or one. Pass operations 0 to 4 for sizing, setting rooted,
opening rooted, selecting back guards and choosing portable symbols.
For a build without canvas, use a zero placeholder for the last byte.
On SC_NONE leave the engine unchanged. Otherwise publish these bytes
before following the request. Zero completes the call, one forwards
the sizing preference to the live session and two opens the supplied
URL. A refused open keeps the newly set rooted bit.

ce_engine_detail writes UTF-8 bytes without a terminator. Call with
empty storage to size the output. A short loan is unchanged. SC_NONE
means invalid input. Tags 1 through 7 select viewport, font, tabs,
unknown URL, already open, projection failure and suspension in order.
Only the two URL cases read the URL. The adapter lends valid Rust str
bytes and transports the result as a String.

## Suspended requests

ce_lifecycle_request reads the wrapper state before the engine or
publisher sees an event. Zero signals an invalid request or loan.

| Operation | Running | Suspended |
| --- | --- | --- |
| 0 run | 1 run next | 4 suspended |
| 1 sync, 2 resize, 3 recorded, 4 insets, 5 sample | 2 drain then drive | 4 suspended |
| 6 open | 3 forward | 5 table refusal |
| 7 work, 8 calls | 3 forward | 6 empty |
| 9 live clock | 3 forward | 4 suspended |
| 10 read arm | 3 forward | 7 absent |
| 11 reply, 12 wake | 3 forward | 8 check session before recording |
| 13 held | 10 released | 9 held |
| 14 cancelled, 15 query deadline | 3 forward | 3 forward |

The adapter translates the action to the appropriate typed result.
A failed drain stops before invoking the requested direct call. A
refused recorded resize has no arrival.

## Synchronous lookups

Run ce_sync until the engine is idle. Supply one lookup result at a
time to ce_sync_lookup. The adapter keeps the current node, declaration
and source loans until the request ends. Only follow the next K action.

| Starting request | Found | Absent |
| --- | --- | --- |
| 3 target by test ID | 12 number | 14 empty node |
| 12 mounted number | 13 node | 11 refuse |
| 7 source table | 19 read sources | 5 empty list |
| 9 mounted slot | 15 site | 11 refuse |
| 15 site | 16 check development table | 11 refuse |
| 16 development table | 17 declaration | 11 refuse |
| 8 development site or 17 declaration | 18 site answer | 11 refuse |

See [query.rs](oracle/query.rs) for the synchronous reader probe.

## Event target loans

Within action 8, start ce_run_target at zero. Action 1 requests the
displayed target. Only a shown press or text can supply one. Action 2
requests the native security lookup unless the queue already marked
the event secure. Action 3 asks for development details. Finish with
4 for admission or 5 for a drop. Only an admitted target reaches the
fence. ce_back_read requests the top visit after the dialog probe.
Skip the read for a blocked dialog, an unlinked router or a fence
without a visit. ce_back_dropped decides whether to dispatch.

## Data admission

Start ce_usage at zero. The data link is required for either inquiry.
For the viewport request set viewport true. For reply authority pass
false. Return 0 for no or 1 for yes. Requests 2 and 3 read whether
the resource and fetch tables contain rows. On 4 read the key from
ce_usage_key into a 32-byte loan and supply membership in the counts
map. On 5 supply the u64 view count. On 6+i supply the UTF-8 package
of view i. The u64 maximum signals invalid storage, count or cursor.
Release the count and package loans when the inquiry completes.

## Bare queue admission

When exact_core_no_std is selected, pass the current ring count and a
zero cursor to ce_enqueue. A full ring returns 5 before borrowing any
caller state. Request 1 reads native security, 2 reads the schedule
flag if data links exist, and 3 calls the host clock once. Return
each request as the next cursor. On 4, append the original event
with its security flag and optional f64 sample using the ring above.
Request 0 indicates an invalid count or cursor. The standard engine
uses the clock_arm owner for posting.

## Row replacement

ce_collect_core_row_pairs takes the [scene packet](../vendor/scene/row_pairs.lsrk),
an image catalogue bit, and whether a held index is available. The caller
retains a five-word zeroed request buffer, an initially empty reply loan,
scratch of twice the packet length, and two result words per incoming
node. Calls use the same held projection throughout.

* On -2 resolve requests[1] through NodeNumbers and return presence
  in found. Keep the resolved slot for the next request.
* On -4 look up that slot in PublishedRows and return presence and
  the u64 row position.
* On -5 grow the reply loan by at least two words, preserving its
  prefix. Repeat the last answer without a new lookup.
* On a nonnegative result, publish that many (node, from) pairs.
  Discard temporary work on -1 for short storage or -3 for stale
  replies and invalid cursors.

The last two request words belong to K. Replaying a completed prefix
does not repeat external lookups. Release the reply prefix, retained
slot, scratch and packet at completion or cancellation.

## Direct calls and teardown

Pass a zero prior action to ce_direct_call. Advance after each requested
operation and keep the typed reply or resize result until completion.
A zero action signals an invalid operation or unsupported product.

| Operation | Requested effects |
| --- | --- |
| 0 deliver, 1 replay | Synchronize authority (1) before forwarding the live reply (2) or original arrival (3). |
| 2 resize | Resize (4), then normalize idle to accepted (5) or preserve the result (6). |
| 3 recorded resize | Return the unmodified verdict and arrival (7). |
| 4 arm | Capture (8) or return no arm (9). |
| 5 post arm | Queue the wake (10) or refuse it (11). |

For retirement, begin ce_retire_step at zero on every poll. Mark
retired before taking the layout queues. ce_layout_take asks for
the open queue once. It returns 2 to transfer the open loan, 3 to
transfer the earlier closed loan or 4 to chain the closed loan before
the open one through viewport. Detach the session before polling.
A pending callback yields with the queue retained. Release a ready
queue before reporting completion.

## Initial sample

ce_product takes raw binary32 width, height and body points and
a three-word destination. On success it returns zero with width
and height in 26.6 layout units and the exact binary32 body value.
The engine uses the viewport group's ce_sample. Status 1 requests
the unrepresentable sample diagnostic. Status 2 requests the font
range diagnostic. The u32 maximum signals an invalid loan. Failures
leave all three words unchanged. Posted samples continue to use
the windows group's shared bounds check.
