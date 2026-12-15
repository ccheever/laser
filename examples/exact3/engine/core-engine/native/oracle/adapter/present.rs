pub(super) fn present<const SELECT: u32>(
    sides: &mut Sides,
    [w, h]: [f32; 2],
    node: u32,
    kind: Kind,
    row: &exact_core::scene_delta::TextNode,
    style: Option<&exact_core::style_ir::ComputedStyle>,
    paint: Option<&exact_core_plan::paint::PaintInputs<'_>>,
    presentation: exact_core_plan::presentation::Presentation,
) -> Result<(), String> {
    let mut st = [0; 11];
    if let Some([x, y]) = paint.and_then(|p| p.translate) {
        st[0] |= 1;
        st[1] = x.to_bits();
        st[2] = y.to_bits();
    }
    if let Some(x) = paint.and_then(|p| p.scale) {
        st[0] |= 2;
        st[3] = x.to_bits();
    }
    if let Some(([x, y, z], a)) = presentation.rotation {
        st[0] |= 4;
        st[4..8].copy_from_slice(&[x.to_bits(), y.to_bits(), z.to_bits(), a.to_bits()]);
    }
    if let Some(x) = paint.and_then(|p| p.opacity) {
        st[0] |= 8;
        st[8] = x.to_bits();
    }
    match style.map(|s| s.height) {
        Some(exact_core::style_ir::StyleValue::Length(raw)) => {
            st[9] = 1;
            st[10] = raw as u32;
        }
        Some(exact_core::style_ir::StyleValue::Points(bits)) => {
            st[9] = 2;
            st[10] = bits;
        }
        _ => (),
    }
    let mut effects = [0; 10];
    effects[0] = presentation.selection.map_or(0, |v| 1 + v as u32);
    if let Some(radius) = paint.and_then(|p| p.foreground_blur) {
        effects[1] = 1;
        effects[2] = radius.to_bits();
    }
    let mut ramps = [Vec::new(), Vec::new()];
    if let Some(g) = paint.and_then(|p| p.gradient.as_ref()) {
        effects[3..9].copy_from_slice(&[
            1,
            w.to_bits(),
            h.to_bits(),
            g.axis[0],
            g.axis[1],
            g.corner as u32,
        ]);
        for (ramp, stops) in ramps.iter_mut().zip(&g.ramps) {
            for s in stops.iter() {
                ramp.extend_from_slice(s);
            }
        }
    }
    effects[9] = sides.gestures.contains_key(&u64::from(node)) as u32;
    let dataset = match row
        .properties
        .carried()
        .as_ref()
        .and_then(|c| c.get(PropId::Dataset as u16))
    {
        Some(Value::Str(t)) => t.try_string().unwrap_or_default(),
        _ => String::new(),
    };
    let mut dst = [0; 94];
    let mut buf = vec![0; dataset.len() + 32];
    let status = ce_native_abi::ce_native_present(
        SELECT,
        kind.flags(),
        presentation.depth,
        presentation.photo,
        dataset.as_bytes(),
        &st,
        &effects,
        &ramps[0],
        &ramps[1],
        &mut dst,
        &mut buf,
    )
    .map_err(|e| format!("{e:?}"))?;
    if status != 0 {
        return Err(format!("native presentation refused {status}"));
    }
    let f = |i: usize| f32::from_bits(dst[i]);
    for &action in &dst[85..] {
        match action {
            0 => (),
            1 => {
                side(sides, exact_scene::TextSelection::new(node, dst[9] - 1));
            }
            2 => {
                buf.truncate(dst[8] as usize - 1);
                insert(
                    sides,
                    exact_scene::Gesture::new(
                        node,
                        dst[0],
                        f(1),
                        f(2),
                        f(3),
                        f(4),
                        f(5),
                        f(6),
                        dst[7],
                    ),
                    String::from_utf8(std::mem::take(&mut buf)).unwrap(),
                );
            }
            3 => {
                if let Some(edge) = crate::carried::scroll_edge_row(node, paint) {
                    side(sides, edge);
                }
            }
            4 => {
                side(sides, exact_scene::ForegroundBlur::new(node, f(12)));
            }
            5 => {
                let ramp = |i: usize| {
                    let mut out = exact_scene::GradientRamp {
                        count: dst[i],
                        ..Default::default()
                    };
                    for (j, d) in out.stops.iter_mut().enumerate() {
                        *d = exact_scene::GradientStop::new(f(i + 1 + j * 2), dst[i + 2 + j * 2]);
                    }
                    out
                };
                side(
                    sides,
                    exact_scene::LinearGradient::new(
                        node,
                        f(14),
                        f(15),
                        f(16),
                        f(17),
                        ramp(18),
                        ramp(51),
                    ),
                );
            }
            6 => {
                if let Some((s, t)) = crate::carried::box_shadow_row(node, paint) {
                    insert(sides, s, t);
                }
            }
            7 => {
                if let Some(tr) = crate::carried::transform_row(node, paint, presentation) {
                    side(sides, tr);
                }
            }
            8 => {
                if let Some(press) = crate::carried::press_feedback_row(node, paint) {
                    side(sides, press);
                }
            }
            9 => {
                if let Some((anim, wire)) = crate::carried::keyframe_anim_row(node, paint)? {
                    insert(sides, anim, wire);
                }
            }
            _ => return Err(format!("bad presentation action {action}")),
        }
    }
    Ok(())
}
#[cfg(exact_scene_admission)]
pub(super) fn record_colour_scope(
    sides: &mut Sides,
    node: u32,
    paint: Option<&exact_core_plan::paint::PaintInputs<'_>>,
) {
    use exact_core_plan::paint::ScopeColor;
    let Some(p) = paint else {
        return;
    };
    let raw = |c| match c {
        Some(ScopeColor::Auto) => (1, 0, 0),
        Some(ScopeColor::Pair([l, d])) => (2, l, d),
        _ => (0, 0, 0),
    };
    let (a, l, d) = raw(p.accent_color);
    let (b, x, y) = raw(p.caret_color);
    let mut dst = [0; 8];
    assert_eq!(
        ce_native_abi::ce_native_record_colour_scope(
            p.color_scheme.unwrap_or_default() as u32,
            a,
            l,
            d,
            b,
            x,
            y,
            &mut dst
        )
        .unwrap(),
        0
    );
    if dst[7] != 0 {
        side(
            sides,
            exact_scene::ColourScope::new(
                node, dst[0], dst[1], dst[2], dst[3], dst[4], dst[5], dst[6],
            ),
        );
    }
}
