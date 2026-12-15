use super::tree_view::View;
use crate::{NameSpans, Span, VNextSyntax};
use std::collections::BTreeMap;
const NONE: u32 = u32::MAX;
pub(crate) fn handle(present: bool) -> u32 {
    if present { 0 } else { NONE }
}
pub(crate) fn project(names: &NameSpans) -> (View<'static>, u32, u32) {
    let mut v = View::default();
    let collection = names.collections.as_ref().map_or(NONE, |c| {
        v.row(
            60,
            0,
            &[
                u32::try_from(c.declarations.len()).unwrap(),
                u32::try_from(c.writes.len()).unwrap(),
                u32::try_from(c.reads.len()).unwrap(),
            ],
        )
    });
    let meta = names.vnext.as_ref().map_or(NONE, |m| {
        v.row(
            84,
            0,
            &[
                u32::try_from(m.prop_defaults.len()).unwrap(),
                u32::try_from(m.enum_vocabs.len()).unwrap(),
                u32::try_from(m.refinements.len()).unwrap(),
                u32::try_from(m.fragments.len()).unwrap(),
                u32::try_from(m.named_slots.len()).unwrap(),
                u32::try_from(m.chrome.len()).unwrap(),
                u32::try_from(m.asserts.len()).unwrap(),
                u32::try_from(m.assert_scenarios.len()).unwrap(),
                u32::try_from(m.previews.len()).unwrap(),
                handle(m.app.is_some()),
                u32::try_from(m.holes.len()).unwrap(),
                u32::try_from(m.api_aliases.len()).unwrap(),
                u32::try_from(m.source_shapes.len()).unwrap(),
                u32::try_from(m.data_decls.len()).unwrap(),
                u32::try_from(m.route_static_pages.len()).unwrap(),
            ],
        )
    });
    let id = v.row(16, 0, &[0, 0, 0, 0, 0, collection, meta]);
    let file = v.row(20, 0, &[id]);
    (v, id, file)
}
pub(crate) fn vnext(names: &NameSpans, id: u32) -> Option<&VNextSyntax> {
    (id != NONE).then(|| names.vnext.as_deref().unwrap())
}
pub(crate) fn pair_keys<'a>(it: impl Iterator<Item = (&'a str, &'a str)>) -> (Vec<u8>, Vec<u32>) {
    let mut keys = vec![];
    let mut ends = vec![];
    for (a, b) in it {
        for s in [a, b] {
            keys.extend(s.as_bytes());
            ends.push(u32::try_from(keys.len()).unwrap());
        }
    }
    (keys, ends)
}
// BTree keys are already sorted. Preserve byte order across tuple boundaries.
pub(crate) trait Key {
    fn pack(&self, buf: &mut Vec<u8>);
}
impl Key for Span {
    fn pack(&self, buf: &mut Vec<u8>) {
        for n in [self.line, self.col, self.end_col, self.source_id] {
            buf.extend(n.to_be_bytes())
        }
    }
}
impl Key for String {
    fn pack(&self, buf: &mut Vec<u8>) {
        buf.extend(self.as_bytes())
    }
}
impl Key for (String, String) {
    fn pack(&self, buf: &mut Vec<u8>) {
        for c in self.0.bytes() {
            buf.extend([1, c]);
        }
        buf.push(0);
        self.1.pack(buf);
    }
}
fn select<T>(mut values: Vec<Option<T>>, order: &[u32]) -> Vec<T> {
    order
        .iter()
        .map(|&i| values[i as usize].take().unwrap())
        .collect()
}
pub(crate) fn map<K: Key + Ord, T>(field: u32, left: &mut BTreeMap<K, T>, right: BTreeMap<K, T>) {
    let (mut bytes, mut ends) = (vec![], vec![]);
    for key in left.keys().chain(right.keys()) {
        key.pack(&mut bytes);
        ends.push(bytes.len().try_into().unwrap());
    }
    let mut order = vec![0; ends.len()];
    let n = if field == NONE {
        tree_ffi::cs_tree_merge_map(
            &bytes,
            &ends,
            u32::try_from(left.len()).unwrap(),
            &mut order,
        )
    } else {
        tree_ffi::cs_v_next_syntax_extend(
            field,
            u32::try_from(left.len()).unwrap(),
            u32::try_from(right.len()).unwrap(),
            &bytes,
            &ends,
            &mut order,
        )
    }
    .unwrap();
    let values = std::mem::take(left)
        .into_iter()
        .chain(right)
        .map(Some)
        .collect();
    *left = select(values, &order[..n as usize]).into_iter().collect();
}
pub(crate) fn list<T>(field: u32, left: &mut Vec<T>, right: Vec<T>) {
    let mut order = vec![0; left.len() + right.len()];
    let n = if field == NONE {
        tree_ffi::cs_tree_concat(
            u32::try_from(left.len()).unwrap(),
            u32::try_from(right.len()).unwrap(),
            &mut order,
        )
    } else {
        tree_ffi::cs_v_next_syntax_extend(
            field,
            u32::try_from(left.len()).unwrap(),
            u32::try_from(right.len()).unwrap(),
            &[],
            &[],
            &mut order,
        )
    }
    .unwrap();
    let values = std::mem::take(left)
        .into_iter()
        .chain(right)
        .map(Some)
        .collect();
    *left = select(values, &order[..n as usize]);
}
pub(crate) fn app<T>(left: &mut Option<T>, right: Option<T>) {
    let mut both = left.take().into_iter().collect();
    list(9, &mut both, right.into_iter().collect());
    *left = both.pop();
}
pub(crate) fn refinement_args(t: &crate::RefinementTarget) -> (u32, &str, &str, &str) {
    use crate::RefinementTarget::*;
    match t {
        ShapeField { shape, field } => (0, shape, field, ""),
        Prop { component, prop } => (1, component, prop, ""),
        State { component, state } => (2, component, state, ""),
        FnParam { func, param } => (3, func, param, ""),
        FnRet { func } => (4, func, "", ""),
        ActionParam {
            component,
            action,
            param,
        } => (5, component, action, param),
        Data { name } => (6, name, "", ""),
    }
}
