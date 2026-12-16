pub fn gesture(plan: &exact_plan::Plan) -> (Vec<u8>, Vec<u8>, Vec<u8>) {
    let nodes = plan
        .nodes
        .iter()
        .map(|n| exact_apple_stamp::gesture::has_gesture(plan, &n) as u8)
        .collect();
    let events = plan.handlers.iter().map(|h| h.event as u8).collect();
    let bindings = plan
        .bindings
        .iter()
        .flat_map(|b| {
            let [lo, hi] = b.id.to_le_bytes();
            [b.kind as u8, lo, hi]
        })
        .collect();
    (nodes, events, bindings)
}

use exact_apple_stamp::plist::{EntitlementsOptions, PlistOptions};
pub fn field(data: &mut Vec<u8>, tag: u8, s: &str) {
    data.push(tag);
    data.extend(u32::try_from(s.len()).unwrap().to_le_bytes());
    data.extend(s.as_bytes());
}
pub fn info(o: &PlistOptions) -> (Vec<u8>, u32) {
    let mut d = Vec::new();
    let mut add = |tag, s: &str| field(&mut d, tag, s);
    add(1, &o.bundle_id);
    add(2, &o.executable_name);
    add(3, &o.bundle_name);
    if let Some(s) = &o.display_name {
        add(4, s);
    }
    add(5, &o.build_version);
    add(6, &o.short_version);
    for alt in &o.alternative_names {
        add(7, &alt.name);
        if let Some(s) = &alt.pronunciation {
            add(8, s);
        }
    }
    add(9, &o.minimum_os);
    for s in &o.authentication_schemes {
        add(11, s);
    }
    for s in &o.url_schemes {
        add(12, s);
    }
    if let Some(s) = &o.sdk {
        for (i, v) in [
            &s.name,
            &s.build,
            &s.platform_name,
            &s.platform_version,
            &s.xcode,
            &s.xcode_build,
        ]
        .iter()
        .enumerate()
        {
            add(13 + u8::try_from(i).unwrap(), v);
        }
    }
    for s in &o.orientations {
        add(19, s);
    }
    if let Some(s) = &o.user_interface_style {
        add(20, s);
    }
    if let Some(s) = &o.category {
        add(21, s);
    }
    for s in &o.query_schemes {
        add(22, s);
    }
    for s in &o.icon_files {
        add(23, s);
    }
    for s in &o.app_fonts {
        add(24, s);
    }
    if let Some(s) = &o.local_network_usage {
        add(25, s);
    }
    for (k, v) in &o.usage_descriptions {
        add(26, k);
        add(27, v);
    }
    let flags = (o.status_bar_hidden as u32)
        | ((o.multiple_scenes as u32) << 1)
        | ((o.allows_local_networking as u32) << 2)
        | ((o.allows_arbitrary_loads as u32) << 3)
        | ((o.high_refresh as u32) << 4)
        | ((o.game_mode as u32) << 5);
    (d, flags)
}
pub fn ent(o: &EntitlementsOptions) -> Vec<u8> {
    let mut d = Vec::new();
    for s in &o.associated_domains {
        field(&mut d, 1, s);
    }
    for s in &o.keychain_access_groups {
        field(&mut d, 2, s);
    }
    d
}
pub fn ids(hosts: &[exact_apple_stamp::host_manifest::HostTemplate]) -> Vec<u8> {
    let mut d = Vec::new();
    for h in hosts {
        d.extend(u32::try_from(h.id.len()).unwrap().to_le_bytes());
        d.extend(h.id.as_bytes());
    }
    d
}

pub fn icons(p: &exact_plan::Plan) -> Vec<(&str, &str, &str, &str)> {
    let s = |id: exact_plan::StrId| p.strings.get(id.0 as usize).unwrap_or("");
    p.icons
        .iter()
        .map(|r| (s(r.sf), s(r.svg), s(r.path.raw_for_icon()), s(r.view_box)))
        .collect()
}
pub fn privacy(
    grants: &[&str],
    host: &[exact_apple_stamp::host_manifest::RequiredPrivacyApi],
) -> Vec<u8> {
    let mut d = vec![];
    for g in grants {
        field(&mut d, 1, g);
    }
    for api in host {
        field(&mut d, 2, &api.category);
        for r in &api.reasons {
            field(&mut d, 3, r);
        }
    }
    d
}
pub fn grants(p: &exact_plan::Plan) -> (Vec<u8>, Vec<u8>, bool) {
    let mut d = vec![];
    for f in &p.fetches {
        field(&mut d, 1, p.str(f.origin));
    }
    for m in &p.modules {
        field(&mut d, 2, p.str(m.package));
    }
    (
        d,
        p.slots.iter().map(|s| s.persist as u8).collect(),
        exact_core_plan::clipboard_writer_required(p),
    )
}

