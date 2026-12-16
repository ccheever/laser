# Stable render-core imports

Keep the sibling files together. Import each type from its declaring
module. Changing a field or its order requires a new record name.
All operations below use fixed widths on native64 and wasm32.

## shared/registered.lsrk

| Symbol | Contract |
|---|---|
| RcRegistrationState | renderer u64, owner u32, flags u32, in that order. The owner is the slot in this renderer. |
| RcUniformState | mode u32. Zero is plain. One requests the displayed tick. |
| rc_registration_new | Takes renderer and owner. Returns a clear row with that identity. |
| rc_registration_find | Borrows an editable Arena of registration rows for the call. Returns true only for an in-range slot with matching owner and renderer. K callers only. |
| rc_registration_set | Edits one selector in the borrowed row to the requested Boolean value. Repeats are idempotent. |
| rc_registration_has | Tests one selector without consuming the row. |

Both selector operations require field < 5. Fields 0 through 4 select
displayed tick, external arrival, pose reads, reports for empty records
and Y-only order. Clearing one field preserves all others. The caller
owns storage and retains the row between calls.

## shared/binding.lsrk

| Symbol | Contract |
|---|---|
| rc_uniform_new | Returns a plain writer state for a new renderer. |
| rc_uniform_publish | Takes an editable writer, a registration and base byte width no larger than 4,294,967,279. Returns the total width. |
| rc_uniform_timed | True for a writer with the displayed tick tail enabled. |

Publish after successful admission. Rejected registrations cannot
change the writer. A timed admission extends the base width by 16
bytes once. Later plain registrations and device rebuilds preserve
that choice. The shader and selection use the individual row, while
frame encoding uses the session writer.

## shared/callbacks.lsrk

| Symbol | Contract |
|---|---|
| RcProducerCalls | until u32, pending u32, next u64. The zero record has no subscription. |
| RcDeadlines | first u64, last u64. The zero record is empty. |
| rc_hook_install | Event 0 enables deadline calls, 1 enables pending sync. Either is repeatable. Other events fail before editing the record. |
| rc_hook_pending | Lend one u64. Returns false without editing for an unsubscribed producer. Otherwise stores the previous tick to pass to sync. |
| rc_deadline_admit | Once per admitted producer in slot order, append a subscriber to the list. Returns the prior tail or zero. |
| rc_deadline_link | For a nonzero prior tail, edit that subscriber to point to the new last row. Returns false for a nonmember or a used link. |
| rc_deadline_first | Select the first subscriber, or skip the query when paused or a forced schedule already requires a frame. |
| rc_deadline_resume | Supply the requested producer's answer. The end tick counts as active. An absent or expired deadline advances to the next subscriber. |

List references encode owner plus one in u64. Zero ends a walk
without a match. A result of u64::MAX from resume ends it with a
match. A subscription never stores a host function address.
