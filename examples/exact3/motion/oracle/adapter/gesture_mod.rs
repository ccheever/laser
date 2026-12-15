//! Gesture API and K displacement mapping.
// DECLARATIONS
/// Swipe presentation from a captured value and current displacement.
pub fn swipe_displacement(base: f64, delta: f64) -> f64 {
    laser_motion::motion_gesture_swipe_displacement(base, delta).unwrap()
}
