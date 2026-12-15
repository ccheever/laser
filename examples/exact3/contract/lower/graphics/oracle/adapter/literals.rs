fn timeline_bound(attrs: &[Attr]) -> bool {
    attrs.iter().any(|a| {
        let s = if let Expr::Str(s, _) = &a.value {
            Some(s.as_bytes())
        } else {
            None
        };
        cl_ffi::cl_svg_timeline_bound(a.name.as_bytes(), s.is_some(), s.unwrap_or_default())
            .unwrap()
    })
}
fn graphics_literals(
    phase: u32,
    tag: &str,
    value: &Expr,
    names: &str,
    decls: &[u32],
) -> Result<(), LowerError> {
    each_literal(value, &mut |text, at| {
        let mut rows = vec![0.; 17 * 9 + 2 * text.len()];
        let mut dst = vec![0; 2 * text.len() + 512];
        let status = cl_ffi::cl_svg_motion(
            phase,
            tag.as_bytes(),
            text.as_bytes(),
            names.as_bytes(),
            decls,
            &mut rows,
            &mut dst,
        )
        .unwrap();
        if status == 0 {
            return Ok(());
        }
        let id = [
            "lower-animation-name",
            "lower-animation-target",
            "lower-timeline-endless",
            "lower-timeline-row",
            "lower-exit-endless",
        ][(status >> 32) as usize - 1];
        err(
            id,
            std::str::from_utf8(&dst[..(status & 0xffff_ffff) as usize]).unwrap(),
            at,
        )
    })
}
pub(crate) fn animation_reason(
    e: &exact_kernel_style::StyleValueError,
    value: &Expr,
) -> Option<String> {
    let s = if let Expr::Str(s, _) = value {
        Some(s.as_bytes())
    } else {
        None
    };
    let text = s.unwrap_or_default();
    let mut rows = vec![0.; 17 * 9 + 2 * text.len()];
    let mut dst = vec![0; 2 * text.len() + 1024];
    let n = cl_ffi::cl_svg_animation_reason(
        matches!(e, exact_kernel_style::StyleValueError::BadAnimation { .. }),
        s.is_some(),
        text,
        &mut rows,
        &mut dst,
    )
    .unwrap();
    if n == 0 {
        return None;
    }
    Some(std::str::from_utf8(&dst[..n as usize]).unwrap().to_owned())
}
