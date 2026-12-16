fn structure(roots:bool,node:u32,generation:u32,kind:u32,flags:u32,ids:&[u32],map:&mut [u64])->String {
    let mut dst=vec![0;128+12*ids.len()];
    let n=crate::k::cc_structure(roots,node,generation,kind,flags,ids,map,&mut dst).unwrap();
    assert_ne!(n,u32::MAX);
    dst.truncate(n as usize);
    String::from_utf8(dst).unwrap()
}
fn normal(t:&Tables, (order,mut items):(Vec<u32>,Vec<u64>), ids:&mut [u64])->Normal {
    let mut n=Normal {
        lines: vec![structure(true,t.items.len().try_into().unwrap(),0,0,0,&t.roots,ids)],
        geometry:vec![]
    };
    for raw in order {
        let item=&t.items[lookup(&mut items,raw).unwrap() as usize];
        let x=item.node;
        let ordinal=lookup(ids,raw).unwrap_or(0);
        n.lines.push(structure(false,ordinal,x.generation,x.kind,x.flags,&item.children,ids));
        n.geometry.extend([x.x,x.y,x.width,x.height].map(|c|(ordinal,c)));
    }
