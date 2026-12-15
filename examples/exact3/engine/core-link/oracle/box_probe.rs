// Called only in the scratch copy. Capture the private lowerer's return
// value, including its choice to intern the original opaque dimension.
pub fn probe_lower(
    p: u16,
    k: exact_kernel_style::StyleId,
    patch: &exact_kernel_style::StyleProps,
    s: &str,
) -> [u32; 3] {
    use exact_core::style_ir::{StylePropId as P, StyleValue as V};
    let v = box_values::lower(P(p), k, patch, &exact_plan::Value::str(s));
    match v {
        None => [0; 3],
        Some(V::Length(a)) => [1, a as u32, 0],
        Some(V::Percent(a)) => [2, a as u32, 0],
        Some(V::Auto) => [3, 0, 0],
        Some(V::Display(a)) => [5, a as u32, 0],
        Some(V::FlexDirection(a)) => [6, a as u32, 0],
        Some(V::Align(a)) => [7, a as u32, 0],
        Some(V::Direction(a)) => [8, a as u32, 0],
        Some(V::Keyword(a)) => [12, a.into(), 0],
        Some(V::Factor(a)) => [13, a, 0],
        Some(V::Points(a)) => [17, a, 0],
        Some(V::Rem(a)) => [26, a, 0],
        Some(V::Hairline) => [32, 0, 0],
        Some(V::Math(i)) => {
            let exact_kernel_style::RowValue::Dimension(d) = patch.get(k) else {
                panic!()
            };
            assert!(math::dimension(i) == Some(d));
            [40, 0, 0]
        }
        Some(V::Em(a)) => [41, a, 0],
        Some(V::Calc(c)) => [42, c.length as u32, c.basis_points as u32],
        Some(V::Inset(v)) => [43, v.adjustment as u32, v.edge.into()],
        _ => panic!("unhandled value {v:?}"),
    }
}
