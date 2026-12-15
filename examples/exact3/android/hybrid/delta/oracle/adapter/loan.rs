use super::*;
use exact_scene::{NativeEvent, Transform, TransitionTiming};
pub fn pairs(nodes: &[(u32, u8)]) -> Vec<u32> {
    nodes.iter().flat_map(|&(id, m)| [id, m as u32]).collect()
}
pub fn header(
    revision: u64,
    g: u32,
    whole: bool,
    roots: &[u32],
    removed: &[u32],
    renewed: &[u32],
    n: usize,
) -> Vec<u32> {
    let mut x = vec![revision as u32, (revision >> 32) as u32, g, whole as u32];
    for ids in [roots, removed, renewed] {
        x.push(ids.len() as u32);
        x.extend(ids);
    }
    x.push(n as u32);
    x
}
pub fn geometry(st: &Session, id: u32) -> Vec<u32> {
    let s = &st.snapshot;
    let n = &s.item(id).unwrap().node;
    let (ax, value) = s
        .row::<Authored>(id)
        .map_or((0, 0), |(r, _)| (r.state, r.value));
    let role = s.role(id).unwrap_or(Role::None);
    vec![
        n.generation,
        n.kind,
        role as u32,
        n.flags,
        s.parent(id).unwrap_or_default(),
        n.x.to_bits(),
        n.y.to_bits(),
        n.width.to_bits(),
        n.height.to_bits(),
        ax,
        value,
        st.sent_inert.contains(&id) as u32,
        st.cover_roots.contains(&id) as u32,
        st.dialogs.hidden_roots.contains(&id) as u32,
        crate::native_views::live_native_view_payload(s, id).is_some() as u32,
        cfg!(exact_canvas_images) as u32,
        Kind::Box as u32,
        Kind::Text as u32,
        Kind::Pressable as u32,
        Kind::Button as u32,
        Kind::Field as u32,
        Kind::Scroll as u32,
        Kind::Image as u32,
        Kind::Video as u32,
        Kind::Svg as u32,
        Kind::NativeView as u32,
        state::SELECTED,
        state::CHECKED,
        state::PRESSED,
        state::EXPANDED,
        state::HIDDEN,
        state::INVALID,
        state::VALUED,
        state::LIVEOFF,
        state::LIVEASSERTIVE,
        state::LIVEPOLITE,
        state::COLLAPSED,
        state::DISPLAYNONE,
    ]
}
pub fn style(st: &Session, id: u32, dark: bool, color: Option<u32>) -> Vec<u32> {
    let s = &st.snapshot;
    let kind = s.item(id).unwrap().node.kind;
    let font = s.row::<Font>(id);
    let heading = s.row::<Heading>(id);
    let t = s.row::<TextStyle>(id).map(|p| p.0);
    let e = s.row::<Effect>(id).map(|p| p.0);
    vec![
        color.is_some() as u32,
        color.unwrap_or_default(),
        (kind == Kind::Text as u32 || kind == Kind::Field as u32) as u32,
        st.default_on_surface_argb(dark),
        font.is_some() as u32,
        font.map_or(0, |(f, _)| f.size.to_bits()),
        heading.is_some() as u32,
        heading.map_or(0, |(h, _)| h.size.to_bits()),
        heading.map_or(0, |(h, _)| h.weight),
        t.map_or(0, |t| t.weight),
        t.map_or(0, |t| t.alignment),
        cfg!(exact_typography) as u32,
        t.map_or(0, |t| t.line_height_set),
        t.map_or(0, |t| t.line_height.to_bits()),
        t.map_or(0, |t| t.numeric),
        t.map_or(0, |t| t.slant),
        cfg!(feature = "inline-text") as u32,
        t.map_or(0, |t| t.decoration),
        t.map_or(0, |t| t.family),
        e.is_some() as u32,
        e.map_or(0, |e| e.opacity.to_bits()),
        e.map_or(0, |e| e.interactive),
        s.row::<ImageStyle>(id).map_or(0, |(i, _)| i.fit),
    ]
}
pub fn clip(s: &Snapshot, id: u32) -> Vec<u32> {
    s.row::<ClipRect>(id).map_or_else(
        || vec![0; 5],
        |(r, _)| {
            vec![
                1,
                r.x.to_bits(),
                r.y.to_bits(),
                r.width.to_bits(),
                r.height.to_bits(),
            ]
        },
    )
}
pub fn tree(
    s: &Snapshot,
    roots: &[u32],
    whole: bool,
    force: bool,
    candidates: &[(u32, u8)],
    st: Option<&Session>,
) -> Vec<u32> {
    let mut ids: BTreeSet<_> = s.all_reading_order().into_iter().collect();
    ids.extend(roots.iter().copied());
    ids.extend(candidates.iter().map(|p| p.0));
    let mut x = vec![
        whole as u32,
        force as u32,
        flag::SCROLLS,
        ids.len() as u32,
        roots.len() as u32,
        candidates.len() as u32,
    ];
    let mut edges = roots.to_vec();
    edges.extend(pairs(candidates));
    let base = 6 + 14 * ids.len();
    for id in ids {
        let it = s.item(id);
        let sent = st.and_then(|st| st.sent_nodes.get(&id));
        let prev = st.and_then(|st| st.sent_children.get(&id));
        let children = it.map_or(&[][..], |i| i.children.as_slice());
        x.extend([
            id,
            it.is_some() as u32,
            it.map_or(0, |i| i.node.generation),
            it.map_or(0, |i| i.node.flags),
            sent.is_some() as u32,
            sent.copied().unwrap_or_default(),
            (base + edges.len()) as u32,
            children.len() as u32,
        ]);
        edges.extend(children);
        x.extend([
            (base + edges.len()) as u32,
            prev.map_or(u32::MAX, |a| a.len() as u32),
        ]);
        if let Some(p) = prev {
            edges.extend(p);
        }
        x.extend(it.map_or([0; 4], |i| {
            [
                i.node.x.to_bits(),
                i.node.y.to_bits(),
                i.node.width.to_bits(),
                i.node.height.to_bits(),
            ]
        }));
    }
    x.extend(edges);
    x
}
fn timing(c: TransitionTiming) -> [u32; 10] {
    [
        c.curve,
        c.duration.to_bits(),
        c.delay.to_bits(),
        c.x1.to_bits(),
        c.y1.to_bits(),
        c.x2.to_bits(),
        c.y2.to_bits(),
        c.stiffness.to_bits(),
        c.damping.to_bits(),
        c.mass.to_bits(),
    ]
}
pub fn motion(s: &Snapshot, patch: Option<&Revision>, nodes: &[(u32, u8)]) -> Vec<u32> {
    let mut x = vec![
        patch.is_some() as u32,
        cfg!(exact_layout_motion) as u32,
        NativeEvent::HeightRelease as u32,
        NativeEvent::TransformGeometry as u32,
        Table::Transform as u32,
        Table::Gesture as u32,
        0,
        0,
        0,
        nodes.len() as u32,
    ];
    let mut stream = Vec::new();
    let mut ids: BTreeSet<_> = nodes.iter().map(|p| p.0).collect();
    if let Some(r) = patch {
        stream.extend(r.transforms.iter().map(|t| t.node));
        stream.extend(r.gestures.iter().map(|g| g.node));
        ids.extend(stream.iter().copied());
        x[7] = stream.len() as u32;
        x[8] = r.removals.len() as u32;
        for rem in &r.removals {
            ids.insert(rem.key as u32);
            stream.extend([rem.table, rem.key as u32]);
        }
    }
    x[6] = ids.len() as u32;
    for id in ids {
        let g = s.row::<Gesture>(id);
        let t = s.row::<Transform>(id).map(|p| p.0);
        x.extend([
            id,
            s.item(id).is_some() as u32,
            g.map_or(0, |(r, _)| r.target_depth),
            g.map_or(0, |(_, spec)| spec.len() as u32),
            t.is_some() as u32,
            t.map_or(0, |t| t.touch_action),
            t.map_or(0, |t| t.tx.to_bits()),
            t.map_or(0, |t| t.ty.to_bits()),
            t.map_or(0, |t| t.scale.to_bits()),
            t.map_or(0, |t| t.transitions),
        ]);
        x.extend(timing(t.map_or_else(Default::default, |t| t.scale_timing)));
        x.extend(timing(t.map_or_else(Default::default, |t| t.layout_timing)));
    }
    x.extend(stream);
    x.extend(pairs(nodes));
    x
}
pub fn inert(s: &Snapshot, entries: &BTreeSet<u32>, id: u32, parent: bool) -> [u32; 5] {
    let it = s.item(id);
    [
        it.is_some() as u32,
        it.map_or(0, |i| i.node.flags & flag::AUTHOREDINERT),
        parent as u32,
        entries.contains(&id) as u32,
        s.authored_inert(id) as u32,
    ]
}
pub fn candidates(st: &Session, whole: bool, events: &[(u32, u8)]) -> Vec<u32> {
    #[cfg(test)]
    let force = st.seed_force_full_delta;
    #[cfg(not(test))]
    let force = false;
    tree(&st.snapshot, &st.roots, whole, force, events, Some(st))
}
pub fn revision(r: &Revision, force: bool) -> Vec<u32> {
    let mut v = vec![
        r.header.whole as u32,
        force as u32,
        r.entries.len() as u32,
        Table::Entry as u32,
        Table::Node as u32,
    ];
    for rem in &r.removals {
        v.extend([rem.table, rem.key as u32]);
    }
    v
}
pub fn tables() -> [u32; 15] {
    [
        Table::Authored,
        Table::Paint,
        Table::Material,
        Table::TextColour,
        Table::Font,
        Table::Heading,
        Table::TextStyle,
        Table::Effect,
        Table::ImageStyle,
        Table::ColourRoles,
        Table::ClipRect,
        Table::Text,
        Table::Label,
        Table::FieldHints,
        Table::ImageSource,
    ]
    .map(|t| t as u32)
}
pub fn scroll(
    st: &Session,
    id: u32,
    extent: fn(&Snapshot, &[u32], f32, f32) -> (f32, f32),
) -> Vec<u32> {
    let it = st.snapshot.item(id).unwrap();
    let flags = it.node.flags & flag::SCROLLS;
    let (w, h) = if flags != 0 {
        extent(&st.snapshot, &it.children, 0., 0.)
    } else {
        (0., 0.)
    };
    let q = st.quiet_interval(id);
    vec![
        flags,
        w.to_bits(),
        h.to_bits(),
        it.node.width.to_bits(),
        it.node.height.to_bits(),
        q.is_some() as u32,
        q.map_or(0, |p| p.0.to_bits()),
        q.map_or(0, |p| p.1.to_bits()),
    ]
}
pub fn paint(st: &Session, dark: bool, kind: u32, mut v: Vec<u32>) -> Vec<u32> {
    let p = st.dynamic_colours.palette;
    v.extend([
        (kind == Kind::Field as u32) as u32,
        dark as u32,
        p.is_some() as u32,
        p.map_or(0, |p| {
            dynamic_colours::argb_to_rgba(
                p.role(dynamic_colours::MaterialRole::SurfaceContainerHighest, dark),
            )
        }),
    ]);
    v
}
