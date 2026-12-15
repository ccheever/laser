pub fn project(m:&BundleManifest,e:&BinaryEnvelope)->Vec<u8>{
    let mut s=Vec::new();
    packet::text(&mut s,&m.target);
    packet::text(&mut s,&e.target);
    for set in [&m.grants,&e.grants,&m.linked_capabilities,&e.linked_capabilities]{
        packet::word(&mut s,set.len().try_into().unwrap());
        for key in set {packet::text(&mut s,key);}
    }
    s
}