pub fn candidates(plan: &exact_plan::Plan) -> Vec<u8> {
    let mut d = vec![];
    for (sf, name, path, bounds) in icons(plan) {
        field(&mut d, 1, name);
        field(&mut d, 2, path);
        field(&mut d, 3, bounds);
        field(&mut d, 4, sf);
    }
    d
}

// Tape transport from vector/oracle/plans.rs. The lower_plan producer
// remains an upstream Exact3 dependency.
pub fn drawings(p: &exact_plan::Plan) -> (Vec<u32>, Vec<u8>) {
    use exact_vector::record::*;
    fn segments(segs: &[Seg]) -> Vec<u32> {
        let mut a = vec![u32::try_from(segs.len()).expect("length exceeds u32")];
        for s in segs {
            match *s {
                Seg::Move(x, y) => a.extend([0, x.to_bits(), y.to_bits()]),
                Seg::Line(x, y) => a.extend([1, x.to_bits(), y.to_bits()]),
                Seg::Cubic(x, y, b, c, d, e) => {
                    a.push(2);
                    a.extend([x, y, b, c, d, e].map(f32::to_bits));
                }
                Seg::Close => a.push(3),
            }
        }
        a
    }
    fn paint(p: Paint) -> [u32; 3] {
        match p {
            Paint::None => [0, 0, 0],
            Paint::Current => [1, 0, 0],
            Paint::Row(i) => [4, u32::try_from(i).expect("paint row exceeds u32"), 0],
            Paint::Color { light, dark } => [3, light, dark],
        }
    }
    fn geometry(g: &Geometry) -> (u32, Vec<u32>) {
        match *g {
            Geometry::Path(ref s) => (1, segments(s)),
            Geometry::Ellipse { cx, cy, rx, ry } => {
                (2, [cx, cy, rx, ry].map(f32::to_bits).to_vec())
            }
            Geometry::Rect { x, y, w, h, rx, ry } => {
                (3, [x, y, w, h, rx, ry].map(f32::to_bits).to_vec())
            }
        }
    }
    fn record(r: &Record) -> Vec<u32> {
        let flags = r.view_box.is_some() as u32 + 2 * r.slice as u32 + 4 * r.label.is_some() as u32;
        let mut t = vec![
            flags,
            match r.align {
                Align::None => 0,
                Align::Fit(x, y) => (1 + x + 3 * y) as u32,
            },
            u32::try_from(r.nodes.len()).expect("length exceeds u32"),
            u32::try_from(r.rows.len()).expect("length exceeds u32"),
        ];
        if let Some(v) = r.view_box {
            t.extend(v.map(f32::to_bits));
        }
        if let Some(s) = &r.label {
            t.push(u32::try_from(s.len()).expect("length exceeds u32"));
            t.extend(s.bytes().map(u32::from));
        }
        for n in &r.nodes {
            let (kind, points) = n
                .shape
                .as_ref()
                .map(|s| geometry(&s.geometry))
                .unwrap_or_default();
            t.extend([
                match n.parent {
                    Some(65535) => 65536,
                    Some(i) => u32::try_from(i).expect("row index exceeds u32"),
                    None => 65535,
                },
                kind,
                n.transform.is_some() as u32,
            ]);
            if let Some(v) = n.transform {
                t.extend(v.map(f32::to_bits));
            }
            t.push(n.opacity.to_bits());
            if let Some(s) = &n.shape {
                t.extend(paint(s.fill));
                t.extend([s.fill_opacity.to_bits(), s.even_odd as u32]);
                t.extend(paint(s.stroke));
                t.extend([
                    s.width.to_bits(),
                    s.cap as u32,
                    s.join as u32,
                    s.miter.to_bits(),
                    u32::try_from(s.dashes.len()).expect("length exceeds u32"),
                ]);
                t.extend(s.dashes.iter().map(|x| x.to_bits()));
                t.extend([s.dash_offset.to_bits(), s.stroke_opacity.to_bits()]);
                t.extend(points);
            }
        }
        for row in &r.rows {
            t.extend([row.site, row.what as u32]);
        }
        t
    }
    let (records, rejected) = exact_vector::lower::lower_plan(p, None);
    let mut words = vec![];
    let mut refused = vec![];
    for r in rejected {
        refused.extend(r.site.to_le_bytes());
        for s in [r.what, r.fix] {
            refused.extend(u32::try_from(s.len()).unwrap().to_le_bytes());
            refused.extend(s.as_bytes());
        }
    }
    for r in records {
        let tape = record(&r.record);
        words.extend([r.site, u32::try_from(tape.len()).unwrap()]);
        words.extend(tape);
    }
    (words, refused)
}
// Font loan projection from engine/core-link/oracle/projection.rs.
use exact_plan::Plan;
#[derive(Default)]
pub(crate) struct Query {
    pub a: Vec<u32>,
    pub text: Vec<u8>,
}

