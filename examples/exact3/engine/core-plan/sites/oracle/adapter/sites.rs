use crate::{
    sites_abi::{diagnostic, facts::Facts, k, key, row, word, NONE},
    vocab::PropId,
};
use exact_core::layout_seam::LayoutKind;
use exact_plan::{ArmsId, BindingsId, BindingsRow, NodesId, NodesRow, Opcode, Plan, StrId};

pub fn clock_minutes(value: &str) -> Option<u16> {
    u16::try_from(k::cp_clock_minutes(value.as_bytes()).unwrap()).ok()
}
pub(super) fn enclosing(p: &Plan, n: NodesId) -> Option<NodesId> {
    enclosing_row(p, &p.node(n))
}
pub(super) fn enclosing_row(p: &Plan, n: &NodesRow) -> Option<NodesId> {
    let id = row(p, n, 11, 0, 0);
    (id != NONE).then_some(NodesId(id))
}

pub fn ancestor_nodes(p: &Plan, start: Option<NodesId>, arm: Option<ArmsId>) -> Vec<NodesId> {
    let f = Facts::new(p, None, &[], None, false);
    let dst = f.run(
        7,
        start.map_or(NONE, |x| x.0),
        arm.map_or(NONE, |x| x.0),
        0,
        3 + 2 * p.nodes.len() + p.arms.len(),
    );
    dst[1..1 + dst[0] as usize]
        .iter()
        .copied()
        .map(NodesId)
        .collect()
}
pub(super) fn native_paragraph(
    p: &Plan,
    id: NodesId,
    glyph_sites: &mut Option<std::collections::BTreeSet<u32>>,
) -> bool {
    let provider = glyph_sites.get_or_insert_with(|| {
        crate::tier2_text_promotions(p, &Default::default())
            .into_iter()
            .map(|item| item.node)
            .collect()
    });
    // Project the caller's cache as dense IDs, including an unreachable
    // row for promotions outside this branch. K builds the bitmap.
    let (mut f, at, ids) =
        if let Some((mut f, mut ids)) = Facts::branch(p, &p.node(id), false, false) {
            ids[0] = id.0;
            let mut mapped: Vec<u32> = ids
                .iter()
                .enumerate()
                .filter(|(_, key)| provider.contains(*key))
                .map(|(i, _)| i as u32)
                .collect();
            if mapped.len() < provider.len() {
                mapped.push(f.data[0]);
                let start = f.data[3] as usize;
                f.data
                    .splice(start..start, [NONE, NONE, 0, 0, 0, 0, 0, 0, 0, 0]);
                f.data[0] += 1;
                for i in [3, 17] {
                    f.data[i] += 10;
                }
            }
            (f, 0, mapped)
        } else {
            (
                Facts::new(p, None, &[], None, false),
                id.0,
                provider.iter().copied().collect(),
            )
        };
    assert_eq!(
        k::cp_sites_promote(&ids, f.code.len().try_into().unwrap(), &mut f.data).unwrap(),
        0
    );
    f.run(
        32,
        at,
        0,
        0,
        3 + 2 * f.data[0] as usize + f.data[4] as usize,
    )[0] != 0
}
pub(super) fn foreground_text(p: &Plan, id: NodesId) -> bool {
    row(p, &p.node(id), 24, 0, 0) != 0
}
#[derive(Copy, Clone)]
pub struct Site {
    pub declaration: u32,
    pub node_type: u8,
    pub control: Option<StrId>,
    pub root: bool,
    pub clips: bool,
    pub placeholder_colour: Option<[u32; 2]>,
    pub press: bool,
    #[cfg(exact_native)]
    pub content_sizing: bool,
}
impl Default for Site {
    fn default() -> Self {
        let mut v = [0; 8];
        assert_eq!(k::cp_sites_default(&mut v).unwrap(), 0);
        Self::decode(&v, NodesId(0), None)
    }
}
impl Site {
    pub fn section_header(p: &Plan, id: NodesId) -> bool {
        row(p, &p.node(id), 23, 0, 0) != 0
    }
    pub fn with_styles(
        p: &Plan,
        id: NodesId,
        styles: Option<crate::StyleLink>,
        clips: Option<&'static crate::ClipUnit>,
    ) -> Self {
        let [x, y] = axes(clips, p, &p.node(id));
        let node = p.node(id);
        let f = Facts::local(p, &node);
        let binding = f.scalar(25, 0, 0, 0);
        let pair = styles.and_then(|link| {
            if binding == NONE {
                return None;
            }
            let b = p.binding(BindingsId(node.bindings.start + binding));
            let s = crate::direct(p.code(b.expr), Opcode::Str)?;
            match link(p, &b, &exact_plan::Value::str(p.str(StrId(s))))? {
                crate::Declaration::PlaceholderColour(pair) => Some(pair),
                _ => None,
            }
        });
        let v = f.run(33, 0, x as u32 + 2 * y as u32, pair.map_or(NONE, |_| 0), 8);
        Self::decode(&v, id, pair)
    }
    fn decode(v: &[u32], id: NodesId, pair: Option<[u32; 2]>) -> Self {
        Self {
            declaration: [id.0][v[0] as usize],
            node_type: v[1] as u8,
            control: (v[2] != NONE).then_some(StrId(v[2])),
            root: v[3] != 0,
            clips: v[4] != 0,
            placeholder_colour: pair.filter(|_| v[5] == 0),
            press: v[6] != 0,
            #[cfg(exact_native)]
            content_sizing: v[7] != 0,
        }
    }
    pub fn control<'p>(&self, p: &'p Plan) -> Option<&'p str> {
        let id = k::cp_sites_control_id(self.control.map_or(NONE, |x| x.0), p.strings.len() as u32)
            .unwrap();
        // Preserve the plan pool's panic (including the original index)
        // for a manually constructed Site with a present but invalid id.
        match (id, self.control) {
            (NONE, None) => None,
            (NONE, Some(invalid)) => Some(p.str(invalid)),
            (id, _) => Some(p.str(StrId(id))),
        }
    }
}
pub(super) fn editor_sizing(p: &Plan, n: &NodesRow, b: &BindingsRow) -> bool {
    let w = crate::direct(p.code(b.expr), Opcode::Str).map_or(0, |x| word(p.str(StrId(x))));
    row(p, n, 22, w, 0) != 0
}
pub(super) fn literal_prop(p: &Plan, n: &NodesRow, prop: PropId) -> Option<StrId> {
    let x = row(p, n, 12, prop as u32, 0);
    (x != NONE).then_some(StrId(x))
}
pub fn button_box(p: &Plan, n: &NodesRow) -> bool {
    row(p, n, 13, 0, 0) != 0
}
pub(super) fn dialog_block(p: &Plan, n: &NodesRow) -> bool {
    row(p, n, 14, 0, 0) != 0
}
pub(super) fn popover_block(p: &Plan, n: &NodesRow) -> bool {
    row(p, n, 15, 0, 0) != 0
}
fn layout(x: u32) -> Option<LayoutKind> {
    LayoutKind::ALL.get(x as usize).copied()
}
pub(crate) fn table_part(p: &Plan, n: &NodesRow) -> Option<LayoutKind> {
    layout(row(p, n, 16, 0, 0))
}
pub(super) fn form_control(p: &Plan, n: &NodesRow) -> Option<LayoutKind> {
    layout(row(p, n, 17, 0, 0))
}
pub(super) fn button(p: &Plan, n: &NodesRow) -> bool {
    row(p, n, 18, 0, 0) != 0
}
pub(super) fn progress(p: &Plan, n: &NodesRow) -> Option<LayoutKind> {
    layout(row(p, n, 19, 0, 0))
}
pub(super) fn timed_progress(p: &Plan, n: &NodesRow, missing: &mut impl FnMut(String, usize)) {
    let f = Facts::local(p, n);
    let dst = f.run(34, 0, 0, 0, 1 + n.bindings.len as usize);
    for id in &dst[1..1 + dst[0] as usize] {
        missing(
            diagnostic(
                1,
                crate::catalog::name(crate::catalog::PROPS, *id as u16).unwrap(),
            ),
            1,
        )
    }
}
pub fn needs_clips(p: &Plan, n: &NodesRow) -> bool {
    row(p, n, 20, 0, 0) != 0
}
pub fn bound_overflows(p: &Plan) -> (Vec<bool>, bool) {
    let dst = Facts::new(p, None, &[], None, false).run(8, 0, 0, 0, 2 + p.bindings.len());
    (
        dst[2..2 + dst[0] as usize]
            .iter()
            .map(|x| *x != 0)
            .collect(),
        dst[1] != 0,
    )
}
pub fn bound_overflow(p: &Plan, b: &BindingsRow) -> bool {
    use crate::code::{ExpressionError, Scan};
    let status = match Scan::default().literal(p.code(b.expr)) {
        Ok(_) => 2,
        Err(ExpressionError::Shape) => 0,
        Err(ExpressionError::Opcode(_)) => 1,
    };
    k::cp_bound_overflow(key(b), status).unwrap()
}
fn axes_pair(bits: u32) -> [bool; 2] {
    [bits & 1 != 0, bits & 2 != 0]
}
pub(super) fn axes(clips: Option<&'static crate::ClipUnit>, p: &Plan, n: &NodesRow) -> [bool; 2] {
    let [x, y] = clips.map_or([false; 2], |c| (c.axes)(p, n));
    axes_pair(k::cp_sites_axes(clips.is_some(), x as u32 + 2 * y as u32).unwrap())
}
pub(super) fn horizontal_ports<const LISTS: bool>(p: &Plan, children: &[usize]) -> Vec<bool> {
    Facts::new(p, None, children, None, true)
        .run(9, 0, LISTS as u32, 0, p.nodes.len())
        .into_iter()
        .take(p.nodes.len())
        .map(|x| x != 0)
        .collect()
}
pub(super) fn clip_axes(p: &Plan, n: &NodesRow) -> [bool; 2] {
    axes_pair(row(p, n, 21, 0, 0))
}
pub(super) fn selected_layout_kind<const LISTS: bool, const ROWS: u32>(
    p: &Plan,
    n: &NodesRow,
) -> Option<LayoutKind> {
    let name = crate::ordinal("node", crate::catalog::NODES, n.node_type.into());
    let encode = |lower| match lower {
        Some(crate::support::Lower::Node(k)) => k as u32,
        None => 255,
        _ => 254,
    };
    let flags = encode(crate::support::lookup(&name))
        | (encode(crate::lists::lookup(&name)) << 8)
        | ((LISTS as u32) << 16);
    layout(row(p, n, 29, flags, ROWS))
}
