fn ct_call(input:&[u32])->[u32;16]{
    let mut row=[0;96];let mut reply=[0;16];
    for (slot,n) in row.chunks_exact_mut(4).zip(input){slot.copy_from_slice(&n.to_le_bytes())}
    assert!(lb_native::lb_controls_call(&row,&mut reply).unwrap());reply
}
