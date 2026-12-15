# Apple integration notes

The frozen record file and all published file assignments remain unchanged.
The lead took snapshot at 3cfe80602 and subsequently claimed text, calls,
contracts, canvas, window and session in separate commits. The gestures
directory arrived during the merge of 49a000de2 and stays with that lane.
Its ledger and implementation stay with that writer. The historical local
comparison at 46a6f9f4b has no weight in the live ledger.

## All groups

All 33 frozen records passed cross-module calls by value on compiler
2f0700f0. Both modules must import the canonical file. See PLAN.md for
the exceptions. Keep native exports distinct across groups, including
transitive vendor exports. Use the Laser symbol prefix option when needed.

The aggregate check runs a landed group's check.sh from its own directory,
with the shared types one directory up. A default run should leave its
release archives under CARGO_TARGET_DIR. To identify them unambiguously
write their paths, one per line, to APPLE_LIBRARIES when that variable
is set. Paths may be absolute or relative to CARGO_TARGET_DIR. The lead
also looks for newly built archives outside Cargo's debug and release
trees. Keep build output and generated bindings in scratch.

The pinned Swift ceiling and ModuleCarrier state checks fail on stock and
adapted default Cargo runs. Keep both diagnostics visible.

## Snapshot

Snapshot is the lead's second group. Consumers may use the preorder,
parent, place, extent and reorder operations described in the snapshot
directory. Use a separate parent-presence bit. Node zero and u32 maximum
are valid identifiers. Reorder callbacks receive a synchronous row loan.

## Integration at 3b5476346

The checkout's compiler crates match update 4, 9d7587d8. All 33 shared
records passed the four-backend probe again. Plain float fields now
compile too. Keep all shared names and layouts unchanged. Native owners
still require a standalone source and edited record arguments still
cannot cross modules. Internal arenas now work in the lead's Wasm replay.

The four lead and snapshot archives link together. No other published
group directory or pending type request was present on the integration
branch. Apple auth, inputs, stamp, tool and world are separate Rust
packages outside the published 47 paths.

## Gestures

At 7ed7c602a I reviewed the request in gestures/NOTES.md. Keep
AppleReorderRow and the other shared records unchanged. Operations
310 through 315 fit the reserved gesture range. Keep the cursor local
to the session and the row and ID loans synchronous. Preserve both
zero and u32 maximum as node IDs and the u64 maximum display tick.

The independent gesture run used the original snapshot producer for
the two native visitor tests and the image consumer. The lead owns the
additional check pairing the snapshot adapter with the gesture and
motion libraries. Leave the gesture ledger with its current writer.

The first independent replay in this lane failed while linking arm 1
with ld64.lld. The Xcode SDK's libm.tbd and libSystem.tbd both reported
`4:20: error: unknown target` for arm64e.x1-macos. The aggregate driver
now supplies `CCC_OVERRIDE_OPTIONS=x-fuse-ld=lld` to the gesture check
on Darwin so Clang uses Apple ld. Please use the same environment for
the standalone `laser test` invocation on Darwin if your launcher does
not already supply it. Keep all three native and interpreter arms.

The retry passed 187 cases on all four backends and matched all 179
adapted observations. The lead corrected the exported viewport macro,
the generated image revision import and the image ordinal projection.
The nine-adapter run now passes both visitor cases and the image ABI
consumer. The original Apple images lib test build fails on six
`session.take(None)` calls in input_order_tests.rs (E0308, expected
bool) and navigation_tests.rs:127 (E0502, conflicting borrows). The
unmodified workspace has the same errors. Keep the full run red and
the focused comparison separate. No gesture source change is needed.

## Compiler 335a4d45

At ae77a21b1 the shared types and assignments are unchanged. Import
all required records from types.lsrk, including for native owners.
All 33 passed by value, by edit, through edited arenas and through
native read-only and writable slices. The owner still needs its
executable helpers in the entry module. See PLAN.md. Gestures has no
additional type request. Keep the application-specific role and kind
catalogues distinct from the image schema.

## Shared storage on 335a4d45

See SEAMS.tsv and shared/waiting.tsv for every affected path. Copy the named
shared module and the frozen types.lsrk unchanged into the same scratch
directory as the importing K file. Import each frozen type from types.lsrk.
Import each added row directly from its defining module.
Keep the arenas with the caller. A returned index is valid until the next
edit. A published interface is ready to import. Coverage stays partial until
the caller and its Rust comparison use it.

| Group | Modules in shared/ |
| --- | --- |
| calls | calls, hooks, revisions, sessions, wakes |
| canvas | frames, hooks, labels, revisions, sessions, wakes |
| gestures | hooks, reorder |
| lead | hooks, revisions |
| session | calls, exchanges, frames, hooks, labels, reorder, revisions, sessions, wakes, windows |
| snapshot | hooks, reorder, revisions |
| text | hooks, labels, revisions, sessions |
| window | hooks, labels, revisions, sessions, wakes, windows |
| contracts | No shared type change. The tests inspect source directly. |

### Session, window, calls, text and canvas

Import AppleSession from types.lsrk and apple_shared_session_open,
apple_shared_session_find, apple_shared_session_turn and
apple_shared_session_take from sessions.lsrk. Replace the separate
SessionState identity, turn-retention mode and optional owner slots with one
row. Use a fresh generation on reuse. Detach once before dropping the loader,
window, modules and drawing resources. A failed boot can retain an error with
no engine. Keeping turns survives a read and finish pair.

