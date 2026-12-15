pub(crate) fn css_name(id: StyleId) -> &'static str {
    static DATA: OnceLock<Vec<Option<String>>> = OnceLock::new();
    DATA.get_or_init(|| {
        StyleId::ALL
            .iter()
            .map(|&id| attempt(|dst| k::web_styles_css_name(id as u32, dst).unwrap()))
            .collect()
    })[id as usize]
        .as_deref()
        .expect("a printed style row needs a CSS name in STYLE_NAMES")
}

pub(crate) fn value(
    style: &StyleProps,
    id: StyleId,
    p: Printer,
    plan: &crate::plan::Plan,
) -> Result<String, String> {
    use RowValue::*;
    let row = style.get(id);
    let tag = match &row {
        Number(_) => 1,
        Enum(_) => 2,
        CornerShape(_) => 3,
        ColorValue(_) => 4,
        Dimension(exact_kernel_style::Dimension::Compare(_)) => 6,
        Dimension(_) => 5,
        LineHeight(_) => 7,
        ClipPath(_) => 8,
        BoxShadow(_) => 9,
        Transitions(_) => 10,
        BackdropFilter(_) | Filter(_) | Animations(_) | BackgroundImage(_) | Paint(_)
        | DashArray(_) | PaintOrder(_) | Marker(_) | AspectRatio(_) | Tracks(_) | Placement(_)
        | Transform(_) | TransformOrigin(_) => 11,
        _ => 0,
    };
    let present = style.mask.has(id);
    let relative = style.relative.get(id);
    let request =
        k::web_styles_request(id as u32, p as u32, tag, present, relative.is_some()).unwrap();
    let mut bits = 0;
    let mut kind = 0;
    let text = match (request, row) {
        (0, _) => String::new(),
        (12, _) => {
            let (property, value) = relative.unwrap();
            let mut out = String::new();
            if !exact_kernel_style::style::css::relative_into(&mut out, property, value, None) {
                return Err(style_error(id, 1, 0, ""));
            }
            out
        }
        (14, Number(handle)) => {
            stack(plan, handle as usize).ok_or_else(|| style_error(id, 3, handle as u32, ""))?
        }
        (1 | 13, Number(n)) => {
            bits = n.to_bits();
            kind = 1;
            match (request, style.get(StyleId::RotateAxis)) {
                (13, RotateAxis(axis)) if axis.is_3d() => axis.css().to_string(),
                _ => String::new(),
            }
        }
        (2, Enum(word)) => {
            kind = 2;
            word.to_owned()
        }
        (3, CornerShape(shape)) => {
            kind = 3;
            shape.css().to_string()
        }
        (4, ColorValue(color)) => {
            let mut css = String::new();
            exact_kernel_style::gradient::color_css(&mut css, color);
            css
        }
        (5 | 6, Dimension(d)) => {
            let mut css = String::new();
            exact_kernel_style::style::css::dimension_into(&mut css, &d);
            if request == 6 {
                comparison_css(plan, id, css)?
            } else {
                css
            }
        }
        (7, LineHeight(v)) => v.css(),
        (8, ClipPath(v)) => {
            let why = web_string(64, |dst| {
                k::web_styles_clip(v.url().is_some(), dst).unwrap()
            });
            if !why.is_empty() {
                return Err(why);
            }
            v.css()
        }
        (9, BoxShadow(v)) => {
            let mut tags = Vec::new();
            let mut coords = Vec::new();
            for shadow in v.shadows() {
                coords.extend(
                    [shadow.offset.x, shadow.offset.y, shadow.blur, shadow.spread]
                        .map(f32::to_bits),
                );
                tags.push(color_tag(shadow.color))
            }
            let why = web_string(64, |dst| {
                k::web_styles_shadows(&tags, &coords, dst).unwrap()
            });
            if !why.is_empty() {
                return Err(why);
            }
            v.css()
        }
        (10, Transitions(v)) => crate::height_drag::transition_css(v, plan)?,
        (11, BackdropFilter(v)) => v.css(),
        (11, Filter(v)) => v.css(),
        (11, Animations(v)) => v.css(),
        (11, BackgroundImage(v)) => v.css(),
        (11, Paint(v)) => v.css(),
        (11, DashArray(v)) => v.css(),
        (11, PaintOrder(v)) => v.css(),
        (11, Marker(v)) => v.css(),
        (11, AspectRatio(v)) => v.css(),
        (11, Tracks(v)) => v.css().into(),
        (11, Placement(v)) => v.css(),
        (11, Transform(v)) => v.css(),
        (11, TransformOrigin(v)) => v.css(),
        (255, _) => return Err(style_error(id, 0, 0, "")),
        _ => unreachable!(),
    };
    attempt(|dst| {
        k::web_styles_value(
            id as u32,
            p as u32,
            present,
            kind,
            bits,
            text.as_bytes(),
            dst,
        )
        .unwrap()
    })
    .ok_or_else(|| {
        if kind == 3 {
            style_error(id, 2, 0, &text)
        } else {
            style_error(id, 0, 0, "")
        }
    })
}

