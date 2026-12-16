pub(crate) fn capture() -> bool {
    let current = std::thread::current();
    let name = current.name().unwrap_or("");
    !name.ends_with("ah_generated")
        && (name.contains("colour")
            || name.contains("palette")
            || name.contains("material")
            || name.contains("accent"))
}
pub(crate) fn record(tag: u32, x: &[u32], y: &[u32]) {
    if !capture() {
        return;
    }
    let bytes = |w: &[u32]| w.iter().flat_map(|v| v.to_le_bytes()).collect::<Vec<_>>();
    crate::ah_trace::emit(tag, &bytes(x), &bytes(y));
}
pub(crate) fn palette(p: Option<&DynamicPalette>) -> Vec<u32> {
    p.map(|p| p.light.into_iter().chain(p.dark).collect())
        .unwrap_or_default()
}
fn tag(s: AccentTextSurface) -> [u32; 2] {
    match s {
        AccentTextSurface::Unbacked => [0, 0],
        AccentTextSurface::PlatformOnPrimary => [1, 0],
        AccentTextSurface::ContrastOver(x) => [x, 1],
    }
}
fn resolve_role_argb(
    role: ColourRole,
    dark: bool,
    pal: Option<&DynamicPalette>,
    accent: Option<u32>,
    ink: AccentTextSurface,
) -> Option<u32> {
    let result = rust_resolve(role, dark, pal, accent, ink);
    if capture() && role != ColourRole::None {
        let mut words = vec![
            role as u32,
            dark as u32,
            accent.unwrap_or_default(),
            accent.is_some() as u32,
        ];
        words.extend(tag(ink));
        words.extend(palette(pal));
        record(
            4,
            &words,
            &[result.unwrap_or_default(), result.is_some() as u32],
        );
    }
    result
}
fn resolve_effective_accent_surface_argb(
    snap: &Snapshot,
    node: u32,
    accent: Option<u32>,
    dark: bool,
    host: bool,
    pal: Option<&DynamicPalette>,
    include: bool,
) -> AccentTextSurface {
    let answer = rust_surface(snap, node, accent, dark, host, pal, include);
    if capture() {
        let mut words = vec![
            dark as u32,
            host as u32,
            accent.unwrap_or_default(),
            accent.is_some() as u32,
            pal.is_some() as u32,
        ];
        words.extend(palette(pal));
        words.extend(surface_rows(snap, node, include, host));
        record(5, &words, &tag(answer));
    }
    answer
}
#[test]
fn colour_cases() {
    for i in 0..=44 {
        let r = ColourRole::of(i).unwrap();
        let m = material_mapping(r).map_or(0, |(m, a)| m as u32 + 256 * a);
        record(6, &[i], &[m, role_follows_accent(r) as u32]);
        for dark in [false, true] {
            resolve_role_argb(r, dark, None, None, AccentTextSurface::Unbacked);
        }
    }
    for n in [0, 12, 23, 24, 25] {
        let words: Vec<i32> = (0..n).map(|i| i * 37 - 70).collect();
        let p = DynamicPalette::from_words(&words);
        record(
            1,
            &words.into_iter().map(|x| x as u32).collect::<Vec<_>>(),
            &palette(p.as_ref()),
        );
    }
}

#[test]
fn colour_active_slots_and_symbols() {
    for slot in 0..=44 {
        let role = ColourRole::of(slot).unwrap();
        let other = ColourRole::of(44 - slot).unwrap();
        for ink in [0, 3, 7, 8, 16, 44, 45, u32::MAX] {
            let raw = ColourRoles {
                text: role,
                top: other,
                ..Default::default()
            };
            let mut input = vec![ink];
            input.extend(raw.roles().map(|(_, r)| r as u32));
            let follows =
                row_follows_accent(&raw) || ColourRole::of(ink).is_some_and(role_follows_accent);
            let uses = row_uses_accent_text(&raw) || ink == ColourRole::AccentColorText as u32;
            record(8, &input, &[follows as u32 + 2 * uses as u32]);
        }
    }
}

#[test]
fn colour_reverse_notifications() {
    let snap = Snapshot::default();
    let rev = Revision::default();
    for n in 0..=6u32 {
        for mask in 0..16 {
            let mut state = DynamicColourState::default();
            let mut edges = std::collections::BTreeSet::new();
            for node in 1..=n {
                let chain = vec![node, 3 + (node % 2), 3, 0];
                edges.extend(chain.iter().map(|&parent| (parent, node)));
                state.set_accent_text(node, chain);
            }
            let changed: Vec<u32> = [0, 3, 4, 5]
                .into_iter()
                .enumerate()
                .filter_map(|(i, id)| (mask & (1 << i) != 0).then_some(id))
                .collect();
            let mut x = vec![edges.len() as u32];
            for (parent, id) in edges {
                x.extend([parent, id]);
            }
            x.extend(&changed);
            x.extend(&changed);
            let mut result =
                collect_role_invalidations(&snap, &rev, &changed, &changed, &mut state);
            result.sort_unstable();
            record(9, &x, &result);
        }
    }
}
