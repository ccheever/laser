pub fn served_graphql_pointer(path:&str) -> bool {
    let graph=plan_collection_k::ffi::plan_collection_served_graphql_pointer(path.as_bytes()).unwrap();
    eprintln!("K GraphQL selector returned");
    graph
}

pub fn parse_field_pointer(p:&str) -> Option<Vec<String>> {
    let mut bytes=vec![0;p.len()];
    let mut ends=vec![0;p.len()];
    let count=plan_collection_k::ffi::plan_guard_pointer(p.as_bytes(),&mut ends,&mut bytes).unwrap();
    eprintln!("K field pointer returned");
    if count==u32::MAX {return None}
    let mut offset=0;
    let mut values=Vec::with_capacity(count as usize);
    for &end in &ends[..count as usize] {
        values.push(String::from_utf8(bytes[offset..end as usize].to_vec()).unwrap());
        offset=end as usize;
    }
    Some(values)
}
