# Stable K imports for 3D

Stage the files from [shared](shared/) by basename as sibling modules.
Import each record from the file that declares it. Keep the existing
[types.lsrk](types.lsrk) unchanged. A different layout requires a new
record name. The [shared checks](shared/check.sh) compile callers
against these imports separately from the combined native library.

## Model work

Import G3ModelWork, g3_model_work_new, g3_model_work_note and
g3_model_work_publish from [model_work.lsrk](shared/model_work.lsrk).

| Item | Contract |
|---|---|
| G3ModelWork | Two u64 fields, batches followed by visits. Keep one row per catalogue and one private row per pass. |
| g3_model_work_new() | Returns a zero row for a new catalogue or pass. A moving catalogue starts fresh. |
| g3_model_work_note(edit delta, event, count) | Requires event at most 1. Event 0 adds submitted batches, including a stand-in run. Event 1 adds visited owners. Count is u64. |
| g3_model_work_publish(edit work, delta, development) | Adds both counters only in a development build. The pass row remains unchanged. Both additions precede writes. |

The host can retain the generated value in a cell. K chooses the field,
accumulates the pass and decides whether to publish it. A failed pass
drops its private delta. Invalid event tags fail before any write.
See [the caller](shared/model_work_tests.lsrk) and [the Wasm boundary
check](shared/model_work.mjs).
