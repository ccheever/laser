#[cfg(test)]
use serde_json::json;
// The inline Rust assertion indexes a serde_json::Value. Only its test
// bridge needs the conversion from K's completed schema text.
#[cfg(test)]
fn schema(
    name: &str,
    shapes: &std::collections::HashMap<String, contract_syntax::ShapeDecl>,
) -> Result<serde_json::Value, String> {
    let mut d = crate::modules::store::Doc::default();
    let key = d.text(name);
    let list = d.map(&shapes.values().collect::<Vec<_>>(), |d, s| d.shape(s));
    let root = d.row(0, 3, &[key, list]);
    let (result, id, status) = d.run(5, root);
    let text = result.string(id);
    if status == 1 {
        Err(text)
    } else {
        Ok(serde_json::from_str(&text).unwrap())
    }
}
