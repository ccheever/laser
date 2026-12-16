fn anatomy_elements(nodes: &[Node], span: Option<Span>) -> Vec<&Node> {
    let mut view=AnatomyView::new(nodes);
    let key=span.map_or(u32::MAX,|s|view.span(s));
    let mut ids=vec![0;view.nodes.len()];
    let n=cl_ffi::cl_anatomy_elements(&view.data,&view.payload,key,&mut ids).unwrap();
    ids[..n as usize].iter().map(|&i|view.nodes[i as usize].unwrap()).collect()
}

fn element(nodes: &[Node], span: Span) -> Option<(&str, &[Attr], &[Node])> {
    anatomy_elements(nodes,Some(span)).first().map(|node| {
        let Node::Element {tag,attrs,children,..}=node else {unreachable!()};
        (tag.as_str(),attrs.as_slice(),children.as_slice())
    })
}

fn element_spans(nodes: &[Node], out: &mut Vec<Span>) {
    out.extend(anatomy_elements(nodes,None).into_iter().map(Node::span));
}
