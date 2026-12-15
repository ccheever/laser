use crate::modules::store::Doc;
use contract_syntax::{Component, Node};

pub(crate) fn outer_event_names(component: &Component) -> impl Iterator<Item = &str> {
    let mut d = Doc::default();
    let root = d.component(component);
    let (result, id, status) = d.run(2, root);
    assert_eq!(status, 0);
    let mut names = std::collections::HashMap::new();
    for (&node, r) in result
        .items(result.get(root, 16))
        .iter()
        .zip(&component.view)
    {
        if let Node::Element { attrs, .. } = r {
            for (&attr, a) in result.items(result.get(node, 2)).iter().zip(attrs) {
                names.insert(result.get(attr, 0), a.name.as_str());
            }
        }
    }
    result
        .items(id)
        .to_vec()
        .into_iter()
        .map(move |x| names[&x])
}
