use crate::graph_input::Graph;
fn visit_graph(mut g: Graph, id: &'static str) -> Result<(), TypeError> {
    let (code, message) = text(k::ct_checks_cycles, &g.words, &g.names, "", "", "");
    if code == 0 {
        return Ok(());
    }
    if code >> 31 != 0 {
        return Err(g.errors[(code & 0x7fff_ffff) as usize].take().unwrap());
    }
    Err(TypeError {
        id,
        message,
        span: g.sites[code as usize - 1],
    })
}
pub(super) fn check_function_cycles(file: &File) -> Result<(), TypeError> {
    visit_graph(Graph::functions(file), "type-fn-recursive")
}
pub(super) fn check_shape_cycles(file: &File, shapes: &Shapes) -> Result<(), TypeError> {
    visit_graph(Graph::shapes(file, shapes), "type-shape-recursive")
}
