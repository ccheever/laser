fn lb_vertical_record(d:Vec<u32>,o:Vec<u32>){
    use std::io::Write;
    let mut packet=b"LBY1".to_vec();
    packet.extend_from_slice([d.len() as u32,o.len() as u32].map(u32::to_le_bytes).as_flattened());
    for word in d.into_iter().chain(o){packet.extend_from_slice(&word.to_le_bytes());}
    packet.extend_from_slice(b"LBY!");
    let mut dst=std::io::stdout().lock();
    dst.write_all(&packet).unwrap();
    dst.flush().unwrap();
}
fn lb_flow_record(d:Vec<u32>,children:&ChildList,pending:&alloc::collections::VecDeque<OutOfFlow>){
    let n=d[5] as usize;
    let mut o=vec![(pending.len()-n) as u32];
    for item in pending.iter().take(n){lb_point_words(&mut o,item.static_position);}
    for child in children.iter(){lb_point_words(&mut o,child.offset);}
    for item in pending.iter().skip(n){lb_forward_words(&mut o,item);}
    lb_vertical_record(d,o);
}
fn lb_overflow_record(d:Vec<u32>,r:LayoutRect,scroll:Option<&ScrollGeometry>){
    let mut o=Vec::new();
    lb_rect_words(&mut o,r);
    o.push(scroll.is_some() as u32);
    let sc=scroll.copied().unwrap_or_default();
    lb_rect_words(&mut o,sc.port);
    lb_rect_words(&mut o,sc.overflow);
    lb_vertical_record(d,o);
}

#[test]
fn lb_extra_vertical(){
    let mut seed=0x849ebb5fu32;
    let mut next=||{seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);seed};
    let modes=[WritingMode::HorizontalTb,WritingMode::VerticalLr,WritingMode::VerticalRl,
               WritingMode::SidewaysLr,WritingMode::SidewaysRl];
    let positions=[Position::Static,Position::Relative,Position::Absolute,Position::Fixed];
    let overflow=[Overflow::Visible,Overflow::Clip,Overflow::Hidden,Overflow::Auto,Overflow::Scroll];
    let u=LayoutUnit::from_raw;
    for i in 0..500 {
        let mut tree=SimpleTree::default();
        let arena=FragmentArena::default();
        let w=Writing{mode:modes[i%5],direction:if i%2==0 {Direction::Ltr}else{Direction::Rtl}};
        let size=LayoutSize{width:u((next()%3000) as i32),height:u((next()%2700) as i32)};
        let mut s=BoxStyle{display:Display::Block,writing:w,..Default::default()};
        s.border=LayoutSides{left:u(30),right:u(44),top:u(15),bottom:u(38)};
        s.scrollbar_gutter=LayoutSides{left:u(11),right:u(56),top:u(0),bottom:u(27)};
        s.overflow=[overflow[(i/5)%5],overflow[(i/25)%5]];
        let root=tree.insert(None,s.clone());
        let mut children=ChildList::default();
        let mut pending=alloc::collections::VecDeque::new();
        for j in 0..(i%3) {
            pending.push_back(OutOfFlow{node:root,static_position:LayoutPoint{x:u(-339),y:u(57)},
                static_rect:(j==1).then_some(StaticPositionRect{size,align:[StaticAlignment::Near;2]}),..Default::default()});
        }
        for j in 0..(next()%7) {
            let mut cs=s.clone();
            cs.writing.mode=modes[next() as usize%5];
            cs.position=positions[next() as usize%4];
            cs.overflow=[overflow[next() as usize%5],overflow[next() as usize%5]];
            let key=tree.insert(Some(root),cs);
            let point=LayoutPoint{x:u(next() as i32%5000),y:u(next() as i32%4000)};
            let extent=LayoutSize{width:u((next()%1800) as i32),height:u((next()%2100) as i32)};
            let r=LayoutRect{x:u(next() as i32%1500),y:u(next() as i32%1900),
                width:u(if i%7==0 {0}else{(next()%4900) as i32}),height:u((next()%5100) as i32)};
            let mut exported=Vec::new();
            for k in 0..(j%4) {
                let node=tree.insert(Some(key),BoxStyle{position:if k==1 {Position::Fixed}else{Position::Absolute},..s.clone()});
                let cb=(k==2).then_some(PositioningContainer{padding_box:r,writing:w});
                exported.push(OutOfFlow{node,static_position:point,containing_block:cb,..Default::default()});
            }
            let fragment=arena.insert(Fragment{node:key,size:extent,overflow:r,out_of_flow:exported.into(),..Default::default()});
            children.push(&arena,PlacedChild{offset:point,fragment});
        }
        finalize_vertical_flow(w,size,&mut children,&mut pending,&arena,&tree);
        let _=rebuild_vertical_overflow_and_scroll(w,&s,size,&children,&arena,&tree);
    }
    // A zero-area rectangle outside the established bound must be ignored,
    // even if only the other axis would change the union.
    for (width,height) in [(0,3000),(3000,0),(1,3000),(3000,1)] {
        let mut tree=SimpleTree::default();
        let arena=FragmentArena::default();
        let mut children=ChildList::default();
        let mut s=BoxStyle{display:Display::Block,..Default::default()};
        s.writing.mode=WritingMode::VerticalLr;
        let node=tree.insert(None,s.clone());
        let overflow=LayoutRect{x:u(-9000),y:u(-10000),width:u(width),height:u(height)};
        let fragment=arena.insert(Fragment{node,overflow,..Default::default()});
        children.push(&arena,PlacedChild{offset:LayoutPoint::default(),fragment});
        let parent=LayoutSize{width:u(200),height:u(350)};
        let _=rebuild_vertical_overflow_and_scroll(s.writing,&s,parent,&children,&arena,&tree);
    }
}
