fn decision(code: u64, dst: &[u8], span: Span) -> Result<u32, LowerError> {
    let id = match code >> 32 {
        1 => "lower-attr-value",
        2 => "lower-attr-type",
        3 => "lower-css-position-area",
        4 => "lower-flex-basis",
        5 => "lower-css-user-select",
        6 => "lower-platform-color-literal",
        7 => "lower-font-face",
        other => {
            assert!(other < 32);
            return Ok(other as u32);
        }
    };
    err(
        id,
        std::str::from_utf8(&dst[..code as u32 as usize]).unwrap(),
        span,
    )
}

impl crate::Lowerer<'_> {
    pub(crate) fn check_style(
        &self,
        a: &Attr,
        rows: &[StyleId],
        ty: &Ty,
        fonts: &[FontUse],
        scope: &Scope,
    ) -> Result<(), LowerError> {
        let check = |attr: &Attr| {
            check_style_value(&self.cx, attr, rows, ty, fonts, scope, &self.types.shapes)
        };
        check(a)?;
        if cl_ffi::cl_values_check(&style_ids(rows), ty.is_string()).unwrap() {
            self.check_gap_results(a, check)?;
        }
        Ok(())
    }
}
pub(crate) fn check_style_value(
    cx: &crate::cx::LowerCx,
    a: &Attr,
    rows: &[StyleId],
    ty: &Ty,
    fonts: &[FontUse],
    scope: &Scope,
    shapes: &Shapes,
) -> Result<(), LowerError> {
    let (k, t) = crate::values_ffi::string(&a.value);
    let mut dst = [0; 512];
    let r =
        cl_ffi::cl_values_check_style_value(a.name.as_bytes(), &style_ids(rows), k, t, &mut dst)
            .unwrap();
    crate::values_ffi::trace("style_value");
    match decision(r, &dst, a.span)? {
        0 => return Ok(()),
        10 => return crate::theme::mode_pins(cx, a),
        11 => {}
        _ => unreachable!(),
    }
    let syntax = r as u32;
    crate::theme::measure_row(cx, a, rows, ty.is_string(), &|alt| {
        let ty = if matches!(alt.value, Expr::Number(..)) {
            Ty::Number
        } else {
            Ty::String
        };
        style_value(cx, alt, rows, &ty, fonts, scope, shapes, syntax)
    })?;
    style_value(cx, a, rows, ty, fonts, scope, shapes, syntax)
        .map_err(|e| crate::theme::token_error(cx, a, rows, e))
}

