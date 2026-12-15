pub(crate) mod cells;
mod facts;
mod margin;
use super::support::{Lower, LIST_SUPPORT};
use crate::AdmissionSite;
use exact_plan::{BindingsRow, NodesId, Plan, Value};
use facts::{key, Facts};
use margin::Margin;
mod k {
    include!(concat!(env!("OUT_DIR"), "/lists_ffi.rs"));
}
include!("lists/constants.rs");
#[allow(dead_code)]
pub(crate) mod index {
    include!("lists/index/geometry.rs");
}

impl Facts {
    // A single declaration, optionally with its layout parent. Translate
    // declaration and binding indices back to the caller's table on output.
    fn local(p: &Plan, id: NodesId, column: Option<crate::StyleColumn>) -> Self {
        let n = p.node(id);
        let parent = column.and_then(|_| exact_core_regions::template::layout_parent(p, &n));
        let mut f = Self {
            d: vec![0; 18],
            text: vec![],
        };
        f.d[0] = 1 + parent.is_some() as u32;
        f.d[9] = (column == Some(crate::StyleColumn::Terminal)) as u32;
        f.d[10] = column
            .and_then(crate::vocab::list_row_inset)
            .map_or(facts::NONE, f32::to_bits);
        let mut bindings = vec![];
        let mut events = vec![];
        for (i, node) in std::iter::once(n)
            .chain(parent.map(|x| p.node(x)))
            .enumerate()
        {
            let layout = if i == 0 && parent.is_some() {
                1
            } else {
                facts::NONE
            };
            f.d.extend([
                node.node_type as u32,
                facts::NONE,
                facts::NONE,
                layout,
                facts::NONE,
                bindings.len() as u32,
                node.bindings.len,
                events.len() as u32,
                node.handlers.len,
                crate::sites::button(p, &node) as u32,
            ]);
            bindings.extend(node.bindings.iter());
            events.extend(node.handlers.iter().map(|e| p.handler(e).event as u32));
        }
        f.d[1] = bindings.len() as u32;
        let start = f.d.len();
        let event_start = start + 12 * bindings.len();
        f.d.resize(event_start, 0);
        for i in 0..f.d[0] as usize {
            f.d[25 + 10 * i] += event_start as u32;
        }
        f.d.extend(events);
        for (i, index) in bindings.into_iter().enumerate() {
            let b = p.binding(index);
            let v = f.value(p, crate::literal_value(p, &b).as_ref(), &b, None);
            let at = start + 12 * i;
            f.d[at..at + 12].copy_from_slice(&[
                key(&b),
                b.written as u32,
                v,
                0,
                facts::NONE,
                0,
                facts::NONE,
                facts::NONE,
                facts::NONE,
                v,
                0,
                0,
            ]);
        }
        f
    }
    fn query(&self, op: u32, id: u32, arg: u32) -> Vec<u32> {
        let mut dst = vec![0; self.d.len() + 32 + self.d[3] as usize + self.d[6] as usize];
        loop {
            let n = k::cp_lists_query(&self.d, &self.text, op, id, arg, &mut dst).unwrap();
            if n == u32::MAX {
                dst.resize(dst.len() * 2, 0);
                continue;
            }
            assert_ne!(n, 0, "invalid list facts op {op} id {id}");
            dst.truncate(n as usize);
            return dst;
        }
    }
}
fn basic(p: &Plan) -> Facts {
    Facts::new::<0>(p, None, None, false)
}
pub(super) fn lookup(s: &str) -> Option<Lower> {
    let i = k::cp_lists_lookup(s.as_bytes()).unwrap();
    i.checked_sub(1).map(|i| LIST_SUPPORT[i as usize].1)
}
pub fn uses_window(p: &Plan) -> bool {
    basic(p).query(1, 0, 0)[0] != 0
}
pub(crate) fn enabled(p: &Plan, id: NodesId) -> bool {
    Facts::local(p, id, None).query(2, 0, 0)[0] != 0
}
pub(crate) fn fallback_eager(p: &Plan, id: NodesId) -> bool {
    Facts::local(p, id, None).query(3, 0, 0)[0] != 0
}
pub(crate) fn owned_option(b: &BindingsRow) -> bool {
    k::cp_lists_owned_option(key(b)).unwrap()
}
#[derive(Clone)]
pub(crate) struct Options {
    pub estimate: f64,
    pub initial: usize,
    pub margin: Margin,
    pub follow_end: bool,
}
fn wide(pair: &[u32]) -> u64 {
    pair[0] as u64 | (pair[1] as u64) << 32
}
impl Options {
    pub fn read(p: &Plan, id: NodesId) -> Result<Self, &'static str> {
        let a = basic(p).query(5, id.0, 0);
        if a[0] != 0 {
            return Err(KEYS[a[0] as usize]);
        }
        Ok(Self {
            estimate: f64::from_bits(wide(&a[1..])),
            initial: a[3] as usize,
            follow_end: a[4] != 0,
            margin: Margin([wide(&a[5..]), wide(&a[7..]), a[9] as u64, a[10] as u64]),
        })
    }
}
pub(crate) fn every_value(p: &Plan, b: &BindingsRow, allows: impl Fn(&Value) -> bool) -> bool {
    let literal = crate::literal_value(p, b);
    let accepts = |v: &Value| k::cp_lists_predicate(1, allows(v)).unwrap() == 1;
    match k::cp_lists_predicate(0, literal.is_some()).unwrap() {
        2 => accepts(literal.as_ref().unwrap()),
        3 => {
            let closed = crate::code::closed_values(p, b, |v| accepts(&v).then_some(()));
            k::cp_lists_predicate(2, closed.is_some()).unwrap() == 1
        }
        _ => unreachable!(),
    }
}
pub(crate) fn window_regions(
    p: &Plan,
    contextual: bool,
) -> impl Iterator<Item = (u32, NodesId)> + '_ {
    let a = basic(p).query(7, contextual as u32, 0);
    (0..a[0] as usize).map(move |i| (a[1 + 2 * i], NodesId(a[2 + 2 * i])))
}
pub(super) fn window_arms(
    p: &Plan,
    contextual: bool,
    filled: &mut alloc::collections::BTreeSet<exact_plan::ComponentDefsId>,
) -> Vec<Option<NodesId>> {
    let a = basic(p).query(8, contextual as u32, 0);
    let end = 1 + a[0] as usize;
    filled.extend(
        a[end + 1..]
            .iter()
            .copied()
            .map(exact_plan::ComponentDefsId),
    );
    a[1..end]
        .iter()
        .map(|&v| (v != u32::MAX).then_some(NodesId(v)))
        .collect()
}
pub(super) fn inspect<const SELECT: u32>(
    p: &Plan,
    id: NodesId,
    links: crate::Links,
    host: crate::AdmissionHost,
    count: &mut impl FnMut(String, AdmissionSite),
) {
    let n = p.node(id);
    let (a, node_base, binding_base) = if n.node_type == crate::vocab::NodeType::List as u8 {
        (
            Facts::new::<SELECT>(p, Some((links, host)), None, true).query(9, id.0, 0),
            0,
            0,
        )
    } else {
        (
            Facts::local(p, id, None).query(9, 0, 0),
            id.0,
            n.bindings.start,
        )
    };
    for item in a[1..].chunks_exact(3) {
        let site = match item[1] {
            0 => AdmissionSite::Node(NodesId(node_base + item[2])),
            1 => AdmissionSite::Binding(exact_plan::BindingsId(binding_base + item[2])),
            _ => unreachable!(),
        };
        count(KEYS[item[0] as usize].into(), site);
    }
}
pub(super) fn repair<const SELECT: u32>(missing: &crate::Counts, reason: &mut String) {
    let mut mask = 0;
    for (i, key) in KEYS.iter().enumerate() {
        if missing.contains_key(*key) {
            mask |= 1u64 << i;
        }
    }
    let mut buf = vec![0; ADVICE_BYTES];
    let n = k::cp_lists_repair(mask, SELECT, &mut buf).unwrap();
    reason.push_str(std::str::from_utf8(&buf[..n as usize]).unwrap());
}
pub fn repair_for(key: &str) -> Option<&'static str> {
    let i = k::cp_lists_repair_for(key.as_bytes()).unwrap();
    i.checked_sub(1).map(|at| ADVICE[at as usize])
}
