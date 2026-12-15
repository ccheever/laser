use crate::display_bridge::{Query, size};
use crate::vocab::StyleId;
use exact_core::layout_seam::eligibility::BoxStyle;
use exact_core::style_ir::{StylePropId as P, StyleValue as V};
use exact_plan::{BindingsId, BindingsRow, NodesId, NodesRow, Opcode, Plan, StrId};

fn flag(op: u32, a: Vec<u32>) -> bool {
    Query::from(a).flag(op)
}
fn maybe(v: u32) -> Option<bool> {
    match v {
        0 => Some(false),
        1 => Some(true),
        2 => None,
        _ => panic!("invalid optional predicate"),
    }
}

fn name(kind: &str, word: Option<&str>, id: u16) -> String {
    let mut q = Query::from(vec![id.into(), word.is_some() as u32, size(kind.len())]);
    q.push(kind);
    q.push(word.unwrap_or(""));
    q.string(39, q.text.len() + 16)
}

pub(super) fn ordinal(kind: &str, rows: &[(u16, &'static str)], id: u16) -> String {
    name(kind, crate::catalog::name(rows, id), id)
}
pub(super) fn binding_name(b: &BindingsRow) -> String {
    let prop = crate::catalog::name(crate::catalog::PROPS, b.id);
    let style = crate::catalog::name(crate::catalog::STYLES, b.id);
    let mut q = Query::from(vec![
        b.kind as u32,
        b.id.into(),
        prop.is_some() as u32,
        style.is_some() as u32,
    ]);
    let mid = q.push(prop.unwrap_or(""));
    q.a.push(mid);
    q.push(style.unwrap_or(""));
    q.string(59, q.text.len() + 20)
}

pub fn style_operand(id: StyleId) -> Option<P> {
    let key = name("style", Some(id.name()), id as u16);
    let primary = crate::support::lookup(&key);
    let encode = |lower: Option<crate::support::Lower>| {
        lower
            .and_then(|l| l.style())
            .map_or(u32::MAX, |p| p.0.into())
    };
    u16::try_from(
        Query::from(vec![
            primary.is_some() as u32,
            encode(primary),
            encode(crate::terminal_style(&key)),
        ])
        .scalar(30),
    )
    .ok()
    .map(P)
}

pub fn unread_style(id: StyleId) -> bool {
    let key = name("style", Some(id.name()), id as u16);
    flag(
        31,
        vec![
            id as u32,
            matches!(
                crate::support::lookup(&key),
                Some(crate::support::Lower::Metadata)
            ) as u32,
        ],
    )
}

fn props(p: &Plan) -> Query {
    Query::from(
        p.bindings
            .iter()
            .flat_map(|b| [b.kind as u32, u32::from(b.id)])
            .collect::<Vec<_>>(),
    )
}
pub fn unread_rows(p: &Plan) -> u32 {
    props(p).scalar(32)
}
pub fn measures_typography(p: &Plan) -> bool {
    props(p).flag(33)
}
pub(super) fn typography_style(b: &BindingsRow) -> bool {
    flag(33, vec![b.kind as u32, b.id.into()])
}
pub(super) fn stacking_style(b: &BindingsRow) -> bool {
    flag(34, vec![b.kind as u32, b.id.into()])
}

fn counts(used: &crate::Counts) -> Query {
    let mut q = Query::default();
    for s in used.keys() {
        let end = q.push(s);
        q.a.push(end)
    }
    q
}
pub fn needs_paint_order(used: &crate::Counts) -> bool {
    counts(used).flag(35)
}
pub fn needs_offset_bases(used: &crate::Counts) -> bool {
    counts(used).flag(36)
}

pub const POSITIONED_VIEWPORT_GEOMETRY: &str = "layout.positioned-viewport-geometry";
fn key(id: u32) -> &'static str {
    static WORDS: [std::sync::OnceLock<String>; 4] = [const { std::sync::OnceLock::new() }; 4];
    WORDS[id as usize].get_or_init(|| Query::from(vec![id]).string(38, 64))
}
pub(super) fn paint_order_key<const SELECT: u32>(links: crate::Links) -> &'static str {
    key(Query::from(vec![SELECT, links.property_mask]).scalar(37))
}

