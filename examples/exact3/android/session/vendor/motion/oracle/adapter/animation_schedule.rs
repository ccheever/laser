//! Sampling deadline adapter.
use super::{k, optional, Animation, Property, Value};

impl Animation {
    /// Time of the next change, if any.
    pub fn next_change(&self, t: f64, p: Property, under: Value, dark: bool) -> Option<f64> {
        let rows = self.rows();
        let track = rows.track(p, under, dark);
        optional(k::motion_animation_next_change(&self.header(), t, &track, &rows.curves).unwrap())
    }
}
