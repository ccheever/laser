use crate::{
    pa::{k, text},
    pa_input::resources,
    File, Sink, TypeError, Types,
};
pub(crate) fn host_rows_by_placement(
    file: &File,
    types: &Types,
    expanded: &contract_syntax::Expanded,
    sink: &mut Sink,
) {
    let mut x = resources(expanded);
    for row in &expanded.owned {
        x.p[0] = types.shapes.route_components.contains(&row.component) as u32;
        let (op, message) = text(
            k::ct_patterns_owned,
            &x.p,
            &x.a,
            &row.name,
            &row.component,
            file.components.first().map_or("", |c| c.name.as_str()),
        );
        if op != 0 {
            sink.push(TypeError {
                id: "type-child-resource",
                message,
                span: row.span,
            })
        }
    }
}
