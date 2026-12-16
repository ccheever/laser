# Columns K providers

These names, argument labels, record fields and tag values are stable.
Use one copy of each layout API module in a sibling module directory.

| Consumer | Operation | File to vendor |
|---|---|---|
| layout/corpus | `lc_register_columns`, `lc_columns_factory`, `lc_fitted_button`, `lc_fit` | [shared/columns_factory.lsrk](shared/columns_factory.lsrk) |
| layout/corpus | `LcEntry`, `lc_columns_register`, `lc_columns_open`, `lc_columns_current`, `lc_columns_request` | [shared/columns_binding.lsrk](shared/columns_binding.lsrk) plus the factory and API `frames.lsrk`, `factories.lsrk`, `solvers.lsrk` |
| layout/api | `LcFrame`, `lc_frame_enter`, `lc_frame_resume`, `lc_frame_release`, `lc_frame_finish`, `lc_columns_intrinsic` | `columns.lsrk` built by [shared/stage.py](shared/stage.py) from [shared/columns_frame.lsrk](shared/columns_frame.lsrk), [types.lsrk](types.lsrk) and the solver, plus both rows above |

## Copy and test

From this crate, stage into a fresh directory outside the source tree.

```sh
python3 -B shared/stage.py "$OUT"
cp oracle/consumer_factory.lsrk oracle/consumer_frame.lsrk "$OUT/"
(cd "$OUT" && "$LASER" test consumer_factory.lsrk consumer_frame.lsrk --json)
```

Vendor the staged K files. The two consumer files are examples. The
frame example also uses the staged API `layout_job.lsrk` and
`layout_walk.lsrk`. Staging copies the five upstream modules verbatim
from [vendor/layout/api/shared](vendor/layout/api/shared). It joins the
canonical K solver and exposes the row types at the module boundary.
It needs no Rust checkout, generated bindings or oracle code.
[The frame example](oracle/consumer_frame.lsrk) lists the required
imports, including the field types of nested records.

## Factory and fit

1. Use `lc_columns_register` to install operation 5 at a caller-selected
   handle in the API's `Arena[LaFactoryBinding]`. The service index
   identifies the consumer's K loans. Both indices can be zero.
   Store that handle in the job registry's Columns slot.
2. Start a `LaFactoryCall` with solver 5. Call `lc_columns_open` on
   the selected ordinary or configured operation. Pass the configured
   button flag, whether inline size is fixed, whether the inline offer
   is definite, and its signed raw width. On success the factory's
   payload holds the continuation index in a per-job `Arena[LcEntry]`.
   Keep the packed node key and kind (0 Layout, 1 Measure, 2 Intrinsic).
3. `LcEntry` fields in order are `node u64`, `kind u32`, `stage u32`,
   `width i32`, `fixed bool`, `sequence u64`. Open a live API ticket
   each turn. The job checks identity with `la_frame_current` and
   accepts the result with `la_solver_return` and `la_frame_end`.
   `lc_columns_current` checks the entry, credit and increasing sequence.
   Keep the arena paired with that job. Never recycle a live slot.
4. Stage 0 uses `lc_columns_request` to ask Columns for intrinsic bounds
   on the same node. Supply the normalized intrinsic question handle
   with writing mode, environment, epoch, percentage basis and definite
   block size. At stage 3 the same call retries a missing answer or
   clamps the offer between the returned bounds, sets fixed and returns
   Continue. Read the resulting width before resolving tracks. Already
   fixed and indefinite offers bypass this fit step.
5. For stage 1 check `lc_column_item` and resolve metrics and tracks.
   Pass the normalized unbroken Block question handle to
   `lc_columns_request`. Give Block the assigned track width and an
   unbounded column-content offer. The request keeps Layout or Measure.
   Stage 4 awaits the Block answer.
6. For stage 2 drive `lc_intrinsic_step` with the four cursor words
   (checked, asked, remaining, spent) and the current child flags.
   On 0 continue, on 2 refuse the spanner, on 1 ask Block for intrinsic
   bounds ignoring own preferred size and bounds. On 3 pass the child
   and resolved metrics to `lc_columns_intrinsic` for the Finish reply.

[The factory example](oracle/consumer_factory.lsrk) drives a fitted
Measure through live solver turns. The vendored API's `la_layout_start`
selects only Block, Flex or Grid. Its `la_layout_reply` accepts child
asks only for solvers 0 through 2. Use the API frame and solver calls
for solver 5 dispatch and the fit ask. The API job example pushes the
created frame, then exercises polling, a Block ask, publication and Finish.

## Layout, finish and unwind

Allocate separate scratch arenas per active continuation. Keep them
through yields. `lc_frame_enter` takes the Block answer and starts the
canonical `LcFrame` at slot zero. Supply the style tree (parent then
root), metrics in [lc_load_frame](input.lsrk) order and the breadth-first
box projection starting at the returned fragment. Retain the graph
hold recorded in `refs` before the job releases its borrowed child.

At stage 5 grant one credit per `lc_frame_resume`. Keep the same
boxes, lines, runs, prior and new columns, open paths, pieces,
placements, scroll contributions and flows. Zero continues. One
requests a spanner and three requests positioned work. Supply the
layout child on the next call and five feedback words (box index, x,
y, end margin in the inline axis, end margin in the block axis).
For an invalid call the result is 0xffffffff. Codes 100 through 155
identify refusals and 999 denotes capacity failure.

Read the typed frame and appended ranges after each step. The graph
provider materializes pieces, records their IDs, and appends retained
holds to `refs`. Discard trial pieces after balancing probes. For
reuse call `lc_retained` on entry to phase 4 with the previous root
index and track dimensions. Process anchors with `lc_anchor`.
The frame's counters accumulate across steps.

Code 2 enters stage 6. Publish the placed graph children and root.
Each `lc_frame_release` with cancel false returns one hold to drop,
last first. Zero is valid and 0xffffffff ends the list. With no holds
left, `lc_frame_finish` transfers the caller's published root and
proof (1 through 3) in a Finish reply. Stage 7 is closed. The caller
owns the root until transfer. On refusal or unwind, drop any unpublished
root and drain with cancel true through stage 8 until 0xffffffff.
Then discard the per-question arenas. The provider never drops a graph
hold on the caller's behalf.