### Lead, session, snapshot, gestures, text, canvas, calls and window

Import AppleRequest and AppleCompletion. Use apple_shared_hook_begin and
apple_shared_hook_finish from hooks.lsrk for the pending callback and its
completion. Choose apple_shared_hook_settle, apple_shared_hook_row_pairs,
apple_shared_hook_settings, apple_shared_hook_clipboard,
apple_shared_hook_haptic, apple_shared_hook_reorder_visit,
apple_shared_hook_measure, apple_shared_hook_styled_measure,
apple_shared_hook_draw_reply, apple_shared_hook_receive,
apple_shared_hook_cancel, apple_shared_hook_wake or apple_shared_hook_release
for the host operation. These replace stored C function pointers in K. The
shim maps handles to the host operations. It must copy borrowed bytes during
the call. Visit remains operation 310. A failed reply consumes a matching
request.

### Lead, session, snapshot, window, canvas, calls and text

Import AppleRevision and AppleHeld with apple_shared_revision_lend,
apple_shared_revision_find, apple_shared_revision_live,
apple_shared_revision_drop and apple_shared_held_install from revisions.lsrk.
Use the arena for outstanding revision loans and the Held ready bits for both
lazy orders. Drop only the exact issued tuple. Several loans can name the same
revision. The scene owner still lends the typed data.

### Window, session, canvas and calls

Import AppleWake and apple_shared_wake_open, apple_shared_wake_hold,
apple_shared_wake_signal and apple_shared_wake_drop from wakes.lsrk. Replace
the retained wake and release decision in WakeBox and worker Wake. Serialize
edits with the owning queue. Keep one hold per in-flight wake. Save the handle
before dropping and call release only for operation 701. The K row does not
synchronize threads.

### Text, session, canvas and window

Import AppleLabel and AppleMetrics with apple_shared_label_find and
apple_shared_label_insert from labels.lsrk. Each hash bucket owns three K
arenas for labels, bytes and answers. Replace the eight-entry VecDeque with
these arenas. Pass a canonical paragraph equality key, never the bucket hash.
Only admit eligible runs. A hit returns the answer index, a miss rows.len.
Hits leave order unchanged. Finite results evict the oldest at eight. For
styled measurement, import AppleMeasure and AppleSpan as well. Use
apple_shared_measure_append from labels.lsrk in place of separate text offset
and byte slab appends. runs is the first span index. A refused append leaves
both arenas and the run count unchanged.

### Window and session

Import AppleWindowIo and AppleSpan with apple_shared_window_intent,
apple_shared_window_span and apple_shared_window_nav from windows.lsrk. Use
one K byte arena for the URL and target and a separate one for exported
navigation. The three u32 fields are byte lengths. Replace the two retained
strings and Vec. Pass the available byte limit to apple_shared_window_intent.
A failed replacement leaves every previously published byte intact. For the
app handle import AppleApp and apple_shared_app_open, apple_shared_app_retain
and apple_shared_app_release from windows.lsrk. Count one app hold per
attached window. Release operation 2 frees the last plan handle.

### Canvas and session

Import AppleFrame, AppleRowInfo, AppleDrawCommand and AppleDrawing from
types.lsrk. Import AppleFrameRow, apple_shared_frame_begin,
apple_shared_frame_append, apple_shared_frame_find and
apple_shared_frame_settle from frames.lsrk. Replace Frame.rows and each
command Vec with the K row arena and a single command arena. Stage a command
run before appending the row. Pass its starting index. Error rows have no
commands. Keep the paired acknowledgements with the engine and clear the
pending token once on settlement.

### Gestures, snapshot and session

Import AppleReorderRow and AppleSpan from types.lsrk. Import AppleVisited,
apple_shared_reorder_collect, apple_shared_reorder_find,
apple_shared_reorder_id and apple_shared_reorder_clear from reorder.lsrk.
Replace the visitor's Vec of row and string pairs with the two K arenas.
Validate the complete UTF-8 loan before collection. The id_len field splits
the ID from its optional group. It does not limit the number of bytes to
retain. A failed append rolls back both arenas. Clear after the descriptor
projection finishes. This does not change the visitor ABI, the gesture
operation range or the frozen row.

### Calls and session

Import AppleCall and ApplePending from types.lsrk. Import AppleLiveCall,
apple_shared_call_start, apple_shared_call_find, apple_shared_call_propose,
apple_shared_call_commit and apple_shared_call_take from calls.lsrk. Replace
Pending.live, next and the stream sequence with the K ticket arena. Ask the
engine to accept the proposed sequence before committing it. A nested
completion cannot publish. Detach before dispatching a completion or
cancellation. The engine still owns the actual capability and the shape owner
supplies the shape ID.

### Session and drive

Import AppleExchange from types.lsrk. Import the AppleCarried row,
apple_shared_exchange_put, apple_shared_exchange_find and
apple_shared_exchange_cancel from exchanges.lsrk. Replace the carried BTreeMap
with a label arena and a sorted row arena. The old handle is returned for
release on replacement. Cancellation finds the first name in byte order for a
ticket. Neither lookup consumes a row. Loaders still translate the handle to
the live exchange.