pub(crate) fn control_paint(
    plan: &crate::plan::Plan,
    census: &mut crate::census::Census,
) -> Result<(), (usize, String)> {
    let reason = |site, state| {
        (
            site,
            web_string(64, |dst| k::web_styles_paint_error(state, dst).unwrap()),
        )
    };
    let mut dispatch = |site: usize,
                        mut b: exact_plan::BindingsRow,
                        request: u32|
     -> Result<(), (usize, String)> {
        let state = request & 255;
        match state {
            0 => return Ok(()),
            6 => {
                for (property, value) in
                    crate::expr::dataset::surface_colors(plan, b.expr).map_err(|why| (site, why))?
                {
                    super::props::surface_paint(plan, census, site, b, property, value)
                        .map_err(|why| (site, why))?;
                }
                return Ok(());
            }
            3 | 4 => b.id = (request >> 8) as u16,
            _ => (),
        }
        let value = crate::expr::constant(plan, b.expr, &Default::default());
        let (world, css) = if state == 5 {
            (
                false,
                super::props::literal(plan, site, exact_kernel_style::PropId::Type)
                    .as_deref()
                    .unwrap_or("")
                    .to_string(),
            )
        } else {
            let node = exact_plan::NodesId(site as u32);
            let tuples = crate::mode::control_tuples(plan, node);
            let value = value.as_ref().ok_or_else(|| reason(site, state))?;
            let (css, _) =
                crate::mode::leaf(plan, &b, value, &tuples, census).map_err(|why| (site, why))?;
            census.paired_paint |= css.paired;
            (plan.facts.worlds.admits(plan, &plan.node(node)), css.text)
        };
        let rule = web_string(256, |dst| {
            k::web_styles_control(
                site as u32,
                state,
                b.id.into(),
                world,
                value
                    .as_ref()
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .as_bytes(),
                css.as_bytes(),
                dst,
            )
            .unwrap()
        });
        if !rule.is_empty() {
            census
                .control_paint
                .entry(site)
                .or_default()
                .push_str(&rule)
        }
        Ok(())
    };
    for look in plan.looks.iter() {
        let request = k::web_styles_paint_request(true, look.state.into(), 0, 0, false).unwrap();
        let site = look.node.0 as usize;
        if request == 255 {
            return Err(reason(site, request));
        }
        for id in look.bindings.iter() {
            dispatch(site, plan.binding(id), request)?
        }
    }
    for (site, node) in plan.view_nodes() {
        for id in node.bindings.iter() {
            let b = plan.binding(id);
            dispatch(
                site,
                b,
                k::web_styles_paint_request(
                    false,
                    0,
                    b.kind as u32,
                    b.id.into(),
                    super::props::dataset(&b),
                )
                .unwrap(),
            )?
        }
    }
    Ok(())
}

pub(crate) fn node_styles(
    node: &exact_core_engine::SsrNode<'_>,
    site: u32,
    plan: &crate::plan::Plan,
    census: &mut crate::census::Census,
    mode_runner: Option<&exact_core_engine::DevStyleSnapshot>,
    split_dyn: Option<&std::collections::BTreeSet<StyleId>>,
) -> (String, String) {
    let mut rows = Vec::new();
    let mut text = Vec::new();
    for id in node.style.mask.union(node.style.written).iter() {
        let keep = super::nodes::keep_style(
            node.props
                .str(exact_kernel_style::PropId::SemanticTag)
                .unwrap_or(""),
            id as u16,
            node.style.written.has(id),
        );
        let dest = k::web_styles_node(
            id as u32,
            keep,
            census.pointer.style(site, id),
            node.node_type == exact_kernel_style::NodeType::SvgPattern,
            split_dyn.is_some_and(|s| s.contains(&id)),
            census.literal_window.is_some(),
        )
        .unwrap();
        if dest == 0 {
            continue;
        }
        let owner = |kind, n| {
            web_string(64, |dst| {
                k::web_styles_owner(kind, n, id as u32, dst).unwrap()
            })
        };
        let key = owner(0, site);
        census.want(key.clone());
        if dest != 1 {
            let token = mode_runner.and_then(|r| r.view_row_token(node.id, id));
            let binding = || crate::mode::style(plan, &plan.node(exact_plan::NodesId(site)), id);
            let result = if let Some(((_, value), b)) = token.and_then(|t| Some((t, binding()?))) {
                let tuples = (0..exact_plan_kernel_helpers::bridge::tuples(plan)).collect();
                crate::mode::leaf(plan, &b, &exact_plan::Value::str(&value), &tuples, census)
                    .map(|(css, _)| css.text)
            } else {
                declaration(node.style, id, plan)
            };
            match result {
                Ok(css) => {
                    text.extend(css.as_bytes());
                    rows.extend([dest, u32::try_from(text.len()).unwrap()]);
                }
                Err(reason) => {
                    let b =
                        crate::mode::style_binding(plan, &plan.node(exact_plan::NodesId(site)), id);
                    census.refuse(b.map_or_else(|| owner(1, site), |b| owner(2, b.0)), reason);
                    continue;
                }
            }
        }
        census.record(key, "markup");
    }
    let finish = |dynamic| {
        web_string(128, |dst| {
            k::web_styles_finish(&rows, &text, dynamic, dst).unwrap()
        })
    };
    (finish(false), finish(true))
}
