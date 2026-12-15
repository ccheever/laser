fn frame_call(input:&[u32])->FrameReply{
    let mut row=[0;96];let mut d=[0;16];
    for (dst,v) in row.chunks_exact_mut(4).zip(input){dst.copy_from_slice(&v.to_le_bytes())}
    assert!(lb_native::lb_block_frame_call(&row,&mut d).unwrap());d
}
fn fr(input:&[u32])->u32{frame_call(input)[0]}
fn fu(x:u32)->U{U::from_raw(x as i32)}
fn fopt(r:&[u32])->Option<U>{(r[0]!=0).then_some(fu(r[1]))}
fn alignment_baseline(display:Display,baselines:Baselines)->Option<U>{
    fopt(&frame_call(&base_args(display,baselines)))
}
