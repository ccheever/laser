pub(crate) fn implicit(file:&File)->bool {
    let mut d=Store::default();
    let id=file.pack(&mut d);
    match scope_ffi::cs_implicit_notfound(id,&d.rows,&d.cells,&mut d.ranges,&d.edges,&mut d.bytes).unwrap(){
        0=>false,1=>true,_=>panic!("route query exhausted storage")
    }
}
pub(crate) fn screens(routes:&RoutesDecl,view:&[Node])->Option<Vec<Node>>{
    let mut extra=1024;
    loop{
        let mut d=Store::default();
        let routes_id=routes.pack(&mut d);
        let mut result=view.to_vec();
        let id=result.pack(&mut d);
        let mut meta=d.reserve(0,extra);
        let mut log=vec![0;extra];
        let n=scope_ffi::cs_implicit_notfound_view(routes_id,id,&d.rows,&d.cells,&mut d.ranges,&d.edges,&mut d.bytes,&mut meta,&mut log).unwrap();
        if n==NIL{extra=grow(extra);continue;}
        d.ranges.truncate(2*meta[0] as usize);
        d.bytes.truncate(meta[1] as usize);
        d.capture=true;
        for request in log[..4*n as usize].chunks_exact(4){
            let start=(d.rows.len()/4).try_into().unwrap();
            let parsed=crate::parse(d.text(request[1])).ok().map_or(NIL,|f|f.pack(&mut d));
            let original=d.field(request[0],5);
            let node=scope_ffi::cs_notfound_reply(request,parsed,start,&d.rows,&mut d.cells,&mut d.ranges,&d.edges,&d.bytes).unwrap();
            assert_ne!(node,NIL-1,"screen search exhausted storage");
            if node==NIL{continue;}
            let replacement=d.field(request[0],5);
            assert_eq!(d.items(replacement),[node]);
            let mut value=d.parsed.remove(&node).unwrap();
            value.apply(&d,node);
            d.screens.insert(replacement,(value,original,node));
        }
        if d.screens.is_empty(){return None;}
        result.apply(&d,id);
        return Some(result);
    }
}
