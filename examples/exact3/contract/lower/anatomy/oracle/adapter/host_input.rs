fn host_tags(view: &super::AnatomyView<'_>) -> (Vec<u8>, Vec<u32>) {
    let mut text = Vec::new();
    let mut elements = Vec::with_capacity(4 * view.nodes.len());
    for node in &view.nodes {
        let start = u32::try_from(text.len()).unwrap();
        if let Some(Node::Element { tag, .. }) = node {
            text.extend_from_slice(tag.as_bytes());
        }
        elements.extend([start, u32::try_from(text.len()).unwrap(), 0, 0]);
    }
    (text, elements)
}
