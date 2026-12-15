// DECLARATIONS
use laser_motion as k;
// ROWS
// REASONS
/// Scalar transfer.
pub fn rubber_band(x: f64, l: f64, h: f64, r: f64) -> f64 {
    k::motion_gesture_program_rubber_band(x, l, h, r).unwrap()
}
/// Scalar inverse.
pub fn rubber_band_inv(x: f64, l: f64, h: f64, r: f64) -> f64 {
    k::motion_gesture_program_rubber_band_inv(x, l, h, r).unwrap()
}
/// Scale transfer.
pub fn scale_rubber_band(x: f64, l: f64, h: f64, r: f64) -> f64 {
    k::motion_gesture_program_scale_rubber_band(x, l, h, r).unwrap()
}
/// Scale inverse.
pub fn scale_rubber_band_inv(x: f64, l: f64, h: f64, r: f64) -> f64 {
    k::motion_gesture_program_scale_rubber_band_inv(x, l, h, r).unwrap()
}
impl RangeMap {
    /// Interpolate a companion.
    pub fn eval(self, x: f64) -> f64 {
        k::motion_range_map_eval(&map_row(self), x).unwrap()
    }
}
pub(crate) fn scroll_from_tag(n: usize) -> ScrollPolicy {
    use ScrollPolicy::*;
    [
        YieldToScroll,
        BlockScroll,
        SimultaneousWithScroll,
        DirectionalLock,
        HandoffScroll,
    ][n]
}
// Decode a K-constructed program (swipe, sheet, height drag or photo).
pub(crate) fn unpack_program(a: &[f64], d: Vec<f64>, h: &[f64]) -> GestureProgram {
    let node = k::motion_gesture_program_node(a).unwrap();
    let scroll = scroll_from_tag(a[4] as usize);
    let spring = (a[21] != 0.).then_some(SpringConfig {
        stiffness: a[22],
        damping: a[23],
        mass: a[24],
    });
    if a[0] == 1. {
        return GestureProgram::TransformPair(TransformProgram {
            node,
            center: [a[1], a[2]],
            min_scale: a[6],
            max_scale: a[7],
            scale_resistance: a[8],
            pan_bounds: None,
            spring,
            scroll,
        });
    }
    let opt = |j: usize| (a[j] != 0.).then_some(a[j + 1]);
    let bounds = TransferBounds::RubberBand {
        min: a[6],
        max: a[7],
        resistance: a[8],
        hard_min: opt(9),
        hard_max: opt(11),
    };
    let release = match a[13] as u32 {
        1 => ReleaseRule::SnapDetents {
            detents: d,
            projection_tau_s: a[14],
        },
        2 => ReleaseRule::CommitThreshold {
            threshold: a[15],
            direction: [
                CommitDirection::Positive,
                CommitDirection::Negative,
                CommitDirection::Either,
            ][a[16] as usize],
            projection_tau_s: a[14],
            committed_target: opt(17),
            rest_target: opt(19),
        },
        _ => unreachable!(),
    };
    let haptics = h
        .chunks_exact(4)
        .map(|t| HapticThreshold {
            value: t[0],
            kind: [
                HapticKind::Selection,
                HapticKind::ImpactLight,
                HapticKind::ImpactMedium,
                HapticKind::Commit,
            ][t[1] as usize],
            hysteresis: t[2],
            direction: [
                CrossingDirection::Rising,
                CrossingDirection::Falling,
                CrossingDirection::Both,
            ][t[3] as usize],
        })
        .collect();
    GestureProgram::Single(SingleProgram {
        node,
        property: Property::from_slot(a[1] as u32),
        channel: [InputChannel::PanX, InputChannel::PanY][a[2] as usize],
        input_scale: a[3],
        bounds,
        release,
        spring,
        haptics,
        companions: Vec::new(),
        initial_value: None,
        scroll,
    })
}
impl GestureProgram {
    /// Primary node.
    pub fn node(&self) -> u64 {
        k::motion_gesture_program_node(&program_rows(self).0).unwrap()
    }
    /// Copy with a new primary node.
    pub fn with_node(&self, node: u64) -> Self {
        let mut a = program_rows(self).0;
        k::motion_gesture_program_with_node(&mut a, node).unwrap();
        let new = k::motion_gesture_program_node(&a).unwrap();
        let mut copy = self.clone();
        match &mut copy {
            Self::Single(p) => p.node = new,
            Self::TransformPair(p) => p.node = new,
        }
        copy
    }
    /// Construct a swipe.
    pub fn swipe(
        node: u64,
        direction: CommitDirection,
        knee: f64,
        resistance: f64,
        target: Option<f64>,
    ) -> Self {
        let (mut a, mut h) = ([0.; 38], [0.; 8]);
        let n = k::motion_gesture_program_swipe(
            node,
            direction as u32,
            knee,
            resistance,
            target.is_some(),
            target.unwrap_or_default(),
            &mut a,
            &mut h,
        )
        .unwrap();
        unpack_program(&a, vec![], &h[..n as usize])
    }
    /// Construct a default swipe.
    pub fn default_swipe(node: u64, direction: CommitDirection) -> Self {
        let (mut a, mut h) = ([0.; 38], [0.; 8]);
        let n = k::motion_gesture_program_default_swipe(node, direction as u32, &mut a, &mut h)
            .unwrap();
        unpack_program(&a, vec![], &h[..n as usize])
    }
    /// Construct a sheet.
    pub fn sheet_detents(node: u64, property: Property, d: Vec<f64>, r: f64) -> Self {
        let (mut a, mut h) = ([0.; 38], vec![0.; 4 * d.len()]);
        let n =
            k::motion_gesture_program_sheet_detents(node, property as u32, &d, r, &mut a, &mut h)
                .unwrap();
        unpack_program(&a, d, &h[..n as usize])
    }
    /// Construct a height drag.
    pub fn height_drag(node: u64, low: f64, high: f64, d: Vec<f64>) -> Self {
        let (mut a, mut h) = ([0.; 38], vec![0.; 4 * d.len()]);
        let n = k::motion_gesture_program_height_drag(node, low, high, &d, &mut a, &mut h).unwrap();
        unpack_program(&a, d, &h[..n as usize])
    }
    /// Construct a paired transform.
    pub fn photo_transform(node: u64, center: [f64; 2], low: f64, high: f64) -> Self {
        let mut a = [0.; 38];
        k::motion_gesture_program_photo_transform(node, center[0], center[1], low, high, &mut a)
            .unwrap();
        unpack_program(&a, vec![], &[])
    }
    /// Validate all spans.
    pub fn validate(&self) -> Result<(), GestureError> {
        let (a, d, h, c) = program_rows(self);
        match k::motion_gesture_program_validate(&a, d, &h, &c).unwrap() {
            0 => Ok(()),
            n => Err(GestureError::InvalidSpec(PROGRAM_REASONS[n as usize - 1])),
        }
    }
}
pub(crate) fn domain_floors(p: Property) -> (Option<f64>, Option<f64>) {
    let f = k::motion_program_floors(p as u32).unwrap();
    ((f.x != 0.).then_some(f.y), (f.z != 0.).then_some(f.w))
}
pub(crate) fn eval_scalar_bounds(
    caught: f64,
    origin: f64,
    delta: f64,
    bounds: TransferBounds,
    p: Property,
    l: &mut f64,
    h: &mut f64,
) -> f64 {
    let v =
        k::motion_program_eval_bounds(caught, origin, delta, &bound_row(bounds), p as u32, *l, *h)
            .unwrap();
    *l = v.y;
    *h = v.z;
    v.x
}
pub(crate) fn clamp_velocity(v: Value) -> Value {
    k::motion_program_velocity(
        Property::Translate as u32,
        InputChannel::PanXY as u32,
        v.x,
        v.y,
    )
    .unwrap()
    .into()
}
pub(crate) fn mask_and_clamp_velocity(p: Property, ch: InputChannel, v: Value) -> Value {
    k::motion_program_velocity(p as u32, ch as u32, v.x, v.y)
        .unwrap()
        .into()
}
pub(crate) fn select_detent(x: f64, v: f64, t: f64, d: &[f64]) -> f64 {
    k::motion_program_detent(x, v, t, d).unwrap()
}