fn direct<'a>(p: &'a Plan, b: &BindingsRow) -> Option<&'a str> {
    crate::direct(p.code(b.expr), Opcode::Str).map(|id| p.str(StrId(id)))
}
fn add(q: &mut Query, p: &Plan, b: &BindingsRow) {
    let lo = size(q.text.len());
    let hi = q.push(direct(p, b).unwrap_or(""));
    q.a.extend([b.kind as u32, b.id.into(), lo, hi])
}
fn label(p: &Plan, n: Option<&NodesRow>, b: Option<&BindingsRow>, select: u32) -> Query {
    let mut q = Query::from(vec![
        n.map_or(0, |n| n.node_type.into()),
        n.map_or(0, |n| n.handlers.len),
        select,
        0,
    ]);
    if let Some(b) = b {
        add(&mut q, p, b)
    } else {
        q.a.extend([0; 4])
    }
    if let Some(n) = n {
        for id in n.bindings.iter() {
            add(&mut q, p, &p.binding(id))
        }
    }
    q
}
pub fn selection_binding(p: &Plan, b: &BindingsRow) -> bool {
    label(p, None, Some(b), 0).flag(20)
}
pub(super) fn outline_none(p: &Plan, b: &BindingsRow) -> bool {
    label(p, None, Some(b), 0).flag(21)
}
pub fn plain_text_style(p: &Plan, n: &NodesRow, b: &BindingsRow) -> Option<bool> {
    maybe(label(p, Some(n), Some(b), 0).scalar(22))
}
pub(super) fn selection_boundary(p: &Plan, n: &NodesRow) -> Option<bool> {
    maybe(label(p, Some(n), None, 0).scalar(23))
}
pub fn uses_text_selection(p: &Plan) -> bool {
    let mut q = label(p, None, None, 0);
    for b in p.bindings.iter() {
        add(&mut q, p, &b)
    }
    q.flag(24)
}
pub fn selectable_text<const SELECT: u32>(p: &Plan, id: NodesId) -> bool {
    label(p, Some(&p.node(id)), None, SELECT).flag(25)
}
fn insertions(p: &Plan) -> impl Iterator<Item = NodesId> + '_ {
    p.regions
        .iter()
        .filter_map(|r| r.parent)
        .chain(p.component_uses.iter().filter_map(|r| r.parent))
        .chain(p.component_slots.iter().filter_map(|r| r.parent))
}
pub fn selectable_group(p: &Plan, id: NodesId, b: &BindingsRow) -> bool {
    let mut q = label(p, Some(&p.node(id)), Some(b), 0);
    let mut parents = vec![id.0];
    parents.extend(
        p.nodes
            .iter()
            .filter_map(|n| n.parent)
            .chain(insertions(p))
            .map(|v| v.0),
    );
    q.a[3] = Query::from(parents).scalar(60);
    q.flag(26)
}
pub fn suppress_focus_ring<const SELECT: u32>(p: &Plan, n: &NodesRow) -> bool {
    label(p, Some(n), None, SELECT).flag(27)
}
pub fn uses_selection_group(p: &Plan) -> bool {
    let mut a = vec![uses_text_selection(p) as u32];
    a.extend(
        p.nodes
            .iter()
            .map(|n| selection_boundary(p, &n).map_or(2, u32::from)),
    );
    flag(28, a)
}

pub(super) fn centered_caption<'a>(
    p: &Plan,
    button: usize,
    text: usize,
    literal: impl Fn(BindingsId) -> Option<&'a crate::translate::Binding>,
) -> bool {
    let n = p.node(NodesId(text as u32));
    let mut a = vec![
        button as u32,
        n.parent.map_or(0, |x| x.0),
        n.node_type.into(),
        n.parent.is_some() as u32,
    ];
    for id in n.bindings.iter() {
        let b = p.binding(id);
        let request = flag(
            57,
            vec![
                a[0],
                a[1],
                a[2],
                a[3],
                b.kind as u32,
                b.id.into(),
                b.written as u32,
            ],
        );
        let (prop, kw) = match request.then(|| literal(id)).flatten() {
            Some(crate::translate::Binding::Style(prop, V::Keyword(kw))) => (prop.0, *kw),
            _ => (u16::MAX, u16::MAX),
        };
        a.extend([
            b.kind as u32,
            b.id.into(),
            b.written as u32,
            prop.into(),
            kw.into(),
        ])
    }
    flag(40, a)
}

pub fn grid_guard_in_scope<const COMPONENTS: bool>(
    p: &Plan,
    arm: Option<exact_plan::ArmsId>,
    owner: exact_plan::ArmsId,
) -> bool {
    if COMPONENTS {
        crate::display_scope::guard_in_scope(p, arm, owner)
    } else {
        crate::display_scope::grid_guard(p, arm, owner, false)
    }
}

