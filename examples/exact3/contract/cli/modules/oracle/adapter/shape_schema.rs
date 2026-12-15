#[cfg(test)]
use serde_json::json;
#[cfg(test)]
use crate::modules::store::Doc;
#[cfg(test)]
include!("modules/ordered.rs");
#[cfg(test)]
fn schema(
    name: &str,
    shapes: &std::collections::HashMap<String, contract_syntax::ShapeDecl>,
) -> Result<OrderedSchema, String> {
    let mut d = crate::modules::store::Doc::default();
    let key = d.text(name);
    let list = d.map(&shapes.values().collect::<Vec<_>>(), |d, s| d.shape(s));
    let root = d.row(0, 3, &[key, list]);
    let (result, id, status) = d.run(6, root);
    if status == 1 {
        Err(result.string(id))
    } else {
        Ok(result.schema_value(id))
    }
}
