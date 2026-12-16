pub(crate) fn effective_accent_argb(snap: &Snapshot, node: u32, dark: bool) -> Option<u32> {
    untag(k::ah_effective_scope(&crate::material::chain(snap, node), dark, false, true).unwrap())
}
fn encode(v: Option<u32>) -> u64 {
    v.map_or(0, |x| 0x100000000 | x as u64)
}
fn untag(v: u64) -> Option<u32> {
    (v != 0).then_some(v as u32)
}
fn surface(
    snap: &Snapshot,
    node: u32,
    accent: Option<u32>,
    dark: bool,
    host: bool,
    pal: &[u32],
    include: bool,
) -> u64 {
    let mut rows = Vec::new();
    let first = if include {
        Some(node)
    } else {
        snap.parent(node)
    };
    for id in std::iter::successors(first, |i| snap.parent(*i)).take(crate::MAX_SCENE_DEPTH) {
        let scheme = crate::material::effective_dark(snap, id, host, false);
        let local = effective_accent_argb(snap, id, scheme);
        let (light, night) = snap
            .row::<Paint>(id)
            .map_or((0, 0), |(p, _)| (p.background_light, p.background_dark));
        let role = snap
            .row::<ColourRoles>(id)
            .map_or(0, |(r, _)| r.background as u32);
        rows.extend([
            scheme as u32,
            local.is_some() as u32,
            local.unwrap_or_default(),
            light,
            night,
            role,
        ]);
        rows.extend(
            snap.row::<Material>(id)
                .map_or([0; 5], |(m, _)| crate::material::mat(m)),
        );
        rows.push(
            snap.item(id)
                .is_some_and(|i| i.node.kind == exact_scene::Kind::Field as u32) as u32,
        );
    }
    k::ah_colour_surface(&rows, pal, encode(accent), dark, host).unwrap()
}
pub(crate) fn apply_paint_roles(
    snap: &Snapshot,
    node: u32,
    dark: bool,
    host: bool,
    p: Option<&DynamicPalette>,
    channels: &mut PaintChannels,
) {
    let Some((r, _)) = snap.row::<ColourRoles>(node) else {
        return;
    };
    let pal = palette(p);
    let accent = effective_accent_argb(snap, node, dark);
    for (i, role) in [r.top, r.right, r.bottom, r.left, r.background]
        .into_iter()
        .enumerate()
    {
        let accent = if role_follows_accent(role) {
            accent
        } else {
            None
        };
        let ink = match k::ah_colour_backdrop(role as u32, i as u32).unwrap() {
            0 => 0,
            1 => surface(snap, node, accent, dark, host, pal, true),
            2 => surface(snap, node, accent, dark, host, pal, false),
            _ => unreachable!(),
        };
        let result = k::ah_colour_resolve(role as u32, dark, pal, encode(accent), ink).unwrap();
        if let Some(argb) = untag(result) {
            let rgba = k::ah_colour_paint(argb, i as u32, r.inset).unwrap();
            if i == 4 {
                channels.bg = rgba
            } else {
                channels.borders[i] = rgba
            }
        }
    }
}
pub(crate) fn apply_text_roles(
    snap: &Snapshot,
    node: u32,
    dark: bool,
    host: bool,
    p: Option<&DynamicPalette>,
    symbol: bool,
    colour: &mut Option<u32>,
) {
    let (image, tint) = snap
        .row::<exact_scene::ImageStyle>(node)
        .map_or((0, 0), |(s, _)| (s.symbol_ink, s.tint));
    let (sr, typed, text) = snap.row::<ColourRoles>(node).map_or((0, 0, 0), |(r, _)| {
        (r.symbol_tint as u32, r.tint as u32, r.text as u32)
    });
    let role = k::ah_colour_text_role(symbol, image, tint, sr, typed, text).unwrap();
    let pal = palette(p);
    let accent = if k::ah_role_follows_accent(role).unwrap() {
        effective_accent_argb(snap, node, dark)
    } else {
        None
    };
    let ink = match k::ah_colour_backdrop(role, 5).unwrap() {
        0 => 0,
        1 => surface(snap, node, accent, dark, host, pal, true),
        _ => unreachable!(),
    };
    if let Some(v) = untag(k::ah_colour_resolve(role, dark, pal, encode(accent), ink).unwrap()) {
        *colour = Some(v)
    }
}
