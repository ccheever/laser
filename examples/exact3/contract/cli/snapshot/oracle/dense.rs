fn snapshot_graph(file: &File, root_name: &str) -> (std::collections::HashMap<String,u32>,Vec<u32>) {
    let mut names=std::collections::HashMap::from([(root_name.to_owned(),0)]);
    let mut edges=Vec::new();
    for component in &file.components {
        let next=u32::try_from(names.len()).unwrap();
        let from=*names.entry(component.name.clone()).or_insert(next);
        Node::walk(&component.view).for_each(|node| {
            if let Node::Use{name,..}=node {
                let next=u32::try_from(names.len()).unwrap();
                let to=*names.entry(name.clone()).or_insert(next);
                edges.extend([from,to]);
            }
        });
    }
    (names,edges)
}
