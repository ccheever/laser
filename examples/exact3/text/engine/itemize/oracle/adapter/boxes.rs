    use engine_k as k;
    let bytes: Vec<_> = cells.iter().map(|c|c.byte).collect();
    let markers: Vec<_> = flow.edges.iter().enumerate().map(|(i,e)| {
        let wire=k::TeItemizeMarker{byte:e.bytes.start.try_into().expect("edge offset"),style:e.style.try_into().expect("edge style"),..Default::default()};
        match e.kind {
            ItemKind::InlineBoxStart{node,direction,continuation,vertical_align,padding_start,border_start,margin_start,paint_only}=>
                k::TeItemizeMarker{kind:1,node:node.index,generation:node.generation,align:i.try_into().expect("alignment row"),
                    baseline:matches!(vertical_align,VerticalAlign::Baseline) as u32,direction:direction as u32,
                    continuation:continuation as u32,culled:paint_only as u32,padding:padding_start.raw(),
                    border:border_start.raw(),margin:margin_start.raw(),..wire},
            ItemKind::InlineBoxEnd{padding_end,border_end,margin_end,..}=>
                k::TeItemizeMarker{kind:2,padding:padding_end.raw(),border:border_end.raw(),margin:margin_end.raw(),..wire},
            _=>wire,
        }
    }).collect();
    let n=markers.len();
    let capacity = bytes.len().try_into().unwrap();
    for m in &markers { assert!(owner.0.marker(0,m.kind,m.byte,m.align,capacity).unwrap()); }
    if n!=0 { assert!(owner.0.marker(0,0,flow.text.len().try_into().unwrap(),0,capacity).unwrap()); }
    let mut edge_rows=vec![k::TeEdge::default();n];
    let mut box_rows=vec![k::TeInlineBox::default();n];
    let mut parts=vec![k::TeInlineEdge::default();n*2];
    let mut links=vec![0;n];
    let mut splits=vec![0;n];
    let mut ids=vec![0;if n==0 {0}else{bytes.len()}];
    let mut job=k::te_itemize_boxes_new().unwrap();
    let mut poll=k::TeWork{steps:work.steps,scheduled:work.can_wait_for_shaping as u8,releases:u32::MAX};
    loop {
        let state=k::te_itemize_boxes(&markers,&bytes,&mut job,&mut poll,&mut edge_rows,&mut box_rows,&mut parts,&mut links,&mut ids,&mut splits).unwrap();
        work.steps=poll.steps;
        if state.tag==0 {break}
        assert_eq!(state.tag,1);
        crate::work::checkpoint().await;
    }
    let edges:Vec<_>=edge_rows[..job.edges as usize].iter().map(|e|Edge{byte:e.byte as usize,
        start:e.start!=0,width:f64::from_bits(e.width_bits),split:e.split!=0}).collect();
    let optional=|v:u32|(v!=u32::MAX).then_some(v as usize);
    ids.truncate(job.contexts as usize);
    assert!(owner.0.copy_contexts(0,&mut ids).unwrap());
    let contexts=ids.into_iter().map(optional).collect();
    let part=|i:u32| {
        let p=parts[i as usize];
        InlineEdge{decoration:LayoutUnit::from_raw(p.decoration),margin:LayoutUnit::from_raw(p.margin)}
    };
    owner.gather::<InlineBox>(job.boxes,work).await;
    let mut boxes=Vec::with_capacity(job.boxes as usize);
    for b in &box_rows[..job.boxes as usize] {
        let mut range=[0;5];
        assert!(owner.0.boundaries(0,boxes.len().try_into().unwrap(),&mut range).unwrap());
        let ItemKind::InlineBoxStart{vertical_align,..}=flow.edges[range[4] as usize].kind else{unreachable!()};
        boxes.push(InlineBox{
            parent:optional(range[0]),node:NodeKey{index:b.node_index,generation:b.node_generation},align:vertical_align,
            style:b.style as usize,direction:match b.direction {0=>Direction::Ltr,1=>Direction::Rtl,_=>unreachable!()},
            cells:range[1] as usize..range[2] as usize,boundaries:[b.boundaries&1!=0,range[3]!=0],
            edges:[part(b.edge_start),part(b.edge_end)],culled:b.culled!=0,
        });
    }
    splits.truncate(job.splits as usize);
