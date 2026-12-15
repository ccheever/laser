fn lb_frame_invoke(row:Vec<u8>)->LbFrameReply{
    let mut o=[0;25];
    assert!(lb_native::lb_frame_call(&row,&mut o).unwrap());
    o
}
fn lb_empty_invoke(mut row:Vec<u8>,ctx:&StepContext<'_>)->LbFrameReply{
    let mut o=[0;25];
    loop {
        assert!(lb_native::lb_frame_call(&row,&mut o).unwrap());
        match o[10]{
            2=>row[92..96].copy_from_slice(&((!ctx.tree.children(ctx.node).is_empty()) as u32).to_le_bytes()),
            3=>row[96..100].copy_from_slice(&((!ctx.tree.text(ctx.node).is_empty()) as u32).to_le_bytes()),
            _=>return o,
        }
    }
}
fn lb_write_run(f:&mut crate::MeasuredBlockFrame,o:LbFrameReply){
    let u=|i:usize|U::from_raw(o[i] as i32);
    f.intrinsics=MinMaxSizes{min_content:u(1),max_content:u(2)};
    f.float_run=[u(3),u(4)];
    f.float_run_peak=u(5);
}
fn lb_unpack_contribution(o:LbFrameReply)->Result<(MinMaxSizes,U),UnitDiagnostic>{
    lb_status(o[0])?;
    let u=|i:usize|U::from_raw(o[i] as i32);
    Ok((MinMaxSizes{min_content:u(7),max_content:u(8)},u(9)))
}
fn lb_empty_reply(o:LbFrameReply,ctx:&StepContext<'_>,b:&mut Budget)->Option<Result<FrameAnswer,LayoutRefusal>>{
    b.remaining=o[11];
    b.spent=o[12];
    if o[10]==0 {return None;}
    if let Err(e)=lb_status(o[0]) {return Some(Err(e.into()));}
    let u=|i:usize|U::from_raw(o[i] as i32);
    let sides=|i:usize|LayoutSides{top:u(i),right:u(i+1),bottom:u(i+2),left:u(i+3)};
    let size=LayoutSize{width:u(13),height:u(14)};
    let id=ctx.arena.insert(Fragment{
        node:ctx.node,key:ctx.key.unwrap(),size,padding:sides(17),border:sides(21),
        overflow:LayoutRect{width:size.width,height:size.height,..Default::default()},
        bfc_block_offset:Some(u(16)),proof:[HeightProof::Definite,HeightProof::Measured][o[15] as usize],
        provisional:ctx.provisional,..Default::default()
    });
    Some(Ok(FrameAnswer::Layout(id)))
}
