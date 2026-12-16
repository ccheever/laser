# Draw validation, pass order and post processing

Run ./check.sh to compare the checked batches, lighting requests,
viewport and pass selection with the pinned code. The original
depth key expression is exercised with both signs of zero, motion,
perspective and points behind the eye. The grid comparison checks
both the refusal and the successful integer rectangle. The test
matrix also checks decisions around the extracted Rust expressions.

K owns both words of lighting state including the pending receipt.
For indexing K checks the span before the caller consults the reach
index. K then checks the signed base with unsigned magnitudes, so
i32::MIN has a representable absolute value. The host supplies typed
records and drives the callbacks in schedule order. The combined
adapter installs these changes on top of the existing device,
producer and schedule changes. See coverage.csv for residual work.

## Interface and ownership

The table covers the public surface of the five modules. Entries marked
planned describe the next integration boundary. All renderer calls borrow
the current seat. A slot id alone never authorizes a draw.

| Rust surface | K boundary | Owner and lifetime |
|---|---|---|
| Batch, new, counted, range, base_vertex, keys | RcBatch, planned rc_batch_new and rc_batch_edit | Producer owns the value, including pipeline, counted pair, geometry, range, base and key interval. The typed GeometryId retains its issuing renderer and producer. |
| Batch::eq, Eq | planned rc_batch_equal | Compare all value fields including provenance. Ignore the function pointer. |
| Pass, name, target, post, reads | RcPass.scheduled, RcScheduledPass, planned rc_pass_reads | Frame lends one scheduled row and its read names for the producer call. |
| Pass::records, view_id, view_pixels, view | RcPass.scope, view_id, width, height and store length | Store owns scoped counts. The drawing view can differ from the scope. |
| Pass::draw | rc_batch_source, rc_batch_shape, rc_batch_extent, rc_batch_reach, planned rc_pass_draw | Store owns reach and clip rows. Frame publishes only validated RcCheckedBatch rows. Counted draws require the producer hook. |
| Renderer::unlight, unlit | rc_lit operations 1 and 3, rc_lit_message | Renderer owns the mask and first pending refusal. Consumption clears only the receipt. |
| Renderer::frame_lit_scheduled | rc_merge_depth, planned rc_phases_plan | Frame lends producer-fitted cameras and tiles. It owns the schedule and GPU commands. |
| Renderer::view_matrix, pass_target_view | values view math and device texture lookup | Seat and GPU retain the validated camera and live named handles. Rust resolves both loans. |
| Renderer::check_view_pixels, pixel_view | rc_pixel_grid, rc_pixel_option, planned rc_pixel_prepare | The pixel runtime owns one configuration per view. A refused update must leave the old grid and epoch intact. |
| Renderer::pixel_view_comparisons, pixel_view_probes | planned pixel lookup counters | Development counters belong to the pixel runtime. A view without a grid skips lookup. |
| post.rs (crate-private) | rc_post_variant, rc_post_inspect, rc_post_retire, rc_post_sweep, planned rc_post_schedule | Seat owns the installed schedule, renderer owns pending retirements. The host restores a borrowed schedule on unwind. |

The inherited oracle contains 156 Rust vector lines, 45 extraction lines,
102 K replay lines, 76 benchmark lines and 154 adapter lines. These are
scaffolding. The ledger uses the shared inventory convention of including
each terminal empty row (4,728 rows across 4,719 physical lines).
