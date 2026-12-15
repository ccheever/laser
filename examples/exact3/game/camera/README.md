# Camera rigs

Experimental port of exact-game-camera. The Rust test interface stays intact.
The K interface below is the implementation plan. See coverage.csv for what
has evidence. Build order follows the game experiment because signatures use
nested records containing floats.

## State and public interface

Each view owns its rig. The host lends independent word storage and opaque
game objects to each instance. K alone changes camera state. Commands enter
cam_call and either finish, refuse with a code and arguments or request a
host action. A request resumes with the result of that action. The host
keeps arbitrary Rust trait objects, component access and WorldInstance tokens
alive across calls. Cloning copies the K value and clones each owned callback
or child. A cut resets history before the next publication. A trap discards
unpublished work. There is no clock, device or filesystem input to a rig.

| Rust surface | K counterpart | Owner |
|---|---|---|
| safe_rect | cam_safe_rect | Caller owns the returned GcRect |
| look_rotation | cam_look | Caller owns the GMQuat |
| Rig, RigTick, Shot reexports | cam_call, CamTick, CamShot | Core supplies geometry, world and tick. K computes the shot |
| All six Rig implementations of step, reframe, reframe_shot, cut, clone_rig and Clone | cam_call commands step, project, project with previous, cut and value copy | Each instance owns motion and the last projection. Child slots own framed shots |
| Bounds, min, max, new | CamBounds and cam_bounds | Checked value copied into Follow |
| Follow, new, offset, rotation, look_from, dead_zone, half_life, look_ahead, bounds | cam_follow and cam_config commands of those names | Follow owns target binding, lens, limits, focus, tracking, velocity and previous point |
| Clearance, clear, clone_clearance, closure implementation, Box clone | cam_orbit clearance request and callback clone | Orbit owns the callback. Game supplies the fraction |
| Orbit, new, pivot_offset, distance, aim_half_life, pitch_limits, clearance, distance_half_lives | cam_orbit and cam_config | Orbit owns pivot binding, aim, limits, sweep cache and displayed arm |
| Frame, new, rotation, margin, limits, half_life, outside_count, targets_read, reset_work | cam_frame and cam_config | Frame owns sample validity, retained positions, fit, lag, displayed projection and counters |
| Shake, new, max, max_translation, max_rotation, frequency, inner, inner_mut | cam_shake, cam_config and child slot zero | Shake owns one child, noise parameters and trauma sample. The host lends the typed child |
| Blend, of, between, blend_to, cut_to, is_blending, elapse_to | cam_blend and cam_config | Blend owns the source and destination slots, interruption, curve and elapsed count |
| Director, new, blend, cut_on_switch, live, is_blending, blend_nodes, rig_mut, elapse_to | cam_director and cam_config | Director owns indexed children, active index and one transition including a fixed source across interruption |
| seeded on each rig and CameraFault | cam_config fault tag, declaration order starting at one | Instance local, except deliberately shared test motion and clearance |
| CameraFault variants IgnoreDeadZone, BoundsOnCenter, BoundsUnrotated, IgnoreClearance, ClearanceWrongSegment, FrameWholeView, FrameBreaksLimit, FrameWalksTwice, FrameSkipsUnchanged | tags 1–9 | Follow, Orbit and Frame |
| StatefulShake, ShakeEmptyStepsInner, ShakeEmptySkipsCut, BlendLongArc, BlendSkipsFrom, BlendInterruptDropsRunning, ZeroBlendSkipsReset, CutSkipsReset | tags 10–17 | Shake, Blend and reset paths |
| CloneSharesMotion, CloneSharesClearance, DirectorSkipsInactive, DirectorStickyCut, DirectorNestsBlends, DirectorSwitchJumps, DropCut, DropMoving, SnapBelowResolution, StepPastAim | tags 18–27 | Copy, selection, shot publication and smoothing |

## Measurement plan

Run ./check.sh with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR,
RUST_TREE and the pinned toolchain environment. Use ./check.sh bench for
the 600-tick digest. Compare the same optimized script including setup,
stepping and hashing. Alternate process order, retain elapsed times and peak
resident memory per pair, and check digest equality. This is a shared-host
baseline only. Shipping Rust remains in place.
The first integrated adapter has 873 Rust lines plus shared packing. The observer and mutation audit are still in progress.
