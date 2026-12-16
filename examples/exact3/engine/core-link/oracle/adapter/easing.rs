    use super::super::paint::AnimEasing as A;
    use exact_motion::Easing as E;
    let mut pts = [0;4];
    let tag = match e {
        E::Linear => 0, E::Ease => 1, E::EaseIn => 2, E::EaseOut => 3, E::EaseInOut => 4,
        E::CubicBezier{x1,y1,x2,y2} => {pts = [*x1,*y1,*x2,*y2].map(f64::to_bits);5}
        E::Steps{..} => 6,
        E::PiecewiseLinear(_) => 7,
    };
    let mut dst = [0;4];
    Some(match crate::bridge::ffi::cl_easing(tag,&pts,&mut dst).unwrap() {
        0=>A::Linear,1=>A::Ease,2=>A::EaseIn,3=>A::EaseOut,4=>A::EaseInOut,
        5=>A::CubicBezier(dst),
        u32::MAX=>return None,
        _=>unreachable!(),
    })
