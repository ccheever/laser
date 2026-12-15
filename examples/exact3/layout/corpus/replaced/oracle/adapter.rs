fn rebuilt(kind:u32,index:u32)->C {
    let mut tape=[0;128];
    let n=crate::lc::lc_replaced_tree(kind,index,&mut tape).unwrap();
    let mut v=&tape[..usize::try_from(n).unwrap()];
    let mut nodes=[C::div(),C::div()];
    for node in &mut nodes {
        while v[0]!=-1 {
            match v[0] {
                -3=>node.extra.push(Extra::AutoRatio(v[1] as u16,v[2] as u16)),
                -4=>node.extra.push(Extra::Float([exact_layout::FloatSide::None,exact_layout::FloatSide::Left][v[1] as usize])),
                k=>node.properties.push(crate::lc_generator::unpack(k,v[1],v[2],v[3],&v[5..5+v[4] as usize])),
            }
            v=&v[5+v[4] as usize..];
        }
        v=&v[1..];
    }
    assert!(v.is_empty());
    let [root,item]=nodes;
    root.child(item)
}
