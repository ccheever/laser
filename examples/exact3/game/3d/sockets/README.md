# Named attachments

The socket session lives alongside the animation session. Owner keys
include the optional view and the complete entity or instance key. The
session retains names as UTF-8 and copies poses by value. A matrix loan
ends with the renderer, report or light callback. The parent palette
retains sampled node rows.

| Rust boundary | K operations and ownership |
|---|---|
| AtJoint::new, offset, in_view and socket_list | g3_at_joint_* builds G3AtJoint with a world scope, then applies the requested view and pose. The component store owns the name and offset until removal. |
| Solids::socket_models | g3_animation_setup checks lamp order. g3_animation_build reserves shared slots and rows. The returned session owns both host and child data. |
| Socket motion and changes | g3_socket_sync chooses edge, pose, model and queue updates. G3Host retains a sorted child set and the last two poses. G3Socket retains the resolved node, sample key, matrix and refusal. Retire an empty host and its pending work together. |
| Frame, light, report and refusals | g3_socket_frame drains visible work, preserves other views and schedules resets and writes. g3_socket_evaluate resolves the name and composes the host, node and offset. Hidden, unattached and visible are distinct results. G3SocketView owns reset and dirty sets until forget. |
| Shader, draw flags and upload | g3_socket_shader expands the four vertex entries. g3_socket_words controls bit 29. g3_socket_encode writes a complete 64-byte row, with distinct live, hidden and reset flags. The renderer consumes writes to binding 14. |
| socket_lamps_wasm | The browser example borrows the same attachment and lighting sessions. The GPU wire encoder owns the returned frame stream. |

## Checking the boundary

`check.sh` compiles the Rust attachment helper, scheduler, shader and
report bodies in scratch. The comparison includes 96 schedules, 18
projected boxes and 128 pose changes. The native adapter also runs all
seven socket test modules, including their ignored cases, and a client
of the three actual light frames. The shader is assembled into a
private buffer before publication. Failed capacity checks publish no
shader or partial stream.

## Shared palette loans

Both the motion and draw paths read active slots with g3_playing_find.
The palette owner lends its [index](../shared/playing_slots.lsrk)
and live rows for the duration of the query. The same session lends
its [work record](../shared/animation_work.lsrk) for candidates,
visits, resolutions, compositions and writes. At the end of the frame
g3_motion_retained replaces the two live sizes and the queue gauge.
