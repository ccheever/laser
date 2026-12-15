pub(crate) fn all_parts(a:&Proxy,b:&Proxy,active:bool)->impl Iterator<Item=(usize,usize)>{
    let rows=u32::try_from(a.placed.len()).unwrap();
    let cols=u32::try_from(b.placed.len()).unwrap();
    let mut batch=[0u32;64];
    let (mut next,mut len,mut first)=(0usize,0usize,0u64);
    std::iter::from_fn(move ||{
        if next==len{
            len=group_bridge::p3_all_parts(rows,cols,active,first,&mut batch).unwrap() as usize;
            if len==0{return None;}
            next=0;
            first+=len as u64;
        }
        let at=2*next;
        next+=1;
        Some((batch[at] as usize,batch[at+1] as usize))
    })
}
