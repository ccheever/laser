fn k_pairs(t:&Tables,r:&Revision,parents:&[u32],pos:Option<&[(u32,usize)]>,
           lookup:Option<&dyn Fn(u32)->Option<usize>>,seed:u32,work:Option<&core::cell::Cell<usize>>)->Vec<Replace> {
    let mut data=vec![];
    // PACKET
    let mut scratch=vec![0;data.len()*2];
    let mut rows=vec![0;r.nodes.len()*2];
    let mut reads=[0;3];
    let mut replies=Vec::new();
    let images=Role::named("image").is_some();
    let count=loop {
        let n=scene_k::ffi::scene_collect_pairs(&data,&replies,images,lookup.is_some(),seed,
                                                   &mut scratch,&mut rows,&mut reads).unwrap();
        if n!=-2 {break usize::try_from(n).unwrap()}
        let id=reads[1];
        let index=lookup.unwrap()(id).map_or(u32::MAX,|v|v.min((u32::MAX-1) as usize) as u32);
        replies.extend([id,index]);
    };
    if let Some(c)=work {c.set(c.get()+reads[2] as usize)}
    rows.chunks_exact(2).take(count).map(|p|Replace::new(p[0],p[1])).collect()
}