pub fn grid_style_links(p: &Plan) -> (bool, bool) {
    let mut a = vec![];
    for b in p.bindings.iter() {
        a.extend([
            b.kind as u32,
            u32::from(b.id),
            direct(p, &b).is_some() as u32,
            0,
        ]);
    }
    let span = exact_core_regions::template::interval(p);
    for n in p.nodes.iter() {
        if crate::regions::in_forest(p, span, n) {
            for id in n.bindings.iter() {
                a[4 * id.0 as usize + 3] = 1
            }
        }
    }
    let v = Query::from(a).scalar(41);
    assert!(v < 4);
    (v & 1 != 0, v & 2 != 0)
}
pub fn grid_templates<'a, const CHOICES: bool>(
    p: &'a Plan,
    b: &BindingsRow,
) -> impl Iterator<Item = (u32, &'a str)> + use<'a, CHOICES> {
    let literal = direct(p, b);
    let arms = CHOICES.then(|| crate::code::string_choice(p, b)).flatten();
    let mut a = vec![
        b.kind as u32,
        b.id.into(),
        b.expr.offset,
        literal.is_some() as u32,
        CHOICES as u32,
        arms.is_some() as u32,
    ];
    for (off, s) in arms.unwrap_or([(0, ""); 2]) {
        a.extend([off, token(p, s)])
    }
    Query::from(a).words(42, 2).into_iter().map(move |id| {
        let pos = id as usize;
        let word = u32::from_le_bytes(p.code[pos..pos + 4].try_into().unwrap());
        (id, p.str(StrId(word)))
    })
}
pub fn grid_template_id<const CHOICES: bool>(p: &Plan, b: &BindingsRow, word: &str) -> Option<u32> {
    let mut q = Query::from(vec![size(word.len())]);
    q.push(word);
    for (id, s) in grid_templates::<CHOICES>(p, b) {
        let end = q.push(s);
        q.a.extend([id, end])
    }
    let v = q.scalar(43);
    (v != u32::MAX).then_some(v)
}
pub fn grid_column_count<const CHOICES: bool>(
    p: &Plan,
    b: &BindingsRow,
    columns: fn(&str) -> Option<usize>,
) -> Option<usize> {
    let mut a = vec![];
    for (_, s) in grid_templates::<CHOICES>(p, b) {
        let reply = columns(s);
        let val = reply.unwrap_or(0) as u64;
        a.extend([reply.is_some() as u32, val as u32, (val >> 32) as u32]);
        if reply.is_none() {
            break;
        }
    }
    let w = Query::from(a).words(44, 2);
    Some((u64::from(*w.first()?) | (u64::from(w[1]) << 32)) as usize)
}
pub(super) fn solver_gaps(
    p: &Plan,
    styles: Option<&crate::StyleUnit>,
    boxes: &[BoxStyle],
    parent: impl Fn(usize) -> Option<usize>,
    gap: impl FnMut(&'static str),
) {
    exact_core::layout_seam::eligibility::solver_gaps(
        boxes,
        parent,
        |node| {
            let grid = styles?.grid?;
            let mut a = vec![];
            for id in p.node(NodesId(size(node))).bindings.iter() {
                let b = p.binding(id);
                a.extend([b.kind as u32, b.id.into(), id.0]);
            }
            let id = Query::from(a).scalar(45);
            if id == u32::MAX {
                return None;
            }
            (grid.columns)(p, &p.binding(BindingsId(id)))
        },
        gap,
    )
}

fn token(p: &Plan, s: &str) -> u32 {
    crate::theme::any_token(p, s).is_some() as u32
}
fn terminal(c: Option<crate::StyleColumn>) -> u32 {
    (c == Some(crate::StyleColumn::Terminal)) as u32
}

pub fn unsupported_blocks<const OPTIONAL: bool>(
    p: &Plan,
    choice: &dyn Fn(BindingsId) -> Option<bool>,
    column: Option<crate::StyleColumn>,
    refuse: &mut dyn FnMut(BindingsId),
) {
    use exact_plan::{SlotsId, Value};
    let mut q = Query::from(vec![
        token(p, "block"),
        token(p, "none"),
        terminal(column),
        size(p.nodes.len()),
    ]);
    for n in p.nodes.iter() {
        q.a.extend([
            n.parent.map_or(u32::MAX, |id| id.0),
            n.node_type.into(),
            n.bindings.len,
        ]);
        let mut choices = n
            .bindings
            .iter()
            .scan(false, |done, id| {
                if *done {
                    None
                } else {
                    let v = choice(id);
                    *done = v.is_some();
                    Some(v)
                }
            })
            .fuse();
        for id in n.bindings.iter() {
            let b = p.binding(id);
            let candidate = choices.next().flatten();
            let v = crate::literal_value(p, &b);
            let s = v.as_ref().and_then(Value::as_str);
            let lo = size(q.text.len());
            let hi = q.push(s.unwrap_or(""));
            q.a.extend([
                id.0,
                b.kind as u32,
                b.id.into(),
                candidate.map_or(2, u32::from),
                v.as_ref().and_then(Value::as_number).is_some() as u32,
                s.map_or(0, |s| token(p, s)),
                lo,
                hi,
            ]);
            let slot = crate::direct(p.code(b.expr), Opcode::LoadSlot).map(SlotsId);
            if let Some(slot) = slot {
                let ty = p.slot(slot).ty;
                q.a.extend([
                    1,
                    crate::code::external_slot(p, slot) as u32,
                    (p.route_hold_slot() == Some(slot)) as u32,
                    Value::str("block").conforms(p, ty) as u32,
                    Value::str("none").conforms(p, ty) as u32,
                    0,
                ]);
            } else {
                q.a.extend([
                    0,
                    0,
                    0,
                    0,
                    0,
                    (candidate.is_some() && crate::code::local_display_guard::<OPTIONAL>(p, &b))
                        as u32,
                ]);
            }
        }
    }
    q.a.extend(insertions(p).map(|id| id.0));
    for id in q.words(46, p.nodes.len() * 4) {
        refuse(BindingsId(id))
    }
}

pub(super) fn percent_block_offset<const SELECT: u32>(
    p: &Plan,
    b: &BindingsRow,
    style: Option<&crate::StyleUnit>,
) -> bool {
    if !flag(58, vec![b.kind as u32, b.id.into()]) {
        return false;
    }
    let mut a = vec![b.kind as u32, b.id.into(), 0];
    let proven = crate::code::guarded_values::<SELECT>(p, b, |v| {
        let value = (style?.parse)(p, b, &v)?;
        a.extend(match value {
            crate::Declaration::Set(V::Percent(n)) => [1, n as u32],
            crate::Declaration::Set(V::Calc(c)) => [2, c.basis_points as u32],
            _ => [0, 0],
        });
        Some(())
    });
    a[2] = proven.is_some() as u32;
    flag(50, a)
}

pub struct OffsetLink {
    pub(crate) covers: fn(&mut OffsetBases, &Plan, &NodesRow, crate::StyleLink, bool) -> bool,
    pub(crate) record: fn(OffsetBases, &mut crate::Admission),
}
pub const OFFSET_BASES: OffsetLink = OffsetLink {
    covers: OffsetBases::covers,
    record: OffsetBases::record,
};

fn scalar(v: V) -> [u32; 3] {
    match v {
        V::Length(x) => [1, x as u32, 0],
        V::Percent(x) => [2, x as u32, 0],
        V::Calc(x) => [3, x.length as u32, x.basis_points as u32],
        V::Rem(x) => [4, x, 0],
        V::Auto => [5, 0, 0],
        V::Points(x) => [6, x, 0],
        _ => [0, 0, 0],
    }
}

fn offset_box(
    p: &Plan,
    node: &NodesRow,
    parse: crate::StyleLink,
    terminal: bool,
    parent: Option<u32>,
    cache: &mut [u32],
) -> u32 {
    let mut q = Query::default();
    q.a.extend(parent);
    q.a.extend([
        node.parent.map_or(u32::MAX, |p| p.0),
        node.arm.is_some() as u32,
        node.surface.is_some() as u32,
        node.node_type.into(),
        node.bindings.len,
    ]);
    for id in node.bindings.iter() {
        let b = p.binding(id);
        let v = crate::literal_value(p, &b);
        let s = v.as_ref().and_then(|v| v.as_str());
        let lo = size(q.text.len());
        let hi = q.push(s.unwrap_or(""));
        q.a.extend([
            b.kind as u32,
            b.id.into(),
            b.written as u32,
            v.is_some() as u32,
            s.map_or(0, |s| token(p, s)),
            lo,
            hi,
            2,
        ]);
    }
    let (op, base) = if parent.is_some() { (52, 6) } else { (51, 5) };
    loop {
        let reply = q.run(op, cache, &mut []);
        if reply <= 2 {
            return reply;
        }
        assert_ne!(reply, u32::MAX);
        let index = reply - 3;
        let b = p.binding(BindingsId(node.bindings.start + index));
        let prop = Query::from(vec![b.kind as u32, b.id.into()]).scalar(53);
        let witness = crate::code::offset_values(p, &b, terminal, |value| {
            let exact = crate::baked::scalar(P(prop as u16), value, None)?;
            let mut args = vec![prop];
            args.extend(scalar(exact));
            if !flag(61, vec![prop, args[1]]) {
                return None;
            }
            args.extend(match parse(p, &b, value)? {
                crate::Declaration::Set(x) => scalar(x),
                _ => [0; 3],
            });
            flag(54, args).then_some(())
        });
        q.a[base + index as usize * 8 + 7] = witness as u32;
    }
}
#[derive(Default)]
pub(super) struct OffsetBases(Vec<u32>);
impl OffsetBases {
    fn covers(
        &mut self,
        p: &Plan,
        node: &NodesRow,
        parse: crate::StyleLink,
        terminal: bool,
    ) -> bool {
        self.0.resize(p.nodes.len(), 0);
        let mut result = offset_box(p, node, parse, terminal, None, &mut self.0);
        if result == 2 {
            let parent = node.parent.unwrap();
            result = offset_box(
                p,
                &p.node(parent),
                parse,
                terminal,
                Some(parent.0),
                &mut self.0,
            );
        }
        assert!(result <= 1);
        result == 1
    }
    fn record(mut self, admission: &mut crate::Admission) {
        let count = Query::default().run(55, &mut self.0, &mut []);
        admission.count(key(3).into(), count as usize, true);
    }
}

pub(super) fn positioned_gaps<const SELECT: u32>(
    p: &Plan,
    links: crate::Links,
    boxes: &[BoxStyle],
    children: &[usize],
    layout_parent: impl Fn(usize) -> Option<usize>,
    mut gap: impl FnMut(&'static str),
) -> usize {
    use exact_core::{
        layout_seam::eligibility::{PositionedGap, paint_gaps},
        style_ir::literal,
    };
    let mut q = Query::from(vec![
        SELECT,
        links.property_mask,
        terminal(links.style_column),
        size(p.nodes.len()),
        size(p.regions.len()),
        size(p.component_uses.len()),
        0,
    ]);
    q.a.extend(
        p.regions
            .iter()
            .map(|r| r.parent.map_or(u32::MAX, |id| id.0)),
    );
    q.a.extend(
        p.component_uses
            .iter()
            .map(|r| r.parent.map_or(u32::MAX, |id| id.0)),
    );
    paint_gaps(boxes, layout_parent, |i, reason| {
        let tag = match reason {
            PositionedGap::PaintOrder => 0,
            PositionedGap::ViewportGeometry { constrained } => 1 + constrained as u32,
        };
        q.a.extend([size(i), tag]);
        q.a[6] += 1;
    });
    for (i, n) in p.nodes.iter().enumerate() {
        q.a.extend([
            n.parent.map_or(u32::MAX, |p| p.0),
            n.arm.is_some() as u32,
            n.surface.is_some() as u32,
            n.node_type.into(),
            size(children[i]),
            boxes[i].viewport_with_zero_minima() as u32,
            crate::lists::enabled(p, NodesId(size(i))) as u32,
            crate::sites::dialog_block(p, &n) as u32,
            n.bindings.len,
        ]);
        for id in n.bindings.iter() {
            let b = p.binding(id);
            let prop = StyleId::from_bit(b.id.into()).and_then(style_operand);
            let v = crate::literal_value(p, &b);
            let s = v.as_ref().and_then(|v| v.as_str());
            let lo = size(q.text.len());
            let hi = q.push(s.unwrap_or(""));
            let kw = s.and_then(|s| literal::value_in(prop?, literal::Literal::Str(s), None));
            let bp = s.and_then(|s| literal::basis_points(s.strip_suffix('%')?));
            q.a.extend([
                b.kind as u32,
                b.id.into(),
                prop.map_or(0, |p| p.0.into()),
                v.is_some() as u32,
                s.map_or(0, |s| token(p, s)),
                lo,
                hi,
                (v.as_ref().and_then(|v| v.as_number()) == Some(0.)) as u32,
                kw.is_some() as u32,
                bp.unwrap_or(-1) as u32,
            ]);
        }
    }
    let w = q.words(56, 1 + q.a[6] as usize + 3 * p.nodes.len());
    for &id in &w[1..] {
        gap(key(id))
    }
    w[0] as usize
}