pub(crate) fn size(n: usize) -> u32 {
    n.try_into().expect("table length exceeds u32")
}

impl Query {
    pub fn push(&mut self, s: &str) -> u32 {
        self.text.extend_from_slice(s.as_bytes());
        size(self.text.len())
    }
}
pub fn font_rows(p: &Plan) -> Query {
    let mut q = Query::default();
    q.a.extend([size(p.stacks.len()), size(p.families.len())]);
    for fam in &p.families {
        let start = size(q.text.len());
        let end = q.push(p.str(fam.name));
        q.a.extend([start, end]);
    }
    for stack in &p.stacks {
        q.a.push(stack.members.len);
        for id in stack.members.iter() {
            let m = p.stack_member(id);
            q.a.extend([m.kind as u32, m.family.map_or(u32::MAX, |x| x.0)]);
        }
    }
    for fam in &p.families {
        q.a.push(fam.faces.len);
        for id in fam.faces.iter() {
            let f = p.face(id);
            let start = size(q.text.len());
            let end = q.push(p.str(f.source));
            q.a.extend([
                start,
                end,
                f.weight.into(),
                f.weight_max.into(),
                u32::from(f.italic),
            ]);
        }
    }
    q
}

// module-schema length/tag rows for check_ota_containment. All enum
// discriminants come from the schema's field order.
pub fn surface_rows(
    linked: &exact_module_schema::closure::ArtifactSurfaceSet,
    candidate: &exact_module_schema::closure::ArtifactSurfaceSet,
) -> Vec<u8> {
    fn row(out: &mut Vec<u8>, tag: u8, body: impl FnOnce(&mut Vec<u8>)) {
        let start = out.len();
        out.extend([0, 0, 0, 0, tag]);
        body(out);
        let size = u32::try_from(out.len() - start - 4).unwrap();
        out[start..start + 4].copy_from_slice(&size.to_le_bytes());
    }
    fn text(out: &mut Vec<u8>, s: &str) {
        row(out, 1, |o| o.extend(s.as_bytes()))
    }
    let mut result = Vec::new();
    row(&mut result, 7, |o| {
        for set in [linked, candidate] {
            row(o, 6, |o| {
                row(o, 7, |o| {
                    row(o, 2, |o| o.extend((set.artifact_kind as u64).to_le_bytes()));
                    text(o, &set.artifact_id);
                    row(o, 6, |o| {
                        for e in &set.entries {
                            row(o, 7, |o| {
                                for s in [&e.package_id, &e.provider, &e.slice, &e.symbol_kind] {
                                    text(o, s);
                                }
                                row(o, 6, |o| {
                                    for command in &e.view_commands {
                                        text(o, command)
                                    }
                                });
                                text(o, &e.symbol_name);
                                text(o, &e.target_schema_digest);
                            });
                        }
                    });
                    text(o, &set.surface_digest);
                })
            })
        }
    });
    result
}

// Serialize an existing Value for transport without recursively walking
// nested containers on the native stack. K inspects the resulting values.
pub fn value_bytes(root: &serde_json::Value) -> Vec<u8> {
    use serde_json::Value;
    enum Item<'a> {
        Visit(&'a Value),
        Key(&'a str),
        Byte(u8),
    }
    use Item::*;
    let mut out = vec![];
    let mut todo = vec![Visit(root)];
    while let Some(item) = todo.pop() {
        match item {
            Byte(b) => out.push(b),
            Key(s) => serde_json::to_writer(&mut out, s).unwrap(),
            Visit(Value::Array(a)) => {
                out.push(b'[');
                todo.push(Byte(b']'));
                for (i, v) in a.iter().enumerate().rev() {
                    todo.push(Visit(v));
                    if i > 0 {
                        todo.push(Byte(b','));
                    }
                }
            }
            Visit(Value::Object(m)) => {
                out.push(b'{');
                todo.push(Byte(b'}'));
                for (i, (k, v)) in m.iter().enumerate().rev() {
                    todo.extend([Visit(v), Byte(b':'), Key(k)]);
                    if i > 0 {
                        todo.push(Byte(b','));
                    }
                }
            }
            Visit(v) => serde_json::to_writer(&mut out, v).unwrap(),
        }
    }
    out
}

// A doubling step must not skip the last representable ABI length.
pub fn next_capacity(current: usize) -> usize {
    let n = u32::try_from(current).expect("workspace exceeds u32");
    assert!(n < u32::MAX, "workspace exceeds u32");
    n.saturating_mul(2) as usize
}
