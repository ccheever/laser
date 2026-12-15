fn lift_geometry(a: &Attr) -> Option<(Expr, Expr)> {
    let input = crate::attribute_projection::geometry_input(a);
    let mut scratch = vec![0; input.data.len()];
    let mut pair = [0; 4];
    let status = cl_ffi::cl_attrs_geometry(&input.data, &mut scratch, &mut pair).unwrap();
    if status == 0 {
        return None;
    }
    assert_eq!(status, 1);
    let value = |i: usize| {
        if pair[i + 1] == 0 {
            return Expr::Number(f64::from_bits(pair[i]), a.span);
        }
        let Expr::Template(parts, _) = &a.value else {
            unreachable!()
        };
        let contract_syntax::TemplatePart::Expr(e) = &parts[pair[i] as usize] else {
            unreachable!()
        };
        e.clone()
    };
    Some((value(0), value(2)))
}
