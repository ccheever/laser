fn document() {
    let mut tables=Tables{roots:vec![0],..Default::default()};
    for (id,kind,flags,children) in [
        (0,Kind::Button,exact_scene::flag::PRESSABLE,vec![1]),
        (1,Kind::Box,exact_scene::flag::AUTHOREDINERT,vec![]),
    ] {
        let node=Node{node:id,kind:kind as u32,flags,generation:1,x:-0.125,y:0.1,width:33.,height:10.,..Default::default()};
        tables.items.push(Item{node,children});
    }
    tables.sides.labels.insert(0,(exact_scene::Label::new(0),"Café \"A\"\n🚲".into()));
    tables.sides.texts.insert(1,(exact_scene::Text::new(1),"hidden\ttext".into()));
    let r=Producer::new(42,2).unwrap().walked(tables).unwrap().unwrap();
    let mut scene=exact_scene::Snapshot::default();
    scene.apply(&r).unwrap();
    let h=scene.header;
    let header=[h.session,h.revision,h.base,h.tables,h.schema.into(),h.generation.into(),h.whole.into(),h.roots.into()];
    let mut info=vec![];
    let mut text=Vec::new();
    for i in &scene.tables().items {
        let n=i.node;
        info.extend([n.kind,n.children_offset,n.children_count]);
        let mut add=|s:&str|{
            info.extend([text.len() as u32,s.len() as u32]);
            text.extend_from_slice(s.as_bytes());
        };
        add(&scene.name(n.node).unwrap());
        add(scene.row::<exact_scene::Text>(n.node).map_or("",|v|v.1.as_str()));
        add(scene.role(n.node).unwrap().name());
        add(scene.tier(n.node,Host::Uikit).unwrap().name());
    }
    let (wire,rects,_,_)=columns(&r);
    let hidden:Vec<_>=r.nodes.iter().map(|n|scene.inert(n.node) as u32).collect();
    let sides=json!(scene.tables().sides).to_string();
    unsafe {
        let raw=exact_snapshot_create();
        assert!(exact_snapshot_apply(raw,(&r as *const Revision).cast()));
        let src=b"{}";
        let length=exact_snapshot_observe(raw,src.as_ptr(),2,ptr::null_mut(),0);
        let mut buf=vec![0x55;length+1];
        assert_eq!(exact_snapshot_observe(raw,src.as_ptr(),2,buf.as_mut_ptr(),length-1),length);
        assert!(buf.iter().all(|b|*b==0x55));
        assert_eq!(exact_snapshot_observe(raw,src.as_ptr(),2,buf.as_mut_ptr(),length+1),length);
        assert_eq!(buf.pop(),Some(0x55));
        let result=String::from_utf8(buf).unwrap();
        println!("{}",json!(["document",wire,rects,header,hidden,scene.all_reading_order(),info,text,sides,result]));
        exact_snapshot_free(raw);
    }
}
