fn lb_v_u(x:u32)->U{ U::from_raw(x as i32) }
fn lb_v_pos(d:&[u32])->LayoutPoint{LayoutPoint{x:lb_v_u(d[0]),y:lb_v_u(d[1])}}
fn lb_v_rect(d:&[u32])->LayoutRect{
    LayoutRect{x:lb_v_u(d[0]),y:lb_v_u(d[1]),width:lb_v_u(d[2]),height:lb_v_u(d[3])}
}
fn lb_v_writing(d:&[u32])->Writing{
    Writing{mode:[WritingMode::HorizontalTb,WritingMode::VerticalRl,WritingMode::VerticalLr,
                  WritingMode::SidewaysRl,WritingMode::SidewaysLr][d[0] as usize],
            direction:[Direction::Ltr,Direction::Rtl][d[1] as usize]}
}
fn lb_flow_apply((data,source):(Vec<u32>,Vec<OutOfFlow>),children:&mut ChildList,
                 pending:&mut alloc::collections::VecDeque<OutOfFlow>){
    let mut dst=Vec::new();
    let request=lb_native::lb_finalize_vertical_flow(&data,&mut dst).unwrap();
    assert!(request>=3);
    dst.resize((request-2) as usize,0);
    assert_eq!(lb_native::lb_finalize_vertical_flow(&data,&mut dst).unwrap(),0);
    let mut p=1;
    for item in pending.iter_mut(){
        item.static_position=lb_v_pos(&dst[p..]);
        p+=2;
    }
    for i in 0..children.len(){
        children[i]=lb_v_pos(&dst[p..]);
        p+=2;
    }
    assert_eq!(dst.len()-p,11*dst[0] as usize);
    for (mut item,row) in source.into_iter().zip(dst[p..].chunks_exact(11)){
        assert_eq!([item.node.index,item.node.generation],[row[0],row[1]]);
        item.static_position=lb_v_pos(&row[2..]);
        item.containing_block=(row[4]!=0).then(||PositioningContainer{
            padding_box:lb_v_rect(&row[5..]),writing:lb_v_writing(&row[9..])});
        pending.push_back(item);
    }
}
fn lb_overflow_apply(data:Vec<u32>)->(LayoutRect,Option<Box<ScrollGeometry>>){
    let mut o=[0;13];
    assert_eq!(lb_native::lb_rebuild_vertical_overflow_and_scroll(&data,&mut o).unwrap(),0);
    (lb_v_rect(&o),(o[4]!=0).then(||Box::new(ScrollGeometry{
        port:lb_v_rect(&o[5..]),overflow:lb_v_rect(&o[9..])})))
}
