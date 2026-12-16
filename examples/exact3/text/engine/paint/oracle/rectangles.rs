for mask in 0u32..16 {
    let mut items=Items::default();
    for index in 0..2 {
        items.push(ItemKind::InlineBoxStart{
            node:NodeKey{index,generation:9},direction:if mask&1==0{Direction::Ltr}else{Direction::Rtl},continuation:mask&2!=0,
            padding_start:LayoutUnit::from_raw(16),border_start:LayoutUnit::ZERO,margin_start:LayoutUnit::from_raw(-4),
            vertical_align:VerticalAlign::Baseline,paint_only:index==0
        },0..0,0);
    }
    items.push_text("xxxx",0,0);
    for index in (0..2).rev() {
        items.push(ItemKind::InlineBoxEnd{
            node:NodeKey{index,generation:9},padding_end:LayoutUnit::from_raw(24),
            border_end:LayoutUnit::ZERO,margin_end:LayoutUnit::from_raw(8)
        },4..4,0);
    }
    let p=Prepared::new(&items,&[TextStyle::default()],Settings::default(),&mut DeterministicShaper{em:3.25}).unwrap();
    let p=p.as_ref();
    let mut pieces=Pieces::default();
    let mut row=vec![mask];
    for i in [1,0] {
        let bx=&p.itemization.boxes[i];
        row.extend([bx.cells.start as u32,bx.cells.end as u32,bx.boundaries[0]as u32+2*bx.boundaries[1]as u32+4*(mask&1)+8*bx.culled as u32]);
        for cell in 0..4 {pieces.observe(p,i,cell,0..4,cell!=0 || mask&4==0);}
    }
    for cell in 0..4 {
        let mut interval=[cell as f64,cell as f64+1.];
        pieces.place(1,cell,Some(LayoutUnit::from_raw(130)),&mut interval);
        pieces.fragment(1,cell,cell+1,[cell==2 && mask&8!=0,false],interval);
        pieces.place(0,cell,Some(LayoutUnit::from_raw(110)),&mut interval);
        pieces.leaf(0,Some(pieces.descendant(1)),0,Some(0),interval,cell+1,LayoutUnit::ZERO,0);
    }
    let node=NodeKey{index:11,generation:8};
    for (i,(kind,item,left)) in [(Leaf::Text(1),3,5.),(Leaf::Text(1),3,4.),(Leaf::Hyphen,1,8.),(Leaf::Tab(1),1,6.),(Leaf::Atomic(node),2,3.)].into_iter().enumerate(){
        pieces.leaf(0,Some(kind),item,Some(0),[left,left+1.],5+i,LayoutUnit::from_raw(83),4);
    }
    let atoms=[PlacedAtomic{node,source:0..1,inline:LayoutUnit::from_raw(72),top:LayoutUnit::from_raw(18),size:LayoutSize{width:LayoutUnit::from_raw(77),height:LayoutUnit::from_raw(17)}}];
    while let Some(v)=pieces.next(&p.itemization.boxes,if mask&4==0{&atoms}else{&[]}) {
        row.extend([v.node.index,v.node.generation,v.style as u32,v.inline.raw()as u32,v.width.raw()as u32,v.baseline.raw()as u32,v.edges[0]as u32+2*v.edges[1]as u32,v.extent_of.map_or(u32::MAX,|n|n.index),v.atomic.is_some()as u32]);
    }
    emit(&row);
}
