pub fn inset_rgba(rgba: u32, shadowed: bool) -> u32 {
    ce_bindings::ce_inset_rgba(rgba, shadowed).unwrap()
}

include!("ce_row.rs");

pub(super) fn paint<const BORDERS: bool>(
    sides: &mut exact_scene::Sides,
    node: u32,
    border: BorderPaint,
    style: &ComputedStyle,
    selected: Option<&PaintInputs<'_>>,
    text: bool,
    symbol: bool,
) -> Result<Option<exact_scene::Paint>, String> {
    let source = marshal::<BORDERS>(node, border, style, selected, text, symbol);
    let mut r = [0; 31];
    let status = ce_bindings::ce_paint(&source, &mut r).unwrap();
    match status {
        4 => return Err("unknown scene colour role".into()),
        5 => return Err("border needs a scene colour role".into()),
        0..=3 => (),
        _ => unreachable!(),
    }
    #[cfg(not(any(target_os = "ios", exact_no_scene_colours)))]
    if status & 2 != 0 {
        use exact_scene::{ColourRole, ColourRoles};
        let role = |i: usize| ColourRole::of(r[i]).unwrap();
        super::publication::side(
            sides,
            ColourRoles {
                node: r[0],
                background: role(23),
                top: role(24),
                right: role(25),
                bottom: role(26),
                left: role(27),
                text: role(28),
                symbol_tint: role(29),
                inset: r[30],
                ..Default::default()
            },
        );
    }
    let f = |i: usize| f32::from_bits(r[i]);
    Ok((status & 1 != 0).then(|| {
        exact_scene::Paint::new(
            r[0],
            r[1],
            r[2],
            f(3),
            r[4],
            r[5],
            f(6),
            r[7],
            r[8],
            f(9),
            r[10],
            r[11],
            f(12),
            r[13],
            r[14],
            f(15),
            f(16),
            f(17),
            f(18),
            f(19),
            f(20),
            f(21),
            f(22),
        )
    }))
}

#[cfg(not(exact_core_no_std))]
pub(super) struct VectorPaintData {
    pub site: u32,
    pub current: (u32, u32, u32),
    pub fill: (u32, u32, u32),
    pub stroke: (u32, u32, u32),
}

#[cfg(not(exact_core_no_std))]
fn style_words(row: &exact_core::scene_delta::TextNode) -> [u32; 3] {
    row.layout.map_or([0; 3], |l| {
        [
            l.text.colour() as u32
                | ((l.text.role_ink() as u32) << 1)
                | ((l.text.paired_ink() as u32) << 2),
            l.color,
            l.dark,
        ]
    })
}

#[cfg(not(exact_core_no_std))]
pub(super) fn resolve_vector_paint(
    kind: exact_scene::Kind,
    site: exact_core_plan::Site,
    row: &exact_core::scene_delta::TextNode,
    paint: Option<&PaintInputs<'_>>,
    core: &exact_core_plan::paint::Reader<'_>,
    parent_site: impl Fn(exact_core::SlotId) -> Option<exact_core_plan::Site>,
) -> Result<VectorPaintData, String> {
    use exact_core_plan::paint::VectorColor;
    let triple = |c| match c {
        None => [0, 0, 0],
        Some(VectorColor::None) => [1, 0, 0],
        Some(VectorColor::Current) => [2, 0, 0],
        Some(VectorColor::Pair([a, b])) => [3, a, b],
        Some(VectorColor::Role(id)) => [4, id.into(), 0],
    };
    let mut input = vec![
        0,
        site.declaration,
        (kind == exact_scene::Kind::SvgPart) as u32,
    ];
    input.extend(style_words(row));
    input.extend(triple(paint.and_then(|p| p.fill)));
    input.extend(triple(paint.and_then(|p| p.stroke)));
    let mut cursor = row.layout.and_then(|l| l.parent);
    while ce_bindings::ce_parent(&input).unwrap() {
        let Some(id) = cursor else { break };
        let Some(parent) = core.reader().get(id) else {
            break;
        };
        let source = parent_site(id).and_then(|s| core.paint(s.declaration, &parent, [0.; 2]));
        input.extend(triple(source.as_ref().and_then(|p| p.fill)));
        input.extend(triple(source.as_ref().and_then(|p| p.stroke)));
        cursor = parent.layout.and_then(|l| l.parent);
    }
    let mut r = [0; 11];
    if ce_bindings::ce_vector(&input, &mut r).unwrap() != 0 {
        return Err("vector paint needs sRGB or light-dark colours; replace the platform or wide-gamut colour".into());
    }
    Ok(VectorPaintData {
        site: r[1],
        current: (r[2], r[3], r[4]),
        fill: (r[5], r[6], r[7]),
        stroke: (r[8], r[9], r[10]),
    })
}

