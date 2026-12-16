fn check_svg_attrs_with(
    tag: &str,
    in_svg: bool,
    attrs: &[Attr],
    animation: &dyn Fn(&Attr) -> Result<(), LowerError>,
) -> Result<(), LowerError> {
    for a in attrs {
        let value = if let Expr::Str(s, _) = &a.value {
            s.as_bytes()
        } else {
            &[]
        };
        let mut buf = vec![0; tag.len() + a.name.len() + 640];
        let answer = cl_ffi::cl_svg(
            tag.as_bytes(),
            in_svg,
            a.name.as_bytes(),
            value,
            value_kind(&a.value),
            &mut buf,
        )
        .unwrap();
        let msg = std::str::from_utf8(&buf[..(answer & 0xffff_ffff) as usize]).unwrap();
        match answer >> 32 {
            0 => {}
            1 => return err("lower-svg-attr", msg, a.span),
            2 => return err("lower-attr-tag", msg, a.span),
            3 => return err("lower-attr-value", msg, a.span),
            4 => continue,
            5 => check_length(msg, &a.value)?,
            _ => unreachable!(),
        }
        animation(a)?;
    }
    Ok(())
}
pub(crate) fn check_svg_content(
    tag: &str,
    in_svg: bool,
    parent_tag: Option<&str>,
    span: Span,
) -> Result<(), LowerError> {
    let parent = parent_tag.unwrap_or("");
    let mut buf = vec![0; tag.len() + parent.len() + 256];
    let n = cl_ffi::cl_svg_content_error(
        tag.as_bytes(),
        in_svg,
        parent_tag.is_some(),
        parent.as_bytes(),
        &mut buf,
    )
    .unwrap();
    if n == 0 {
        Ok(())
    } else {
        err(
            "lower-svg-content",
            std::str::from_utf8(&buf[..n as usize]).unwrap(),
            span,
        )
    }
}
fn check_length_text(name: &str, text: &str, span: Span) -> Result<(), LowerError> {
    let mut buf = vec![0; name.len() + text.len() + 256];
    let n = cl_ffi::cl_svg_length_text(name.as_bytes(), text.as_bytes(), &mut buf).unwrap();
    if n == 0 {
        Ok(())
    } else {
        err(
            "lower-svg-length",
            std::str::from_utf8(&buf[..n as usize]).unwrap(),
            span,
        )
    }
}
fn project(attrs: &[Attr]) -> (String, Vec<u32>, Vec<u64>) {
    let mut text = String::new();
    let mut words = vec![];
    let mut numbers = vec![];
    for a in attrs {
        words.extend([
            u32::try_from(text.len()).expect("graphics offset exceeds u32"),
            u32::try_from(a.name.len()).expect("graphics offset exceeds u32"),
        ]);
        text.push_str(&a.name);
        let (kind, raw, bits) = match &a.value {
            Expr::Str(s, _) => (1, s.as_str(), 0),
            Expr::Number(n, _) => (2, "", n.to_bits()),
            _ => (0, "", 0),
        };
        words.extend([
            kind,
            u32::try_from(text.len()).expect("graphics offset exceeds u32"),
            u32::try_from(raw.len()).expect("graphics offset exceeds u32"),
        ]);
        text.push_str(raw);
        numbers.push(bits);
    }
    (text, words, numbers)
}
/// The tags projection of a value's top node: none, string, identifier,
/// call, or opaque. K reads the string bytes passed beside it.
fn value_kind(e: &Expr) -> u32 {
    match e {
        Expr::None(_) => 0,
        Expr::Str(..) => 1,
        Expr::Ident(..) => 2,
        Expr::Call(..) => 3,
        _ => 6,
    }
}
pub(crate) fn check_authored_names(
    tag: &str,
    in_svg: bool,
    attrs: &[Attr],
) -> Result<(), LowerError> {
    let (text, words, _) = project(attrs);
    let mut name = [0; 32];
    let answer = cl_ffi::cl_svg_check_authored_names(
        tag.as_bytes(),
        in_svg,
        text.as_bytes(),
        &words,
        &mut name,
    )
    .unwrap();
    if answer == 0 {
        return Ok(());
    }
    let new = std::str::from_utf8(&name[..(answer & 0xffff_ffff) as usize]).unwrap();
    Err(crate::lint::attr_refusal(
        tag,
        &attrs[(answer >> 32) as usize - 1],
        Some(new),
    ))
}
pub(crate) fn coerce_lengths(tag: &str, in_svg: bool, attrs: &[Attr]) -> Option<Vec<Attr>> {
    let (text, words, numbers) = project(attrs);
    let mut dst = vec![0; words.len()];
    let mut bits = vec![0; attrs.len()];
    let mut bytes = vec![0; attrs.len() * 32];
    loop {
        match cl_ffi::cl_svg_coerce_lengths(
            tag.as_bytes(),
            in_svg,
            text.as_bytes(),
            &words,
            &numbers,
            &mut dst,
            &mut bits,
            &mut bytes,
        )
        .unwrap()
        {
            0 => return None,
            1 => break,
            2 => bytes.resize({ let n = bytes.len(); assert!(n < u32::MAX as usize, "graphics buffer at the u32 limit"); n.saturating_mul(2).max(1).min(u32::MAX as usize) }, 0),
            _ => panic!("invalid coercion projection"),
        }
    }
    let take = |p: u32, n: u32| {
        std::str::from_utf8(&bytes[p as usize..(p + n) as usize])
            .unwrap()
            .to_owned()
    };
    Some(
        attrs
            .iter()
            .enumerate()
            .map(|(i, a)| {
                let d = &dst[i * 5..];
                let mut row = a.clone();
                if d[1] != 0 {
                    row.name = take(d[0], d[1])
                }
                row.value = match d[2] {
                    0 => row.value,
                    1 => Expr::Number(f64::from_bits(bits[i]), row.value.span()),
                    2 => Expr::Str(take(d[3], d[4]), row.value.span()),
                    3 => Expr::Template(vec![TemplatePart::Expr(row.value)], row.span),
                    _ => unreachable!(),
                };
                row
            })
            .collect(),
    )
}
