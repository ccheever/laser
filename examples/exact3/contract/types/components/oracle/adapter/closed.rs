use crate::{
    cp::{ask, k, text},
    cp_input as input, Types,
};
use contract_syntax::{Attr, File};
use std::collections::BTreeSet;

fn attr(a: &Attr) -> bool {
    let x = input::attr(a);
    text(k::ct_components_attr, &x.p, &x.a, &a.name, "", "").0 != 0
}
fn choose(x: &input::Tape) -> Vec<usize> {
    let (_, bytes) = ask(k::ct_components_closed, &x.p, x.a.as_bytes(), "", "", &[]);
    bytes
        .chunks_exact(4)
        .map(|b| u32::from_le_bytes(b.try_into().unwrap()) as usize)
        .collect()
}
pub(crate) fn select_unexpanded(file: &File, types: &Types) -> BTreeSet<String> {
    let mut x = input::graph(file, types);
    let requests = choose(&x);
    if requests.is_empty() {
        return BTreeSet::new();
    }
    for i in requests {
        let data = input::candidate(file, &file.components[i], &types.components[i], attr);
        x.p[10 + 11 * i + 4] = text(k::ct_components_candidate, &data.p, &data.a, "", "", "").0
    }
    x.p[8] = 1;
    choose(&x)
        .into_iter()
        .map(|i| file.components[i].name.clone())
        .collect()
}
