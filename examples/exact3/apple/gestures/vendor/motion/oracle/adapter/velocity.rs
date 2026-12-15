//! Pointer velocity via the K-owned inline tracker.
use crate::property::Value;
use laser_motion as k;

/// Window in seconds.
pub const WINDOW: f64 = 0.1;

/// Opaque history of pointer samples.
#[derive(Debug, Clone)]
pub struct VelocityTracker(k::MotionVelocityTracker);

impl Default for VelocityTracker {
    fn default() -> Self {
        Self::new()
    }
}

impl VelocityTracker {
    /// Empty tracker.
    pub fn new() -> Self {
        Self(k::motion_velocity_tracker_new().unwrap())
    }

    /// Forget the history.
    pub fn reset(&mut self) {
        self.0 = k::motion_velocity_tracker_reset(&self.0).unwrap();
    }

    /// Submit a pointer sample.
    pub fn push(&mut self, time: f64, v: Value) {
        let Value { x, y, z, w, oklab } = v;
        self.0 =
            k::motion_velocity_tracker_push(&self.0, time, &k::MotionValue { x, y, z, w, oklab })
                .unwrap();
    }

    /// Velocity in units per second.
    pub fn estimate(&self, now: f64) -> Value {
        let k::MotionValue { x, y, z, w, oklab } =
            k::motion_velocity_tracker_estimate(&self.0, now).unwrap();
        Value { x, y, z, w, oklab }
    }
}
