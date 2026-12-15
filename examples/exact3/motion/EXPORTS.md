# Shared motion API

Copy the relevant K sibling unchanged into the importing directory. The
names, field order and field types below are stable. A future layout
change gets a new record. No other crate owns these declarations.

## Timeline rows

Import [timeline_rows.lsrk](shared/timeline_rows.lsrk). An engine has one
independent table each for source axes, scroll offsets and bindings.
Start each with an empty or zeroed word slice. Keep the contents opaque.

| Public item | Contract |
| --- | --- |
| `MotionTimelineRow` | `node: u64, source: u64, kind: u32, axis: bool, a: f64, b: f64` |
| `MotionTimelineEdit` | `code: u32, index: u32` |
| `timeline_row` | Construct a row. Binding kinds 0, 1, 2 and 3 mean drag, scroll, inactive and missing. The last two fields hold offsets or range endpoints. |
| `timeline_count` | Return the live count or UINT32_MAX for a malformed header. |
| `timeline_find` | Find the declaration index by node, returning UINT32_MAX on miss or malformed header. |
| `timeline_at` | Read a live index below the count. The function checks physical capacity. |
| `timeline_update` | Insert or replace if present, otherwise remove. This edits the backing slice. |

Codes 0, 1, 2 and 3 mean unchanged, replaced, appended and removed.
For 1 through 3 the index identifies the affected row. For code 4 extend
the allocation to the returned word count, preserve old words, zero the
extension and retry. UINT32_MAX on a retry signals invalid storage or
exhaustion. A retry leaves the table unchanged. Replacement keeps the
index. Removal moves later rows down and clears the retired tail.
[Tests](shared/test_timeline_rows.lsrk) exercise a sibling import.
