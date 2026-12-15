fn decode(tag: u32) -> StyleSyntax {
    use StyleSyntax::*;
    [
        Value,
        Shorthand,
        Sides,
        FontFamily,
        Motion,
        Grid,
        IntrinsicHeight,
        ContentVisibility,
        ModePins,
        PortableKeywords,
        EnumKeywords,
    ][tag as usize]
}
pub(crate) fn style_syntax(target: &tags::AttrTarget) -> StyleSyntax {
    use tags::AttrTarget as A;
    let (tag, rows): (_, &[StyleId]) = match target {
        A::Styles(rows) => (0, rows),
        A::Flex => (4, &[]),
        A::Shorthand => (5, &[]),
        _ => (1, &[]),
    };
    let bytes: Vec<_> = rows.iter().map(|x| *x as u8).collect();
    decode(cl_ffi::cl_values_style_syntax(tag, &bytes).unwrap())
}
pub(super) fn row_syntax(rows: &[StyleId]) -> StyleSyntax {
    let bytes: Vec<_> = rows.iter().map(|x| *x as u8).collect();
    let code = cl_ffi::cl_values_row_syntax(&bytes).unwrap();
    crate::values_ffi::trace("syntax");
    decode(code)
}
pub(crate) fn grid_tokens(cx: &crate::cx::LowerCx, a: &Attr) -> Option<Attr> {
    let mut result = a.clone();
    let mut changed = false;
    for e in crate::values_ffi::leaves(&mut result.value) {
        match e {
            Expr::Str(s, _) => {
                let mut replies = Vec::new();
                let mut size = s.len();
                let mut pos = 0;
                loop {
                    let r = cl_ffi::cl_values_grid_word(s.as_bytes(), pos).unwrap();
                    assert_ne!(r, u64::MAX);
                    let start = (r >> 32) as usize;
                    pos = r as u32;
                    if start == pos as usize {
                        break;
                    }
                    let reply = crate::theme::measure_written(cx, &s[start..pos as usize]);
                    let (kind, values) = match reply {
                        None => (0, vec![]),
                        Some((k, v)) => ((k == exact_forma::Kind::Length) as u8, v),
                    };
                    let first = values.first().map_or("", String::as_str);
                    replies.push(kind);
                    replies.extend(
                        (u32::try_from(values.len()).expect("projection exceeds the K u32 limit"))
                            .to_le_bytes(),
                    );
                    replies.extend(
                        (u32::try_from(first.len()).expect("projection exceeds the K u32 limit"))
                            .to_le_bytes(),
                    );
                    replies.extend(first.as_bytes());
                    size += first.len();
                }
                let mut dst = vec![0; size];
                let r = cl_ffi::cl_values_grid_tokens(s.as_bytes(), &replies, &mut dst).unwrap();
                assert!(r < u64::MAX - 1);
                changed |= (r >> 32) != 0;
                dst.truncate(r as u32 as usize);
                *s = String::from_utf8(dst).unwrap();
            }
            _ => {}
        }
    }
    changed.then_some(result)
}

impl crate::Lowerer<'_> {
    pub(super) fn check_gap_results(
        &self,
        a: &Attr,
        check: impl Fn(&Attr) -> Result<(), super::LowerError>,
    ) -> Result<(), super::LowerError> {
        let lookup = |name: &str| self.fns.get(name).copied();
        for e in crate::components_frames::style_results(&a.value) {
            let reply = crate::keyframes::computed_string(e, &lookup);
            if cl_ffi::cl_values_check_gap_results(&[reply.is_some() as u8], 0).unwrap() != u32::MAX
            {
                let span = e.span();
                check(&Attr {
                    name: a.name.clone(),
                    value: Expr::Str(reply.unwrap(), span),
                    span,
                    written: a.written,
                })?;
            }
        }
        Ok(())
    }
}
