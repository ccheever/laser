# Stable engine interfaces

Stage the listed files as siblings with one unmodified copy of
[types.lsrk](types.lsrk). Import each named type from its defining file.
[shared/join.list](shared/join.list) gives production order for consumers
that still assemble one source. Tests and oracle code stay outside it.

## Posted input

Import `CeQueuedInput` from `types.lsrk` and `CeInputRing` from
`shared/posted.lsrk`. Payload handles are scoped to one engine. The
caller owns the event, optional arrival and optional armed deadline.
A successful post transfers those references to the queue. A successful
take transfers them back. A read borrows them until the next mutation.
The cursor's `head` and `count` are u32, with head below 16 and count at
most 16. Keep the cursor and its storage together. Do not mix the two
storage forms on one cursor.

| Function in posted.lsrk | Contract |
| --- | --- |
| ce_ring_new | Construct an empty ring with head zero. |
| ce_ring_slot | Return the one-based physical slot for a zero-based logical position, or zero when absent. |
| ce_ring_vacancy | Return the next one-based slot or zero when full. No reservation survives another operation. |
| ce_ring_append, ce_ring_remove | Use a fresh K Arena[CeQueuedInput] for each cursor. Append allocates lazily and reuses released slots. Remove clears a transferred row. Keep the arena within one invocation. Read with rows.at(slot-1) after checking a nonzero slot. |
| ce_ring_post, ce_ring_take, ce_ring_read | Use a loan of at least sixteen initialized CeQueuedInput rows. Post returns the committed one-based slot. Take removes and clears the oldest row. Read returns a copy at a logical offset. |

Both append and post refuse a full ring, event handle zero or order
above three with a zero result and no cursor change. Zero event in a
returned row indicates absence. PostedOrder uses 0 for arrival, 1 for
worker with raw f64 bits in worker_ms, 2 for untimed and 3 for replay.
The present byte selects arrival_ms. The arrival and wake fields are
optional one-based handles, with zero absent. Use the same handle
namespace as the state's carrier while transferring the row.
