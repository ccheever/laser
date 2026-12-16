pub fn dimension_case(d: &Dimension, env: &Env) -> (Vec<u8>, Vec<u8>) {
    let mut calc = el::CalcTable::default();
    let (tag, x, y) = match lower_dim(d, env, &mut calc, LengthValue::Auto) {
        LengthValue::Auto => (0u32, 0, 0),
        LengthValue::Keyword(el::SizeKeyword::MinContent) => (1, 0, 0),
        LengthValue::Keyword(el::SizeKeyword::MaxContent) => (2, 0, 0),
        LengthValue::Keyword(el::SizeKeyword::FitContent) => (3, 0, 0),
        LengthValue::Px(x) => (4, x.to_bits() as u64, 0),
        LengthValue::Percent(x) => (5, x.to_bits() as u64, 0),
        LengthValue::AuthoredPercent(p) => {
            let bp = (p.fraction() * 10000.).round() as i32;
            assert_eq!(p, el::AuthoredPercentage::from_basis_points(bp));
            (6, bp as u32 as u64, 0)
        }
        LengthValue::Calc(id) => {
            let v = calc.get(id);
            (7, v.px.to_bits(), v.fraction.to_bits())
        }
        _ => unreachable!(),
    };
    let mut b = tag.to_le_bytes().to_vec();
    b.extend(x.to_le_bytes());
    b.extend(y.to_le_bytes());
    (crate::dimension_loan::pack(d, env), b)
}

pub fn probe_dimension() {
    use exact_kernel_style::style::{Edge, IntrinsicSize, ViewportUnit};
    let mut env = Env::default();
    env.viewport_width = 391.23456;
    let emit = |d: Dimension| {
        let (s, a) = dimension_case(&d, &env);
        crate::vector("dimension", &s, &a);
    };
    emit(Dimension::Auto);
    for k in [
        IntrinsicSize::MinContent,
        IntrinsicSize::MaxContent,
        IntrinsicSize::FitContent,
    ] {
        emit(Dimension::Intrinsic(k));
    }
    for v in [
        0.,
        -0.,
        1.,
        -2.125,
        33.33,
        33.333,
        100.,
        0.005,
        0.01,
        -0.01,
        f32::from_bits(0x3f800001),
        f32::MIN_POSITIVE,
        f32::MAX,
    ] {
        emit(Dimension::Percent(v));
        emit(Dimension::Points(v));
        emit(Dimension::Calc(v, -7.0625));
        emit(Dimension::Viewport(ViewportUnit::Vw, v));
        emit(Dimension::Env(Edge::Top, v));
    }
    emit(Dimension::Env(Edge::Top, f32::INFINITY));
    for p in [f32::INFINITY, f32::NEG_INFINITY, f32::MAX, -f32::MAX] {
        emit(Dimension::Calc(p, -0.0));
        emit(Dimension::Calc(p, 7.25));
    }
}
