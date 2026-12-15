pub fn inset_rgba(rgba: u32, shadowed: bool) -> u32 {
    ce_bindings::ce_inset_rgba(rgba, shadowed).unwrap()
}

include!("ce_row.rs");

fn paint_failure(operation: u32, status: u32, role: u32) -> String {
    let mut dst = [0; 128];
    let len = ce_bindings::ce_paint_failure(operation, status, role, &mut dst).unwrap();
    assert!(len != 0 && len as usize <= dst.len());
    core::str::from_utf8(&dst[..len as usize]).unwrap().into()
}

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
        4 | 5 => return Err(paint_failure(0, status, 0)),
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
    let mut input = [0; 12];
    input[1] = site.declaration;
    input[2] = (kind == exact_scene::Kind::SvgPart) as u32;
    input[3..6].copy_from_slice(&style_words(row));
    input[6..9].copy_from_slice(&triple(paint.and_then(|p| p.fill)));
    input[9..].copy_from_slice(&triple(paint.and_then(|p| p.stroke)));
    let mut cursor = row.layout.and_then(|l| l.parent);
    let mut available = cursor.is_some();
    let mut parent = None;
    let mut declaration = None;
    let mut inherited = [0; 6];
    let mut prior = 0;
    loop {
        prior = ce_bindings::ce_vector_next(prior, available, &inherited, &mut input).unwrap();
        match prior {
            1 => {
                parent = core.reader().get(cursor.unwrap());
                available = parent.is_some();
            }
            2 => {
                declaration = parent_site(cursor.unwrap());
                available = declaration.is_some();
            }
            3 => {
                let source = core.paint(declaration.unwrap().declaration, parent.as_ref().unwrap(), [0.; 2]);
                available = source.is_some();
                inherited[..3].copy_from_slice(&triple(source.as_ref().and_then(|p| p.fill)));
                inherited[3..].copy_from_slice(&triple(source.as_ref().and_then(|p| p.stroke)));
            }
            4 => {
                cursor = parent.take().unwrap().layout.and_then(|l| l.parent);
                available = cursor.is_some();
            }
            5 => break,
            other => panic!("bad vector request {other}"),
        }
    }
    let mut r = [0; 11];
    let status = ce_bindings::ce_vector(&input, &mut r).unwrap();
    if status != 0 {
        return Err(paint_failure(1, status, 0));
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
        2 | 3 => return Err(paint_failure(2, status, r[2])),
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
            return Err(paint_failure(2, status, r[2]));
        }
        row.tint = ColourRole::of(r[2]).unwrap();
    }
    Ok([r[0], r[1]])
}

#[cfg(feature = "development")]
pub(super) fn unsupported_colours(plan: &exact_plan::Plan) -> Vec<(u32, &'static str, String)> {
    let mut out = Vec::new();
    let mut cursor = [0; 4];
    let mut raw = "";
    let mut action = 0;
    let (mut first, mut count) = (0, 0);
    let (mut field, mut offset, mut len) = (0, 0, 0);
    loop {
        action = ce_bindings::ce_colour_step(
            action, plan.nodes.len().try_into().unwrap(), plan.bindings.len().try_into().unwrap(),
            first, count, field, offset, len, &plan.code, raw.as_bytes(), &mut cursor,
        ).unwrap();
        match action {
            0 => return out,
            1 => raw = plan.str(exact_plan::StrId(cursor[2])),
            2 | 3 => out.push((
                cursor[0],
                ["background-color", "color"][(action - 2) as usize],
                raw.to_owned(),
            )),
            4 => {
                let range = plan.node(exact_plan::NodesId(cursor[0])).bindings;
                (first, count) = (range.start, range.len);
            }
            5 => {
                let b = plan.binding(exact_plan::BindingsId(cursor[2]));
                let style = b.kind == exact_plan::BindingKind::Style;
                field = u32::from(b.id) | ((style as u32) << 16);
                (offset, len) = (b.expr.offset, b.expr.len);
            }
            _ => panic!("invalid diagnostic plan loan"),
        }
    }
}
