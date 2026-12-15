// IMPORTS
use super::dsl::relation_error;
use laser_motion as k;
mod step;
// ROWS
// REASONS
pub(crate) fn event(r: &[u64]) -> GestureEvent {
    use GestureEventKind::*;
    let f = |i: usize| f64::from_bits(r[i]);
    let (x, y) = (f(5), f(6));
    let payload = match r[4] {
        0 => GesturePayload::Tap {
            x,
            y,
            taps: f(7) as u8,
        },
        1 => GesturePayload::LongPress {
            x,
            y,
            duration_s: f(7),
        },
        2 => GesturePayload::Pan {
            x,
            y,
            translation: [f(7), f(8)],
            velocity: [f(9), f(10)],
            pointers: r[11] as u8,
        },
        3 => GesturePayload::Pinch {
            focal: [x, y],
            scale: f(7),
            scale_velocity: f(8),
        },
        4 => GesturePayload::Rotate {
            focal: [x, y],
            rotation_rad: f(7),
            angular_velocity_rad_s: f(8),
        },
        _ => unreachable!(),
    };
    GestureEvent {
        gesture_id: GestureId(r[0] as u32),
        node: r[1],
        kind: [Began, Changed, Ended, Cancelled][r[2] as usize],
        time_s: f(3),
        payload,
    }
}
pub(crate) fn arena_error(code: u32) -> GestureError {
    match code {
        401..=406 => GestureError::InvalidSample(SAMPLE_REASONS[code as usize - 401]),
        306 => GestureError::ContactLimitExceeded,
        _ => relation_error(code),
    }
}
/// Storage for the K gesture arena.
#[derive(Debug, Clone)]
pub struct GestureArena {
    words: Vec<u64>,
}
impl Default for GestureArena {
    fn default() -> Self {
        Self::new()
    }
}
impl GestureArena {
    /// Allocate an arena.
    pub fn new() -> Self {
        let mut words = vec![0; k::motion_gesture_arena_new(&mut []).unwrap() as usize];
        assert_eq!(k::motion_gesture_arena_new(&mut words).unwrap(), 0);
        Self { words }
    }
    fn apply(&mut self, op: u32, args: &[u64]) -> Result<Vec<GestureEvent>, GestureError> {
        let cap = k::motion_arena_reserve(&self.words, op, args).unwrap();
        let count = k::motion_arena_event_capacity(&self.words, op, args).unwrap();
        assert!(cap.first != u32::MAX && count != u32::MAX);
        self.words.resize(cap.first as usize, 0);
        let mut scratch = vec![0.; cap.count as usize];
        let mut ev = vec![0; count as usize];
        let code = k::motion_arena_apply(&mut self.words, op, args, &mut scratch, &mut ev).unwrap();
        self.words.truncate(self.words[0] as usize);
        if code != 0 {
            return Err(arena_error(code));
        }
        Ok(ev[..self.words[8] as usize]
            .chunks_exact(12)
            .map(event)
            .collect())
    }
    fn registration(
        &mut self,
        op: u32,
        node: u64,
        spec: GestureSpec,
        p: ScrollPolicy,
        clipped: bool,
    ) -> Result<u64, GestureError> {
        let mut args = vec![node, p as u64, clipped as u64];
        args.extend(spec.row().map(f64::to_bits));
        self.apply(op, &args)?;
        Ok(self.words[9])
    }
    /// Register one recognizer.
    pub fn register(
        &mut self,
        node: u64,
        spec: GestureSpec,
        p: ScrollPolicy,
    ) -> Result<GestureId, GestureError> {
        self.registration(1, node, spec, p, false)
            .map(|id| GestureId(id as u32))
    }
    pub(super) fn register_photo_pair(
        &mut self,
        node: u64,
        pan: GestureSpec,
        p: ScrollPolicy,
        clipped: bool,
    ) -> Result<(GestureId, GestureId, Option<GestureId>), GestureError> {
        let pair = self.registration(2, node, pan, p, clipped)?;
        let last = GestureId(self.words[1] as u32);
        let pinch = GestureId((pair >> 32) as u32);
        Ok((
            GestureId(pair as u32),
            pinch,
            (last != pinch).then_some(last),
        ))
    }
    /// Unregister a recognizer.
    pub fn unregister(&mut self, id: GestureId, now: f64) -> Vec<GestureEvent> {
        self.apply(3, &[id.0 as u64, now.to_bits()]).unwrap()
    }
    /// Register a relationship.
    pub fn add_relation(&mut self, rel: Relation) -> Result<(), GestureError> {
        self.apply(4, &rel_row(rel)).map(|_| ())
    }
    /// Change participation of a node.
    pub fn set_node_enabled(&mut self, node: u64, enabled: bool) -> Vec<GestureEvent> {
        self.apply(5, &[node, enabled as u64]).unwrap()
    }
    /// Retire registrations on this node.
    pub fn detach_node(&mut self, node: u64) -> Vec<GestureEvent> {
        self.apply(6, &[node]).unwrap()
    }
    /// Interrupt all tracking.
    pub fn interrupt_all(&mut self, t: f64) -> Result<Vec<GestureEvent>, GestureError> {
        self.apply(7, &[t.to_bits()])
    }
    /// Advance the clock.
    pub fn advance(&mut self, t: f64) -> Result<Vec<GestureEvent>, GestureError> {
        self.apply(8, &[t.to_bits()])
    }
    /// Active pointer count.
    pub fn active_contact_count(&self) -> usize {
        k::motion_gesture_arena_active_contact_count(&self.words).unwrap() as usize
    }
    /// Active recognizer query.
    pub fn is_active(&self, id: GestureId) -> bool {
        k::motion_gesture_arena_is_active(&self.words, id.0).unwrap()
    }
    /// Current time.
    pub fn now(&self) -> f64 {
        k::motion_gesture_arena_now(&self.words).unwrap()
    }
    /// Earliest pending deadline.
    pub fn next_deadline(&self) -> Option<f64> {
        let t = k::motion_gesture_arena_next_deadline(&self.words).unwrap();
        (t != u64::MAX).then(|| f64::from_bits(t))
    }
    /// Scroll policy.
    pub fn scroll_arbitration(&self, id: GestureId, axes: ScrollAxes) -> Option<ScrollDecision> {
        let bits =
            k::motion_gesture_arena_scroll_arbitration(&self.words, id.0, axes as u32).unwrap();
        (bits != 8).then_some(ScrollDecision {
            allow_simultaneous: bits & 1 != 0,
            require_scroll_failure: bits & 2 != 0,
            block_scroll_intercept: bits & 4 != 0,
        })
    }
    /// Touch permissions.
    pub fn touch_action_for_node(&self, node: u64) -> TouchAction {
        TouchAction::from_bits(
            k::motion_gesture_arena_touch_action_for_node(&self.words, node).unwrap(),
        )
    }
}
