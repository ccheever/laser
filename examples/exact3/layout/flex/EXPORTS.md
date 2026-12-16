# Shared flex interfaces

Stage the files named below as siblings. Keep one copy of each
declaration, including the [frozen records](shared.lsrk). Imported
types come directly from their defining module. Use the files in
[shared/SOURCES](shared/SOURCES) for production. Tests and their C and
Node callers are separate. Record names and layouts are fixed.

## Distribution targets

Import `FxTarget` from `shared.lsrk` and `FxTargetTable` and the six
functions below from [targets.lsrk](shared/targets.lsrk). The table
contains the u32 live length `used`. Each row keeps its u64 prefix,
i32 sign, base, low, high, u32 grow and shrink bits, i32 result and
u32 frozen flag. Widths and order are identical on both targets.

| Function | Contract |
| --- | --- |
| `fx_targets_new` | Return an empty table, including when reusing storage. |
| `fx_targets_need` | Pass capacity ≥ used and extra ≤ u32::MAX − used. Supply the returned capacity and preserve the live prefix. |
| `fx_targets_append` | Lend the table and a disjoint initialized span with a spare slot. Supply raw sizes, factor bits and the binary64 prefix bits. |
| `fx_targets_at` | Borrow a live slice and an in-range index. Return a row by value. |
| `fx_targets_min` | Lend a live slice, in-range index and new minimum. |
| `fx_targets_finish` | Lend a live line, in-range index and final size. The reverse pass finishes at index zero. |

Release each loan when the call returns. Keep the table and storage
together across a pause. Discard a trapped draft. The test borrower
in [test_targets.lsrk](shared/test_targets.lsrk) exercises the import
and edit contracts directly.

## Pending out-of-flow entries

Import `FxPending` and its five functions from
[pending.lsrk](shared/pending.lsrk). The record stores `head` then
`count`, both u32 slot counts. Each slot holds 17 u64 words from
[layout/api's projection](vendor/layout/api/projection.lsrk).
Allocate storage separately. Preserve it and the record together
across a pause. For every loan, the span must hold at least
`17 * (head + count)` words. Use disjoint inputs and outputs.

| Function | Contract |
| --- | --- |
| `fx_pending_new` | Create an empty queue at offset zero. |
| `fx_pending_need` | Supply capacity in words. Zero admits an append. One means exhausted. Any larger result requests that many initialized words with the old prefix preserved. |
| `fx_pending_push` | Supply exactly 17 input words. Zero means the new entry is live. Any other result has the same meaning as for `fx_pending_need` and leaves both loans unchanged. |
| `fx_pending_at` | Supply a logical index less than count and a 17-word destination. Copy the entry without consuming it. |
| `fx_pending_pop` | Supply a 17-word destination. False means empty and leaves the output unchanged. True consumes the first entry and resets the head when the queue drains. |

The [sibling caller](shared/test_pending.lsrk) covers growth,
compaction, preservation of a free tail slot, empty output, capacity
limits and the width and range checks.

## Child cursor selection

Import `fx_children_open` from [factory.lsrk](shared/factory.lsrk).
For a sibling build, stage `child_api.lsrk` by joining the API
owner's [schema](vendor/layout/api/shared.lsrk) and [cursor
operations](vendor/layout/api/tree/children.lsrk) in that order.
Keep the private node key in that module. The combined build already
contains both sources.

Pass the frozen `FxFrame.measured` value widened to u32, the
parent index and generation, and a writable slice of at least five
u32 words. Zero requests raw children and one requests measured
children. Return the API's success flag. On success its first
five words hold the raw flag, depth one, parent index, generation
and initial position. Consume the returned cursor for this question.
The tag stays in the frame across pauses. See the [sibling
test](shared/test_factory.lsrk) for the exact word order and guards.
