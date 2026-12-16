fn snapshot_names(file:&File,root:&str)->(Vec<u8>,Vec<u32>,Vec<u8>) {
    let mut text=Vec::new();
    let mut ends=Vec::new();
    let mut tags=Vec::new();
    let mut name=|tag:u8,s:&str| {
        text.extend(s.as_bytes());
        ends.push(u32::try_from(text.len()).unwrap());
        tags.push(tag);
    };
    name(0,root);
    for component in &file.components {
        name(0,&component.name);
        Node::walk(&component.view).for_each(|n| {
            if let Node::Use{name:to,..}=n {name(1,to);}
        });
    }
    (text,ends,tags)
}