#[cfg(exact_vectors)]
pub(super) fn project_vector_paint(
    sides: &mut exact_scene::Sides,
    node: u32,
    kind: exact_scene::Kind,
    site: exact_core_plan::Site,
    row: &exact_core::scene_delta::TextNode,
    paint: Option<&PaintInputs<'_>>,
    core: &exact_core_plan::paint::Reader<'_>,
    parent_site: impl Fn(exact_core::SlotId) -> Option<exact_core_plan::Site>,
) -> Result<(), String> {
    let r = resolve_vector_paint(kind, site, row, paint, core, parent_site)?;
    super::publication::side(
        sides,
        exact_scene::VectorPaint::new(
            node,
            r.site,
            r.current.0,
            r.current.1,
            r.current.2,
            r.fill.0,
            r.fill.1,
            r.fill.2,
            r.stroke.0,
            r.stroke.1,
            r.stroke.2,
        ),
    );
    Ok(())
}

#[cfg(exact_canvas_images)]
pub(super) fn image_tint(
    sides: &mut exact_scene::Sides,
    node: u32,
    row: &exact_core::scene_delta::TextNode,
    tint: exact_core_plan::paint::Tint,
) -> Result<[u32; 2], String> {
    use exact_core_plan::paint::Tint;
    let (tag, a, b) = match tint {
        Tint::Current => (0, 0, 0),
        Tint::Pair([a, b]) => (1, a, b),
        Tint::Role(id) => (2, id.into(), 0),
    };
    let mut r = [0; 3];
    let [style, light, dark] = style_words(row);
    let scene = cfg!(not(any(target_os = "ios", exact_no_scene_colours)));
    let status = ce_bindings::ce_tint(scene, tag, a, b, style, light, dark, &mut r).unwrap();
    match status {
        0 => return Ok([r[0], r[1]]),
        2 => return Err("raster tint needs a scene colour role".into()),
        3 => return Err(format!("raster tint requires colour role {}", r[2])),
        _ => (),
    }
    #[cfg(not(any(target_os = "ios", exact_no_scene_colours)))]
    {
        use exact_scene::{ColourRole, ColourRoles, Side};
        let (row, _) = ColourRoles::of_mut(sides)
            .entry(node.into())
            .or_insert_with(|| {
                (
                    ColourRoles {
                        node,
                        ..Default::default()
                    },
                    String::new(),
                )
            });
        if status == 4 {
            return Err("unknown raster tint role".into());
        }
        row.tint = ColourRole::of(r[2]).unwrap();
    }
    Ok([r[0], r[1]])
}

#[cfg(feature = "development")]
pub(super) fn unsupported_colours(plan: &exact_plan::Plan) -> Vec<(u32, &'static str, String)> {
    let mut nodes = Vec::new();
    for node in plan.nodes.iter() {
        nodes.extend([node.bindings.start, node.bindings.len]);
    }
    let mut bindings = Vec::new();
    for b in plan.bindings.iter() {
        let style = b.kind == exact_plan::BindingKind::Style;
        bindings.extend([u32::from(b.id) | ((style as u32) << 16), b.expr.offset, b.expr.len]);
    }
    let mut out = Vec::new();
    let mut cursor = [0; 4];
    let mut raw = "";
    loop {
        let action = ce_bindings::ce_colour_issue(
            &nodes, &bindings, &plan.code, raw.as_bytes(), &mut cursor,
        ).unwrap();
        match action {
            0 => return out,
            1 => raw = plan.str(exact_plan::StrId(cursor[2])),
            2 | 3 => out.push((
                cursor[0],
                ["background-color", "color"][(action - 2) as usize],
                raw.to_owned(),
            )),
            _ => panic!("invalid diagnostic plan loan"),
        }
    }
}
