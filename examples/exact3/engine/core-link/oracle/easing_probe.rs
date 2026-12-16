pub fn ease_test(tag: u32, points: [u64; 4]) -> Option<[u32; 5]> {
    use super::super::paint::AnimEasing as A;
    use exact_motion::Easing as E;
    let [x1, y1, x2, y2] = points.map(f64::from_bits);
    let input = match tag {
        0 => E::Linear,
        1 => E::Ease,
        2 => E::EaseIn,
        3 => E::EaseOut,
        4 => E::EaseInOut,
        5 => E::CubicBezier { x1, y1, x2, y2 },
        6 => E::Steps {
            count: 1,
            position: Default::default(),
        },
        _ => E::PiecewiseLinear(Vec::new()),
    };
    let n = match convert_easing(&input)? {
        A::Linear => 0,
        A::Ease => 1,
        A::EaseIn => 2,
        A::EaseOut => 3,
        A::EaseInOut => 4,
        A::CubicBezier([a, b, c, d]) => return Some([5, a, b, c, d]),
    };
    Some([n, 0, 0, 0, 0])
}
