# exact-web-motion

Experimental numeric web interface at Exact3 fa6a2bcc. Shipping Rust stays in
place. The table defines the intended interface. See coverage.csv for evidence.

## Interface and ownership

The K dispatcher wm_call takes one request, mutable session storage and a
private reply buffer. Names below are operations with the wm_ prefix omitted.
The caller lends storage to one session. K lays out the tables, allocates and
retires slots, checks input, chooses the next state and publishes reply lengths.
No input view survives return. On a space request the host supplies the requested
storage and retries. Discard unpublished work on trap. The wasm adapter holds
addresses and executes the memory requests. The Rust test adapter translates
types and presents the original signatures.

| Rust public items | K operation or value and owner |
|---|---|
| TARGETS | property order in observe and lower, Translate through Opacity |
| Motion, Motion::new, Default::default | init, one lowered engine and gesture runtime per session |
| transitions | transitions, K replaces the row and tracks newly enabled translate |
| observe, observe_with_cause | observe, K advances time and consumes the velocity opportunity once |
| height, retire_height, remove | height, unheight, remove, K retires holds and playback with the slot |
| set_visible, is_visible, set_still, is_still | visibility by node and session stillness in K |
| register_gesture_program, register_gesture_dsl | register, dsl, K owns program IDs, declarations and validation |
| remove_gesture_program, gesture_cancel_node | unregister, detach, runtime cancels holds and publishes ordered events |
| gesture_touch_action | action, intersection of runtime programs |
| gesture_pointer, gesture_advance, gesture_next_deadline | pointer, advance, deadline, runtime owns contacts and timers, web owner invalidates playback |
| begin, update, begin_pair, update_pair | begin, update, pair_begin, pair_update, K checks the live serials before writes |
| track, measured, end, live, held | track, measured, end, held, K stores fits and retires only accepted releases |
| settle_time, lower | settle, lower, K owns ordered frame output, played descriptors and cancellation |
| pan_sample, pan_release | pan_sample, pan_release, one consuming contact per session |
| codec, MAX_F64_IN, MAX_SAFE_JS_INT | codec.lsrk, WM_MAX_F64_IN, WM_MAX_SAFE_JS_INT |
| TAG_LIFECYCLE, TAG_PRESENT, TAG_HAPTIC, TAG_COMMIT | K event tags 1 through 4 |
| STATUS_ACCEPTED, STATUS_HAS_EVENTS, STATUS_RELEASED | K status bits 1, 2 and 4 |
| node_from_f64, decode_hit_chain | node_from_f64, decode_hit_chain, K checks every ID before publication |
| property_from_u32, property_to_f64, commit_direction_from_u32, pointer_phase_from_u32 | property, property_code, direction, phase, K maps wire codes to motion ordinals |
| event_kind_to_f64, haptic_kind_to_f64, touch_action_to_u32 | event_kind, haptic_kind, touch_action, K emits wire codes |
| encode_program_events, status_bitmask | encode, status, K owns framing, lengths and release detection |
| m_in, m_out, m_scratch, m_in_f64, m_gp_events, m_gp_events_out | ABI buffers, K allocates disjoint text, hit, spring, event and scratch ranges |
| m_transitions, m_observe, m_observe_cause, m_set_visible, m_set_still, m_height, m_unheight, m_remove | ABI dispatch to corresponding Motion operations |
| m_begin, m_pair_begin, m_pair_update, m_update, m_end, m_measured, m_track, m_held | ABI hold dispatch with K scratch publication and release mode |
| m_lower, m_settle, m_gesture, m_pan_sample, m_pan_release | ABI lower, settle, thresholds and consuming pan |
| m_gp_register_dsl, m_gp_register_swipe, m_gp_register_detents, m_gp_register_photo_transform, m_gp_register_photo_drag | ABI register and dsl with K validation and first ID projection |
| m_gp_cancel_pointer, m_gp_remove, m_gp_touch_action, m_gp_pointer, m_gp_advance, m_gp_next_deadline, m_gp_cancel_node | ABI gesture dispatch, K owns event replacement, refusal and status |

## Checks

Set LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR and RUST_TREE
to the compiler, checker, caches and Exact3 source. Run ./check.sh here.
Run ./check.sh bench for the six-sample pan release from tests.rs. Alternate
optimized implementations after warmup, compare output bits on every pair
and retain raw samples, a repeated Rust control and memory measurements.
