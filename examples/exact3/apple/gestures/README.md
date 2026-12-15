# Apple gesture session

This group covers apple/src/gestures.rs at the Exact3 pin. The public
interface below is the implementation plan. See coverage.csv and
evidence.json for the portion verified. All names in the K column carry
the prefix `apple_gesture_` except types and constants. A C entry with
the prefix `exact_gesture_` shares the operation named for its suffix.

| Rust interface, including C suffix | K operation or type | Publication and release |
|---|---|---|
| SCROLL_ALLOW_SIMULTANEOUS, SCROLL_REQUIRE_FAILURE, SCROLL_BLOCK_INTERCEPT | APPLE_GESTURE_SCROLL_ALLOW_SIMULTANEOUS, APPLE_GESTURE_SCROLL_REQUIRE_FAILURE, APPLE_GESTURE_SCROLL_BLOCK_INTERCEPT | Static bits 1, 2, 4 |
| BRIDGE_STATE_POSSIBLE, BRIDGE_STATE_BEGAN, BRIDGE_STATE_CHANGED, BRIDGE_STATE_ENDED, BRIDGE_STATE_CANCELLED | APPLE_GESTURE_BRIDGE_STATE_POSSIBLE, APPLE_GESTURE_BRIDGE_STATE_BEGAN, APPLE_GESTURE_BRIDGE_STATE_CHANGED, APPLE_GESTURE_BRIDGE_STATE_ENDED, APPLE_GESTURE_BRIDGE_STATE_CANCELLED | Static states 0 through 4 |
| AppleGestureSession, Default::default, new, session_create, session_free | AppleGesture, session_create, session_free | One exclusive owner of the iOS motion runtime, engine, last batch and two queues. Free releases all five |
| observe, observe_when_idle, observe_style | observe, observe_when_idle, observe_style | Engine publishes successful observations and frames. Height needs a height program for style updates |
| register_dsl, primary_gesture_id | register_dsl, primary_gesture_id | Runtime owns bindings. Return program IDs to Rust and the first primary gesture ID to C |
| sample_transform, handoff_bounds | sample_transform, handoff_bounds | Caller owns six samples or the two bounds |
| scroll_arbitration | scroll_arbitration | Arena lends its decision |
| step_pointer, advance, next_deadline | step_pointer, advance, next_deadline | Borrow hits on down. A successful batch replaces last events. Last lifecycle wins |
| remove, detach_node | remove, detach_node | Unregister cancels holds. Detach also removes engine slots and purges both pending queues for that node before publishing cancellation |
| last_events | last_events | Borrow until the next batch or free |
| take_haptics, take_commits, ExactGestureCommitEmit | take_haptics, take_commits, commit | Independent FIFO drains. C takes a haptic prefix and consumes the entire commit queue even without an emitter. Payload expires at callback return |
| reorder_sync_snapshot, ExactReorderHandleEmit | reorder_sync_snapshot, handle | Snapshot lends AppleReorderRow and ID bytes. Stage UTF-8, lists, stable logical order and handles before publishing to the runtime |
| ExactReorderListQuery, reorder_refresh | viewport, reorder_refresh | Borrow nine geometry components per callback. Failed refresh can cancel a touch |
| reorder_step_pointer, reorder_cancel, reorder_reject_hold | reorder_step_pointer, reorder_cancel, reorder_reject_hold | Runtime owns armed, drag, hold and settling states |
| reorder_autoscroll, reorder_lifted | reorder_autoscroll, reorder_lifted | Caller owns hint and overlay output buffers |
| reorder_sibling_offsets, ExactReorderOffsetEmit | reorder_sibling_offsets | Emit one borrowed offset per active row |
| reorder_available_actions, ExactReorderTargetEmit, reorder_step_action | reorder_available_actions, reorder_step_action | Borrow target IDs during callback. An accepted action queues a commit |

The host converts physical pointers, lends backing allocations, projects
typed motion requests and invokes callbacks. No global session registry.
Run `./check.sh` with the tool environment in PORTING.md and RUST_TREE
pointing at the pinned workspace. Use `./check.sh bench` for paired samples.