fn named_reply(e: &StyleValueError, v: &StyleValue) -> Option<&'static str> {
    let StyleValue::Text(t) = v else { return None };
    let (code, _, _) = reason_parts(e);
    match cl_ffi::cl_values_named(code, true).unwrap() {
        0 => None,
        35 => {
            if let StyleValueError::BadTextStroke { reason, .. } = e {
                Some(*reason)
            } else {
                unreachable!()
            }
        }
        38 => exact_kernel_style::style::BoxShadows::check(t).err(),
        12 => exact_kernel_style::style::TextShadow::check(t).err(),
        14 => exact_kernel_style::style::FontFeatures::check(t).err(),
        15 => exact_kernel_style::corner::CornerShape::check(t).err(),
        6 => exact_color::refusal(t),
        11 => exact_kernel_style::gradient::BackgroundImage::check_mask(t).err(),
        _ => unreachable!(),
    }
}
fn style_nodes(root: &Expr) -> (Vec<&Expr>, Vec<u8>) {
    let mut stack = vec![root];
    let mut nodes = vec![];
    let mut kinds = vec![];
    while let Some(v) = stack.pop() {
        let kind = match v {
            Expr::Ternary(_, a, b, _) => {
                stack.extend([b.as_ref(), a.as_ref()]);
                7
            }
            Expr::Match { some, none, .. } => {
                stack.extend([none.as_ref(), some.as_ref()]);
                8
            }
            Expr::Let { body, .. } => {
                stack.push(body);
                9
            }
            Expr::Template(..) => 11,
            _ => literal_view(v).0 as u8,
        };
        nodes.push(v);
        kinds.push(kind);
    }
    (nodes, kinds)
}
// Delimit separate source literals so a search cannot span operands.
fn platform_parts(e: &Expr) -> Vec<u8> {
    let mut stack = vec![e];
    let mut pool = Vec::new();
    let mut push = |s: &str| {
        pool.extend_from_slice(s.as_bytes());
        pool.push(0);
    };
    while let Some(v) = stack.pop() {
        match v {
            Expr::Str(s, _) => push(s),
            Expr::Template(parts, _) => {
                for p in parts {
                    if let TemplatePart::Text(s) = p {
                        push(s);
                    }
                }
            }
            _ => {}
        }
        stack.extend(v.operands());
    }
    pool
}
fn clears(value: &Expr, rows: &[StyleId]) -> Vec<u8> {
    let mut stack = vec![value];
    let mut flags = vec![];
    while let Some(v) = stack.pop() {
        match v {
            Expr::Ternary(_, a, b, _)
            | Expr::Match {
                some: a, none: b, ..
            } => stack.extend([a.as_ref(), b.as_ref()]),
            Expr::Let { body, .. } | Expr::Typed(body, ..) => stack.push(body),
            Expr::Str(s, _) => {
                flags.extend(rows.iter().map(|r| StyleValue::text_unsets(s, *r) as u8))
            }
            _ => flags.push(0),
        }
    }
    flags
}
fn style_value(
    cx: &crate::cx::LowerCx,
    a: &Attr,
    rows: &[StyleId],
    ty: &Ty,
    fonts: &[FontUse],
    scope: &Scope,
    shapes: &Shapes,
    syntax: u32,
) -> Result<(), LowerError> {
    match syntax {
        7 => crate::containment::check_content_visibility(&a.value, &a.name, a.span)?,
        9 => super::shorthands::portable_literal(&a.value, &a.name)?,
        2 => {
            if let Some(sides) = super::shorthands::sides(&a.name, &a.value)? {
                for (row, value) in rows.iter().zip(sides) {
                    check_style_value(
                        cx,
                        &Attr { value, ..a.clone() },
                        std::slice::from_ref(row),
                        ty,
                        fonts,
                        scope,
                        shapes,
                    )?;
                }
                return Ok(());
            }
        }
        _ => {}
    }
    scheme_colour(a, rows)?;
    let ids = style_ids(rows);
    let name = a.name.as_bytes();
    let (nodes, kinds) = style_nodes(&a.value);
    let mut tasks = vec![0; nodes.len()];
    assert!(cl_ffi::cl_values_style_tasks(syntax, &ids, &kinds, &mut tasks).unwrap());
    let label = ty.to_string();
    for (i, &value) in nodes.iter().enumerate() {
        let at = if i == 0 { a.span } else { value.span() };
        let task = tasks[i];
        let (kind, raw, bits) = literal_view(value);
        let s = std::str::from_utf8(raw).unwrap();
        let mut dst = vec![0; 4096 + name.len() * 2 + raw.len() * 2 + label.len()];
        let refuse = |action, why: &str| -> Result<(), LowerError> {
            let clause = edits::role_hint(s, false)
                .map(|e| e.clause())
                .unwrap_or_default();
            let literal = literal_text(value);
            let mut out = vec![0; 4096 + name.len() * 2 + raw.len() * 3 + why.len() + clause.len()];
            let r = cl_ffi::cl_values_style_error(
                action,
                name,
                &ids,
                raw,
                literal.as_bytes(),
                why.as_bytes(),
                clause.as_bytes(),
                &mut out,
            )
            .unwrap();
            decision(r, &out, at).map(drop)
        };
        if task & 1 != 0 {
            crate::metrics::refuse_authored(a, value, at)?;
        }
        if task & 2 != 0 && cl_ffi::cl_values_platform(&platform_parts(value)).unwrap() {
            return refuse(0, "");
        }
        if task & 4 != 0 {
            let Expr::Template(parts, _) = value else {
                unreachable!()
            };
            let t: String = parts
                .iter()
                .map(|p| match p {
                    TemplatePart::Text(t) => t.as_str(),
                    TemplatePart::Expr(_) => " ",
                })
                .collect();
            if let Some(why) = exact_kernel_style::gradient::refused_function(&t) {
                return refuse(1, why);
            }
        }
        if task & 16 != 0 {
            let r =
                cl_ffi::cl_values_style_text(name, &ids, raw, 0, false, a.written, false, &mut dst)
                    .unwrap();
            decision(r, &dst, at)?;
        }
        if task & 8 != 0 {
            crate::containment::check_contain_intrinsic_height_leaf(value, &a.name, at)?;
            if task & 32 != 0 {
                return Ok(());
            }
            continue;
        }
        if task & 16 != 0 {
            let measure = crate::theme::measure_named(cx, s).is_some();
            let metric = exact_kernel_style::style::metrics::named(s).is_some();
            for phase in 1..=3 {
                let r = cl_ffi::cl_values_style_text(
                    name, &ids, raw, phase, measure, a.written, metric, &mut dst,
                )
                .unwrap();
                let why = match decision(r, &dst, at)? {
                    0 => None,
                    12 => {
                        if let Err(e) = exact_motion::Transitions::parse(s) {
                            match e {
                                exact_motion::ParseError::UnknownProperty(prop) => {
                                    let mut buf = [0; 512];
                                    let n = cl_ffi::cl_values_supported(&mut buf).unwrap();
                                    let supported =
                                        std::str::from_utf8(&buf[..n as usize]).unwrap();
                                    if let Some(reason) =
                                        crate::motion::layout_property_refusal(&prop, supported)
                                    {
                                        return refuse(6, &reason);
                                    }
                                    return refuse(4, &prop);
                                }
                                other => return refuse(5, &other.to_string()),
                            }
                        }
                        None
                    }
                    13 => exact_kernel_style::gradient::BackgroundImage::check(s).err(),
                    14 => exact_kernel_style::gradient::BackgroundImage::check_mask(s).err(),
                    15 => exact_kernel_style::style::TextShadow::check(s).err(),
                    16 => exact_kernel_style::corner::CornerShape::check(s).err(),
                    _ => unreachable!(),
                };
                if let Some(why) = why {
                    return refuse(2, why);
                }
            }
        }
        exact_kernel_style::style::link_backdrop_filter();
        exact_kernel_style::style::link_segments();
        exact_kernel_style::style::link_wide_colors();
        exact_kernel_style::timeline::link();
        let number = numeric_literal(value);
        let mut payload = [0];
        let r = cl_ffi::cl_values_style_literal(
            name,
            &ids,
            raw,
            if number.is_some() { 4 } else { kind },
            number.unwrap_or_default().to_bits(),
            i == 0,
            ty_tag(ty),
            label.as_bytes(),
            &mut payload,
            &mut dst,
        )
        .unwrap();
        let code = decision(r, &dst, at)?;
        let literal = match code {
            0 => None,
            20 => Some(StyleValue::Number(f64::from_bits(payload[0]))),
            21 => Some(StyleValue::Auto),
            22 => Some(StyleValue::Percent(f64::from_bits(payload[0]))),
            23 => Some(StyleValue::Text(s.into())),
            _ => unreachable!(),
        };
        if let Some(v) = literal {
            let mut probe = StyleProps::default();
            for row in rows {
                let r = cl_ffi::cl_values_probe_row(
                    name,
                    raw,
                    code,
                    *row as u32,
                    v.unsets(*row),
                    &mut dst,
                )
                .unwrap();
                if decision(r, &dst, at)? == 0 {
                    continue;
                }
                if let Err(e) = probe.set_dynamic(*row, &v) {
                    let edit = edits::value_edit(&a.name, value, rows, &e).unwrap_or_default();
                    let svg = crate::svg::animation_reason(&e, value).unwrap_or_default();
                    let named = named_reply(&e, &v).unwrap_or_default();
                    let fallback = describe(&e);
                    let mut buf = vec![0; edit.len() + svg.len() + named.len() + fallback.len()];
                    let r = cl_ffi::cl_values_reason(
                        edit.as_bytes(),
                        svg.as_bytes(),
                        named.as_bytes(),
                        fallback.as_bytes(),
                        &mut buf,
                    )
                    .unwrap();
                    decision(r, &buf, at)?;
                    return refuse(3, std::str::from_utf8(&buf[..r as u32 as usize]).unwrap());
                }
            }
        }
        for font in fonts {
            let faces: Vec<_> = font
                .font
                .faces
                .iter()
                .flat_map(|(w, b)| [*w as u32, *b as u32])
                .collect();
            let r = cl_ffi::cl_values_check_face(
                &ids,
                raw,
                kind,
                bits,
                font.italic.map_or(2, |b| b as u32),
                &faces,
                &mut dst,
            )
            .unwrap();
            decision(r, &dst, at)?;
        }
    }
    let flags: Vec<_> = rows
        .iter()
        .map(|r| {
            let number = exact_kernel_style::style::theme::admits(
                exact_kernel_style::style::theme::Kind::Number,
                *r,
            );
            number as u8 | ((exact_kernel_style::style::takes_text(*r) as u8) << 1)
        })
        .collect();
    if cl_ffi::cl_values_needs_arm(
        a.written,
        crate::metrics::names(&a.value),
        crate::theme::names_measures(cx, &a.value),
        crate::theme::number_tokens(cx),
        &flags,
    )
    .unwrap()
    {
        let at = computed_string_arm(&a.value, scope, shapes, rows, &[]);
        let mut dst = vec![0; 256 + name.len()];
        let r = cl_ffi::cl_values_arm_error(
            name,
            at.is_some(),
            ty.is_string(),
            &clears(&a.value, rows),
            &mut dst,
        )
        .unwrap();
        decision(r, &dst, at.unwrap_or_else(|| a.value.span()))?;
    }
    Ok(())
}
