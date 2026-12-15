mod linux;

fn main() {
    let mut diff = [0usize; 3];
    let mut ulps = [0; 3];
    let mut state = 0x64be31u32;
    let mut draw = || {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        f32::from_bits(state)
    };
    for i in 0..4096 {
        let (x, y) = match i {
            0 => (0.0, -0.0),
            1 => (-0.0, -0.0),
            2 => (f32::INFINITY, 0.0),
            3 => (f32::NAN, 1.0),
            4 => (3.0, 4.0),
            5 => (0.5, 0.0),
            6 => (-0.5, 8.0),
            7 => (f32::from_bits(1), f32::from_bits(2)),
            _ => (draw(), draw()),
        };
        let platform = [x.round(), x.floor(), x.hypot(y)];
        let oracle = [libm::roundf(x), libm::floorf(x), libm::hypotf(x, y)];
        let actual = [
            linux::base_roundf(x.to_bits()).unwrap(),
            linux::base_floorf(x.to_bits()).unwrap(),
            linux::base_hypotf(x.to_bits(), y.to_bits()).unwrap(),
        ];
        for j in 0..3 {
            let v = oracle[j];
            assert!(
                v.to_bits() == actual[j] || (v.is_nan() && f32::from_bits(actual[j]).is_nan()),
                "{x} {y} {j}"
            );
            let p = platform[j];
            if v.to_bits() != p.to_bits() && !(v.is_nan() && p.is_nan()) {
                diff[j] += 1;
                ulps[j] = ulps[j].max(v.to_bits().abs_diff(p.to_bits()));
            }
        }
    }
    println!("{{\"inputs_each\":4096,\"platform_differences\":{diff:?},\"max_ulp\":{ulps:?}}}");
}
