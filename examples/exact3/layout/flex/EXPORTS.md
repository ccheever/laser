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

## OutOfFlow for the layout and cold paths

Join [flow.lsrk](shared/flow.lsrk) with layout/api's unchanged
[shared.lsrk](vendor/layout/api/shared.lsrk). The owner keeps
`LaOutOfFlow` private to the joined module. Include its original
[projection](vendor/layout/api/projection.lsrk) with the graph,
observation and tree dependencies in [vendor/SOURCES](vendor/SOURCES).
Use `la_session_store_flow` before enqueue and `fx_flow_read` after
dequeue. Give the latter exactly one 17-word slot. Words 5 and 10
must each be zero or one. Absent payloads read back as zero fields
even when a slot is reused. The [test](shared/test_flow.lsrk)
covers signed extremes, generations, stale payloads and both flags.

## BoxChildren for the frame

After `fx_children_open`, retain the returned walk across offers.
Use `la_box_children_request` and `la_box_children_step` from the same
[owner file](vendor/layout/api/tree/children.lsrk). On request 5 lend
the next raw page through `la_tree_scan_open` and `la_tree_scan_apply`
in [scan.lsrk](vendor/layout/api/tree/scan.lsrk). Keep its nine u64
words and source identity when status 2 suspends. Request 6 borrows
the requested ordinal on the same tree. On result 4 enlarge the
walk and retry the same reply. For another pass call
`la_box_children_restarted` with the original key and a fresh walk.
See the [frame caller](frame/oracle/adapter/driver.rs).

## FlexFrame for layout/api

Vendor [shared.lsrk](shared.lsrk), [solver.lsrk](shared/solver.lsrk)
and [frame/state.lsrk](frame/state.lsrk). Keep the frame operations
in the solver module. The module also needs the API schema and
`la_writing_mode_is_unsupported` from its core types. The
[staging code](oracle/seams.py) constructs this module from the
unchanged inputs. Use [provider.lsrk](shared/provider.lsrk) as a
separate sibling with the API owner's unchanged
[frames](vendor/layout/api/shared/frames.lsrk),
[factories](vendor/layout/api/shared/factories.lsrk) and
[solvers](vendor/layout/api/shared/solvers.lsrk). This optional
borrower uses the job API directly. Keep it out of the flattened
library. [test_provider.lsrk](shared/test_provider.lsrk) is a complete
example using real tickets, continuation slots and debit.

`FxSolver` holds the packed node u64 (generation high), normalized
input handle u32 and the existing `FxFrame`, in that order. Keep
one arena per service in the same job. For solver 1 use
`fx_provider_binding(service)` as the ordinary binding, including
service zero. After `la_factory_begin`, set the question handle
on its payload. Kinds 0 and 1 use space and kind 2 uses intrinsic.
Lend the selected slot and call to `fx_provider_create`. Only append
at length or reuse a pooled slot with the same factory flags. On
failure the call and slots are unchanged. A measured leaf stays
with its own provider.

For each open step turn, call `fx_provider_step` with the current
owner, slots, turn, started flag and six writable words. An expired
ticket, wrong node, question, mode, continuation or solver returns
false. The low-level actions below drive the payload. Write the
changed continuation back before another offer. Finish with
`la_solver_return` and `la_frame_end`. After finish or unwind,
give only the popped payload to `fx_provider_pool`. A mismatch
returns 3. Other codes follow the scratch protocol below. The
owner must retire the payload once before reuse.

## Registered flex solver and two paths for layout/corpus

Use the solver module above. The [sibling test](shared/test_solver.lsrk)
and [native adapter](frame/oracle/lifecycle.py) call the same operations.
Build the geometry, layout and intrinsic payloads from
[frame/DEPS](frame/DEPS) and [frame/SOURCES](frame/SOURCES), including
the arithmetic and API prerequisites in [the linker](oracle/link.py).
Keep one declaration of each type.

| Operation | Contract |
| --- | --- |
| `fx_register_flex` | Return product selector 0. Zero is a valid binding. |
| `fx_flex_factory` | Open a solver for a packed node, kind and handle. Selectors 0–4 are ordinary, measured, row, measured row and general. |
| `fx_general_flex_factory` | Open selector 4 with the same input and fast dispatch disabled. |
| `fx_solver_matches` | Verify active state, node including generation, kind and handle. |
| `fx_solver_step` | Supply that identity, remaining budget and whether initialization just ran. A stale loan leaves the six-word output unchanged. Read action, step limit and initial charge from words 0–2. Actions are 0 yield, 1 initialize, 2 advance layout, 3 advance intrinsic. |
| `fx_solver_init` | Supply display, scroll flag, alignment and scan. With scan 2, action 4 requests a nested break scan. Retry with its boolean result. Action 1 refuses fragmentation. Actions 2 and 3 select the payload. |
| `fx_solver_ready` | Publish the successful initialization result only after payload construction. Then step with started true. |
| `fx_solver_pool` and `fx_solver_recycle` | Drop any saved draft. Zero requests fresh scratch, one retains initial or pooled scratch, two transfers scratch from layout. Recycle binds a new node and question and advances generation. |
| `fx_flex_paths` | Lend the result of layout advance 28 and two counters. Count stack then general, only for a live line at the watched node. |

The [corpus check](frame/oracle/corpus.py) runs the unmodified consumer
against stock and linked flex. The 600-tree debug test checks actual
path counts. The corpus comparison checks product versus general
geometry on every stored control.
