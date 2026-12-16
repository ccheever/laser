# Dependencies on other crates

| Type | Owner | K interface | Waiting rows | Lines | Availability |
| --- | --- | --- | --- | ---: | --- |
| `OutOfFlow` | exact-layout (layout/api) | `LaOutOfFlow` and the 17-word flow projection | layout/flex/src/layout.rs, layout/flex/src/layout/cold.rs | 2,064 | [Record](vendor/layout/api/shared.lsrk) and [projection](vendor/layout/api/projection.lsrk) vendored. The record contains optional fields with boolean presence bits. |
| `BoxChildren` | exact-layout (layout/api) | Ordinary and measured child cursors | layout/flex/src/lib.rs | 287 | [la_box_children_new and la_box_children_measured](vendor/layout/api/tree/children.lsrk) vendored. |

Only the flex queue and the choice of factory belong to this crate.
The rows overlap the counts in [SEAMS.tsv](SEAMS.tsv).

Both requests are satisfied. The owner describes the [cursor
interface](../api/EXPORTS.md#child-cursors-for-layoutgrid-and-layoutflex)
and [flow projection](../api/EXPORTS.md#outofflow-for-layoutflex).
The integrated build uses the owner's original index and generation
and both presence bits. No extra lines are waiting on another crate.
