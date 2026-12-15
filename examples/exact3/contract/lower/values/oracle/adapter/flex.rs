pub(crate) fn flex_component(value: &Expr, index: usize) -> Result<Expr, LowerError> {
    let mut result = value.clone();
    for v in crate::values_ffi::leaves(&mut result) {
        let (k, text) = crate::values_ffi::string(v);
        let mut dst = vec![0; 128 + text.len()];
        let mut number = [0];
        let r = cl_ffi::cl_values_flex_component(
            k,
            text,
            index.try_into().unwrap(),
            &mut number,
            &mut dst,
        )
        .unwrap();
        crate::values_ffi::trace("flex");
        let s = std::str::from_utf8(&dst[..r as u32 as usize]).unwrap();
        *v = match r >> 32 {
            0 => continue,
            1 => Expr::Number(f64::from_bits(number[0]), v.span()),
            2 => Expr::Str(s.into(), v.span()),
            3 => return err("lower-attr-value", s, v.span()),
            _ => unreachable!(),
        };
    }
    Ok(result)
}
pub(crate) fn flex_longhands(value: &Expr) -> Option<(f64, f64, String)> {
    let (mut kind, s) = crate::values_ffi::string(value);
    let n = numeric_literal(value);
    if n.is_some() {
        kind = 4;
    }
    let mut dst = vec![0; 128 + s.len()];
    let mut f = [0; 2];
    let r = cl_ffi::cl_values_flex_longhands(
        kind,
        s,
        n.unwrap_or_default().to_bits(),
        &mut f,
        &mut dst,
    )
    .unwrap();
    (r >> 32 == 1).then(|| {
        (
            f64::from_bits(f[0]),
            f64::from_bits(f[1]),
            String::from_utf8(dst[..r as u32 as usize].to_vec()).unwrap(),
        )
    })
}
pub(crate) fn flex_bounds(value: &Expr) -> bool {
    let v = flex_longhands(value);
    let literal = v.is_some();
    let (grow, _, s) = v.unwrap_or_default();
    cl_ffi::cl_values_flex_bounds(literal, grow.to_bits(), s.as_bytes()).unwrap()
}
pub(crate) fn flex_basis_bounds(basis: &str) -> bool {
    cl_ffi::cl_values_flex_basis_bounds(basis.as_bytes()).unwrap()
}
