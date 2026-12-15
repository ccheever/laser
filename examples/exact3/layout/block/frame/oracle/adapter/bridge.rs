fn frame_bridge(op:u32,a:u32,b:u32)->[u32;16]{
    let mut row=[0;96];let mut out=[0;16];
    for (dst,x) in row.chunks_exact_mut(4).zip([op,a,b]){dst.copy_from_slice(&x.to_le_bytes())}
    assert!(lb_native::lb_block_frame_call(&row,&mut out).unwrap());out
}
