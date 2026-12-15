use crate::sites_abi::{k, key, row};
use exact_plan::{BindingsRow, NodesId, NodesRow, Plan};
pub fn selected(used: &crate::Counts) -> bool {
    let mut keys = Vec::new();
    let mut sizes = Vec::new();
    for key in used.keys() {
        keys.extend(key.as_bytes());
        sizes.push(key.len().try_into().unwrap());
    }
    k::cp_visibility_selected(&keys, &sizes).unwrap()
}
pub fn declaration(b: &BindingsRow) -> bool {
    k::cp_visibility_declaration(key(b)).unwrap()
}
pub fn at(p: &Plan, id: NodesId) -> bool {
    row(p, &p.node(id), 5, 0, 0) != 0
}
pub fn hidden_label(p: &Plan, n: &NodesRow) -> bool {
    row(p, n, 4, 0, 0) != 0
}
pub fn carried(p: &Plan, n: &NodesRow, b: &BindingsRow) -> bool {
    row(p, n, 6, key(b), 0) != 0
}
